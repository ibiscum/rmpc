use anyhow::Result;
use crossbeam::channel::Sender;
use serde::{Deserialize, Serialize};

use crate::{
    AppEvent,
    WorkRequest,
    config::{
        Config,
        ConfigFile,
        theme::{UiConfig, UiConfigFile},
    },
    shared::ipc::{IpcStream, SocketCommandExecute},
};

// Enum values only exist for the short time and are not constructed often, so
// the large difference should be negligible
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Serialize, Deserialize)]
pub(crate) enum SetIpcCommand {
    Config(ConfigFile),
    Theme(UiConfigFile),
}

impl SocketCommandExecute for SetIpcCommand {
    fn execute(
        self,
        event_tx: &Sender<AppEvent>,
        _work_tx: &Sender<WorkRequest>,
        _stream: IpcStream,
        _config: &Config,
    ) -> Result<()> {
        match self {
            SetIpcCommand::Config(config) => {
                let config = Box::new(config.into_config(UiConfig::default(), None, None, true)?);
                Ok(event_tx.send(AppEvent::ConfigChanged { config, keep_old_theme: true })?)
            }
            SetIpcCommand::Theme(theme) => {
                let theme = Box::new(theme.try_into()?);
                Ok(event_tx.send(AppEvent::ThemeChanged { theme })?)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::net::UnixStream;

    use crossbeam::channel;

    use crate::{config::Config, shared::ipc::SocketCommandExecute};

    use super::*;

    fn dummy_stream() -> IpcStream {
        let (server, _peer) = UnixStream::pair().expect("UnixStream pair should be created");
        IpcStream::from(server)
    }

    #[test]
    fn config_command_sends_config_changed_with_keep_old_theme() {
        let (event_tx, event_rx) = channel::unbounded::<AppEvent>();
        let work_tx = channel::unbounded::<WorkRequest>().0;
        let cmd = SetIpcCommand::Config(ConfigFile::default());

        cmd.execute(&event_tx, &work_tx, dummy_stream(), &Config::default())
            .expect("config set should succeed");

        match event_rx.recv().expect("event should be sent") {
            AppEvent::ConfigChanged { keep_old_theme, .. } => assert!(keep_old_theme),
            _ => panic!("expected ConfigChanged event"),
        }
    }

    #[test]
    fn theme_command_sends_theme_changed() {
        let (event_tx, event_rx) = channel::unbounded::<AppEvent>();
        let work_tx = channel::unbounded::<WorkRequest>().0;
        let cmd = SetIpcCommand::Theme(UiConfigFile::default());

        cmd.execute(&event_tx, &work_tx, dummy_stream(), &Config::default())
            .expect("theme set should succeed");

        match event_rx.recv().expect("event should be sent") {
            AppEvent::ThemeChanged { .. } => {}
            _ => panic!("expected ThemeChanged event"),
        }
    }

    #[test]
    fn config_command_returns_error_when_event_channel_disconnected() {
        let (event_tx, event_rx) = channel::unbounded::<AppEvent>();
        drop(event_rx);
        let work_tx = channel::unbounded::<WorkRequest>().0;
        let cmd = SetIpcCommand::Config(ConfigFile::default());

        cmd.execute(&event_tx, &work_tx, dummy_stream(), &Config::default())
            .expect_err("disconnected event channel should fail");
    }

    #[test]
    fn theme_command_returns_error_when_event_channel_disconnected() {
        let (event_tx, event_rx) = channel::unbounded::<AppEvent>();
        drop(event_rx);
        let work_tx = channel::unbounded::<WorkRequest>().0;
        let cmd = SetIpcCommand::Theme(UiConfigFile::default());

        cmd.execute(&event_tx, &work_tx, dummy_stream(), &Config::default())
            .expect_err("disconnected event channel should fail");
    }

    #[test]
    fn config_command_returns_error_for_invalid_payload() {
        let (event_tx, _event_rx) = channel::unbounded::<AppEvent>();
        let work_tx = channel::unbounded::<WorkRequest>().0;
        let invalid: ConfigFile =
            ron::from_str("(cache_dir: Some(\"relative\"))").expect("config should deserialize");
        let cmd = SetIpcCommand::Config(invalid);

        cmd.execute(&event_tx, &work_tx, dummy_stream(), &Config::default())
            .expect_err("invalid config should fail conversion");
    }

    #[test]
    fn theme_command_returns_error_for_invalid_payload() {
        let (event_tx, _event_rx) = channel::unbounded::<AppEvent>();
        let work_tx = channel::unbounded::<WorkRequest>().0;
        let invalid: UiConfigFile =
            ron::from_str("(browser_column_widths: [1])").expect("theme should deserialize");
        let cmd = SetIpcCommand::Theme(invalid);

        cmd.execute(&event_tx, &work_tx, dummy_stream(), &Config::default())
            .expect_err("invalid theme should fail conversion");
    }
}
