use std::{path::PathBuf, time::Duration};

use anyhow::{Context, Result};
use index_lrc::IndexLrcCommand;
use keybind::KeybindCommand;
use query_tab::QueryCommand;
use set::SetIpcCommand;
use status_message::StatusMessageCommand;
use switch_tab::SwitchTabCommand;
use tmux::TmuxHookCommand;

use super::SocketCommand;
use crate::{
    config::cli::{RemoteCmd, SetCommand},
    shared::config_read::read_config_file,
};

pub(super) mod index_lrc;
pub mod keybind;
pub(super) mod query_tab;
pub(super) mod set;
pub(super) mod status_message;
pub mod switch_tab;
pub(super) mod tmux;

impl TryFrom<&RemoteCmd> for SocketCommand {
    type Error = anyhow::Error;

    fn try_from(value: &RemoteCmd) -> Result<Self> {
        log::debug!(value:?; "Got remote command");

        match value {
            RemoteCmd::IndexLrc { path } => {
                Ok(SocketCommand::IndexLrc(IndexLrcCommand { path: path.clone() }))
            }
            RemoteCmd::Status { message, level, timeout } => {
                Ok(SocketCommand::StatusMessage(StatusMessageCommand {
                    level: match level {
                        crate::config::cli::Level::Info => crate::shared::events::Level::Info,
                        crate::config::cli::Level::Error => crate::shared::events::Level::Error,
                        crate::config::cli::Level::Warn => crate::shared::events::Level::Warn,
                    },
                    message: message.clone(),
                    timeout: Duration::from_millis(*timeout),
                }))
            }
            RemoteCmd::Tmux { hook } => {
                Ok(SocketCommand::TmuxHook(TmuxHookCommand { hook: hook.clone() }))
            }
            RemoteCmd::Set { command: SetCommand::Config { path } } if path == "-" => {
                Ok(SocketCommand::Set(Box::new(SetIpcCommand::Config(ron::de::from_reader(
                    std::io::stdin(),
                )?))))
            }
            RemoteCmd::Set { command: SetCommand::Config { path } } => {
                let file = read_config_file(&PathBuf::from(&path))
                    .with_context(|| format!("Failed to open config file {path}"))?;
                Ok(SocketCommand::Set(Box::new(SetIpcCommand::Config(file))))
            }
            RemoteCmd::Set { command: SetCommand::Theme { path } } if path == "-" => {
                Ok(SocketCommand::Set(Box::new(SetIpcCommand::Theme(ron::de::from_reader(
                    std::io::stdin(),
                )?))))
            }
            RemoteCmd::Set { command: SetCommand::Theme { path } } => {
                let pathbuf = PathBuf::from(&path);
                let file = std::fs::File::open(&pathbuf)
                    .with_context(|| format!("Failed to open theme file {path}"))?;
                let read = std::io::BufReader::new(file);

                Ok(SocketCommand::Set(Box::new(SetIpcCommand::Theme(ron::de::from_reader(read)?))))
            }
            RemoteCmd::Keybind { key } => {
                Ok(SocketCommand::Keybind(KeybindCommand { key: key.clone() }))
            }
            RemoteCmd::SwitchTab { tab } => {
                Ok(SocketCommand::SwitchTab(SwitchTabCommand { tab: tab.clone() }))
            }
            RemoteCmd::Query { targets } => {
                Ok(SocketCommand::Query(QueryCommand { targets: targets.clone() }))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use crate::{
        config::cli::{Level as CliLevel, RemoteCmd, RemoteCommandQuery, SetCommand},
        shared::{events::Level, ipc::SocketCommand},
    };

    #[test]
    fn converts_index_lrc_command() {
        let cmd = RemoteCmd::IndexLrc { path: PathBuf::from("/tmp/test.lrc") };
        let socket_cmd = SocketCommand::try_from(&cmd).expect("conversion should succeed");

        match socket_cmd {
            SocketCommand::IndexLrc(inner) => assert_eq!(inner.path, PathBuf::from("/tmp/test.lrc")),
            _ => panic!("expected IndexLrc command"),
        }
    }

    #[test]
    fn converts_status_command_level_and_timeout() {
        let cmd = RemoteCmd::Status {
            message: "hello".to_string(),
            level: CliLevel::Warn,
            timeout: 1234,
        };
        let socket_cmd = SocketCommand::try_from(&cmd).expect("conversion should succeed");

        match socket_cmd {
            SocketCommand::StatusMessage(inner) => {
                assert_eq!(inner.message, "hello");
                assert_eq!(inner.level, Level::Warn);
                assert_eq!(inner.timeout, std::time::Duration::from_millis(1234));
            }
            _ => panic!("expected StatusMessage command"),
        }
    }

    #[test]
    fn converts_tmux_command() {
        let cmd = RemoteCmd::Tmux { hook: "client-session-changed".to_string() };
        let socket_cmd = SocketCommand::try_from(&cmd).expect("conversion should succeed");

        match socket_cmd {
            SocketCommand::TmuxHook(inner) => assert_eq!(inner.hook, "client-session-changed"),
            _ => panic!("expected TmuxHook command"),
        }
    }

    #[test]
    fn converts_query_command_targets() {
        let cmd = RemoteCmd::Query { targets: vec![RemoteCommandQuery::ActiveTab] };
        let socket_cmd = SocketCommand::try_from(&cmd).expect("conversion should succeed");

        match socket_cmd {
            SocketCommand::Query(inner) => assert_eq!(inner.targets, vec![RemoteCommandQuery::ActiveTab]),
            _ => panic!("expected Query command"),
        }
    }

    #[test]
    fn converts_set_config_from_file() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/example_config.ron");
        let cmd = RemoteCmd::Set {
            command: SetCommand::Config { path: path.to_string_lossy().to_string() },
        };

        let socket_cmd = SocketCommand::try_from(&cmd).expect("config file should be readable");
        match socket_cmd {
            SocketCommand::Set(_) => {}
            _ => panic!("expected Set command"),
        }
    }

    #[test]
    fn converts_set_theme_from_file() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/example_theme.ron");
        let cmd = RemoteCmd::Set {
            command: SetCommand::Theme { path: path.to_string_lossy().to_string() },
        };

        let socket_cmd = SocketCommand::try_from(&cmd).expect("theme file should be readable");
        match socket_cmd {
            SocketCommand::Set(_) => {}
            _ => panic!("expected Set command"),
        }
    }

    #[test]
    fn set_config_returns_error_for_missing_file() {
        let cmd = RemoteCmd::Set {
            command: SetCommand::Config {
                path: "/definitely/missing/config.ron".to_string(),
            },
        };

        let err = SocketCommand::try_from(&cmd).expect_err("missing config file should fail");
        assert!(err.to_string().contains("Failed to open config file"));
    }

    #[test]
    fn set_theme_returns_error_for_missing_file() {
        let cmd = RemoteCmd::Set {
            command: SetCommand::Theme { path: "/definitely/missing/theme.ron".to_string() },
        };

        let err = SocketCommand::try_from(&cmd).expect_err("missing theme file should fail");
        assert!(err.to_string().contains("Failed to open theme file"));
    }
}
