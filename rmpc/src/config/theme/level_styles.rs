use ::serde::{Deserialize, Serialize};
use ratatui::style::Style;

use super::{StyleFile, ToConfigOr};

#[derive(derive_more::Debug, Clone)]
pub struct LevelStyles {
    pub trace: Style,
    pub debug: Style,
    pub warn: Style,
    pub error: Style,
    pub info: Style,
}

impl Default for LevelStyles {
    fn default() -> Self {
        LevelStylesFile::default()
            .try_into()
            .expect("Default LevelStylesFile should convert successfully")
    }
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct LevelStylesFile {
    trace: StyleFile,
    debug: StyleFile,
    warn: StyleFile,
    error: StyleFile,
    info: StyleFile,
}

impl Default for LevelStylesFile {
    fn default() -> Self {
        Self {
            trace: StyleFile {
                fg: Some("magenta".to_string()),
                bg: Some("black".to_string()),
                modifiers: None,
            },
            debug: StyleFile {
                fg: Some("light_green".to_string()),
                bg: Some("black".to_string()),
                modifiers: None,
            },
            warn: StyleFile {
                fg: Some("yellow".to_string()),
                bg: Some("black".to_string()),
                modifiers: None,
            },
            error: StyleFile {
                fg: Some("red".to_string()),
                bg: Some("black".to_string()),
                modifiers: None,
            },
            info: StyleFile {
                fg: Some("blue".to_string()),
                bg: Some("black".to_string()),
                modifiers: None,
            },
        }
    }
}

impl TryFrom<LevelStylesFile> for LevelStyles {
    type Error = anyhow::Error;

    fn try_from(value: LevelStylesFile) -> std::result::Result<Self, Self::Error> {
        Ok(Self {
            trace: value.trace.to_config_or(None, None)?,
            debug: value.debug.to_config_or(None, None)?,
            warn: value.warn.to_config_or(None, None)?,
            error: value.error.to_config_or(None, None)?,
            info: value.info.to_config_or(None, None)?,
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use ratatui::style::{Color, Modifier, Style};

    use super::*;
    use crate::config::theme::Modifiers;

    #[test]
    fn runtime_default_matches_file_default() {
        let runtime_default = LevelStyles::default();
        let from_file: LevelStyles = LevelStylesFile::default().try_into().unwrap();

        assert_eq!(runtime_default.trace, from_file.trace);
        assert_eq!(runtime_default.debug, from_file.debug);
        assert_eq!(runtime_default.warn, from_file.warn);
        assert_eq!(runtime_default.error, from_file.error);
        assert_eq!(runtime_default.info, from_file.info);
    }

    #[test]
    fn conversion_maps_all_levels() {
        let file = LevelStylesFile {
            trace: StyleFile { fg: Some("magenta".into()), bg: Some("black".into()), modifiers: None },
            debug: StyleFile { fg: Some("light_green".into()), bg: Some("black".into()), modifiers: None },
            warn: StyleFile { fg: Some("yellow".into()), bg: Some("black".into()), modifiers: None },
            error: StyleFile { fg: Some("red".into()), bg: Some("black".into()), modifiers: None },
            info: StyleFile { fg: Some("blue".into()), bg: Some("black".into()), modifiers: None },
        };

        let got: LevelStyles = file.try_into().unwrap();

        assert_eq!(got.trace, Style::default().fg(Color::Magenta).bg(Color::Black));
        assert_eq!(got.debug, Style::default().fg(Color::LightGreen).bg(Color::Black));
        assert_eq!(got.warn, Style::default().fg(Color::Yellow).bg(Color::Black));
        assert_eq!(got.error, Style::default().fg(Color::Red).bg(Color::Black));
        assert_eq!(got.info, Style::default().fg(Color::Blue).bg(Color::Black));
    }

    #[test]
    fn conversion_propagates_invalid_style_errors() {
        let file = LevelStylesFile {
            trace: StyleFile { fg: Some("magenta".into()), bg: Some("black".into()), modifiers: None },
            debug: StyleFile {
                fg: Some("definitely-not-a-color".into()),
                bg: Some("black".into()),
                modifiers: Some(Modifiers::Bold),
            },
            warn: StyleFile { fg: Some("yellow".into()), bg: Some("black".into()), modifiers: None },
            error: StyleFile { fg: Some("red".into()), bg: Some("black".into()), modifiers: None },
            info: StyleFile { fg: Some("blue".into()), bg: Some("black".into()), modifiers: None },
        };

        let err = LevelStyles::try_from(file).unwrap_err();
        assert!(err.to_string().contains("Invalid color format"));
    }

    #[test]
    fn conversion_preserves_modifiers() {
        let file = LevelStylesFile {
            trace: StyleFile {
                fg: Some("magenta".into()),
                bg: Some("black".into()),
                modifiers: Some(Modifiers::Bold),
            },
            debug: StyleFile::default(),
            warn: StyleFile::default(),
            error: StyleFile::default(),
            info: StyleFile::default(),
        };

        let got = LevelStyles::try_from(file).unwrap();
        assert!(got.trace.add_modifier.contains(Modifier::BOLD));
    }
}
