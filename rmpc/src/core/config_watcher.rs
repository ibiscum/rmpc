use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
    time::Duration,
};

use anyhow::{Context, Result, bail};
use crossbeam::channel::Sender;
use notify_debouncer_full::{
    DebounceEventResult,
    Debouncer,
    RecommendedCache,
    new_debouncer,
    notify::{
        EventKind,
        RecommendedWatcher,
        RecursiveMode,
        event::{AccessKind, AccessMode},
    },
};
use rmpc_shared::paths::theme_paths;

use crate::{
    AppEvent,
    config::theme::UiConfig,
    shared::{
        config_read::{
            ConfigReadError,
            find_first_existing_path,
            read_config_file,
            read_theme_file,
        },
        macros::try_skip,
    },
};

pub const ERROR_CONFIG_MODAL_ID: &str = "config_error_modal";

fn is_write_like_event(kind: EventKind) -> bool {
    matches!(
        kind,
        EventKind::Access(AccessKind::Close(AccessMode::Write))
            | EventKind::Modify(_)
            | EventKind::Create(_)
    )
}

fn targets_watched_file(
    event_paths: &[PathBuf],
    config_file_name: &OsStr,
    theme_name: Option<&Path>,
) -> bool {
    event_paths.iter().any(|path| {
        path.ends_with(config_file_name) || theme_name.is_some_and(|theme| path.ends_with(theme))
    })
}

fn next_theme_watch_path(config_directory: &Path, theme_path: Option<PathBuf>) -> Option<PathBuf> {
    theme_path.map(|theme_path| {
        theme_path
            .strip_prefix(config_directory)
            .map_or(theme_path.clone(), PathBuf::from)
    })
}

#[must_use = "Returns a drop guard for the config directory watcher"]
pub(crate) fn init(
    config_path: PathBuf,
    theme_name: Option<PathBuf>,
    event_tx: Sender<AppEvent>,
) -> Result<Debouncer<RecommendedWatcher, RecommendedCache>> {
    if !config_path.exists() {
        bail!("Config path {} does not exist", config_path.display());
    }

    let config_file_name = config_path
        .file_name()
        .with_context(|| format!("Invalid config path {}", config_path.display()))?
        .to_owned();
    let config_directory = config_path
        .parent()
        .with_context(|| format!("Invalid config directory {}", config_path.display()))?
        .to_owned();
    let config_directory2 = config_directory.clone();
    let initial_external_theme_dir = theme_name.as_ref().and_then(|theme| {
        if theme.is_absolute() && !theme.starts_with(&config_directory) {
            theme.parent().map(Path::to_path_buf)
        } else {
            None
        }
    });

    let mut theme_name = theme_name;
    let mut error_modal_shown = false;
    let mut watcher = new_debouncer(
        Duration::from_millis(500),
        None,
        move |event: DebounceEventResult| {
            let events = match event {
                Ok(events) => events,
                Err(err) => {
                    log::error!(err:?, config_file_name:?; "Encountered error while watching config file");
                    return;
                }
            };

            for event in events {
                if !targets_watched_file(&event.paths, &config_file_name, theme_name.as_deref()) {
                    continue;
                }
                if !is_write_like_event(event.kind) {
                    continue;
                }

                log::debug!(event:?; "File event");

                let config = match read_config_file(&config_path) {
                    Ok(cfg) => cfg,
                    Err(err) => {
                        error_modal_shown = true;
                        try_skip!(
                            event_tx.send(AppEvent::InfoModal {
                                message: vec![
                                    "Error: Failed to read config file".to_string(),
                                    "Caused by:".to_string(),
                                    format!("  {err}"),
                                ],
                                replacement_id: Some(ERROR_CONFIG_MODAL_ID.into()),
                                title: None,
                                size: None,
                            }),
                            "Failed to send info modal request"
                        );
                        continue;
                    }
                };

                let (theme_path, theme) = match &config.theme {
                    Some(theme_name) => {
                        let theme_paths = theme_paths(None, &config_path, theme_name);
                        let chosen_theme_path = find_first_existing_path(theme_paths);

                        let result = if let Some(theme_path) = chosen_theme_path {
                            read_theme_file(&theme_path)
                                .and_then(|theme| {
                                    UiConfig::try_from(theme).map_err(ConfigReadError::Conversion)
                                })
                                .map(|theme| (Some(theme_path), theme))
                        } else {
                            Err(ConfigReadError::ThemeNotFound)
                        };

                        match result {
                            Ok((theme_path, theme)) => (theme_path, theme),
                            Err(err) => {
                                error_modal_shown = true;
                                try_skip!(
                                    event_tx.send(AppEvent::InfoModal {
                                        message: vec![
                                            "Error: Failed to read theme file".to_string(),
                                            "Caused by:".to_string(),
                                            format!("  {err}"),
                                        ],
                                        replacement_id: Some(ERROR_CONFIG_MODAL_ID.into()),
                                        title: None,
                                        size: None,
                                    }),
                                    "Failed to send info modal request"
                                );
                                continue;
                            }
                        }
                    }
                    // No theme set in the config file, this is OK, use the
                    // default theme
                    None => (None, UiConfig::default()),
                };

                let Ok(config) = config.into_config(theme, None, None, true).inspect_err(|err| {
                    error_modal_shown = true;
                    try_skip!(
                        event_tx.send(AppEvent::InfoModal {
                            message: vec![
                                "Error: Failed to convert config file".to_string(),
                                "Caused by:".to_string(),
                                format!("  {err}"),
                            ],
                            replacement_id: Some(ERROR_CONFIG_MODAL_ID.into()),
                            title: None,
                            size: None,
                        }),
                        "Failed to send info modal request"
                    );
                }) else {
                    continue;
                };

                // Persist the current theme name for future file events to only
                // trigger when the currently active theme
                // changes
                theme_name = next_theme_watch_path(&config_directory2, theme_path);

                if error_modal_shown {
                    error_modal_shown = false;
                    try_skip!(
                        event_tx
                            .send(AppEvent::UiAppEvent(crate::ui::UiAppEvent::PopConfigErrorModal)),
                        "Failed to pop config error modal"
                    );
                }

                log::debug!("Config changed, sending event");
                try_skip!(
                    event_tx.send(AppEvent::ConfigChanged {
                        config: Box::new(config),
                        keep_old_theme: false
                    }),
                    "Failed to send config changed event"
                );
            }
        },
    )?;

    watcher.watch(&config_directory, RecursiveMode::Recursive)?;
    if let Some(theme_dir) = initial_external_theme_dir {
        watcher.watch(&theme_dir, RecursiveMode::NonRecursive)?;
        log::info!(theme_dir:? = theme_dir.to_str(); "Watching external theme directory for changes");
    }
    log::info!(config_directory:? = config_directory.to_str(); "Watching for changes");

    Ok(watcher)
}

#[cfg(test)]
mod tests {
    use notify_debouncer_full::notify::event::{CreateKind, ModifyKind};

    use super::*;

    #[test]
    fn write_like_events_include_modify_and_create() {
        assert!(is_write_like_event(EventKind::Access(AccessKind::Close(AccessMode::Write))));
        assert!(is_write_like_event(EventKind::Modify(ModifyKind::Any)));
        assert!(is_write_like_event(EventKind::Create(CreateKind::Any)));
        assert!(!is_write_like_event(EventKind::Access(AccessKind::Read)));
    }

    #[test]
    fn next_theme_watch_path_keeps_relative_path_when_possible() {
        let config_dir = PathBuf::from("/tmp/config");
        let theme = Some(PathBuf::from("/tmp/config/themes/main.ron"));
        assert_eq!(
            next_theme_watch_path(&config_dir, theme),
            Some(PathBuf::from("themes/main.ron"))
        );
    }

    #[test]
    fn next_theme_watch_path_keeps_absolute_path_for_external_themes() {
        let config_dir = PathBuf::from("/tmp/config");
        let theme = Some(PathBuf::from("/tmp/custom/main.ron"));
        assert_eq!(
            next_theme_watch_path(&config_dir, theme),
            Some(PathBuf::from("/tmp/custom/main.ron"))
        );
    }

    #[test]
    fn targets_watched_file_matches_config_and_theme_paths() {
        let config_name = OsStr::new("config.ron");
        let theme = Path::new("themes/main.ron");
        let paths = vec![
            PathBuf::from("/tmp/config/config.ron"),
            PathBuf::from("/tmp/config/themes/main.ron"),
        ];
        assert!(targets_watched_file(&paths, config_name, Some(theme)));
    }
}
