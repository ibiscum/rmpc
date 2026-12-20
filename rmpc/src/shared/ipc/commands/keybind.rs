use anyhow::Result;
use crossbeam::channel::Sender;
use crossterm::event::KeyEvent;
use serde::{Deserialize, Serialize};

use crate::{
    AppEvent,
    WorkRequest,
    config::{Config, keys::key::KeySequence},
    shared::ipc::{IpcStream, SocketCommandExecute},
};

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct KeybindCommand {
    pub(crate) key: String,
}

impl SocketCommandExecute for KeybindCommand {
    fn execute(
        self,
        event_tx: &Sender<AppEvent>,
        _work_tx: &Sender<WorkRequest>,
        stream: IpcStream,
        _config: &Config,
    ) -> Result<()> {
        match self.key.parse::<KeySequence>() {
            Ok(seq) => {
                for key in seq {
                    let crossterm_event = KeyEvent::new(key.key, key.modifiers);
                    event_tx.send(AppEvent::UserKeyInput(crossterm_event))?;
                }
            }
            Err(err) => {
                let err = anyhow::anyhow!("Failed to parse key '{}': {}", self.key, err);
                stream.error(err.to_string());
                return Err(err);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::{
        io::BufRead,
        os::unix::net::UnixStream,
    };

    use crossbeam::channel;
    use crossterm::event::{KeyCode, KeyModifiers};

    use crate::{config::Config, shared::ipc::SocketCommandExecute};

    use super::*;

    fn ipc_stream_pair() -> (IpcStream, UnixStream) {
        let (server, client) = UnixStream::pair().expect("UnixStream pair should be created");
        (IpcStream::from(server), client)
    }

    #[test]
    fn execute_returns_error_for_invalid_key_sequence() {
        let (event_tx, _event_rx) = channel::unbounded::<AppEvent>();
        let work_tx = channel::unbounded::<WorkRequest>().0;
        let (stream, peer) = ipc_stream_pair();
        let cmd = KeybindCommand { key: String::new() };

        let err = cmd
            .execute(&event_tx, &work_tx, stream, &Config::default())
            .expect_err("invalid key sequence should fail");
        assert!(err.to_string().contains("Failed to parse key"));

        let mut line = String::new();
        std::io::BufReader::new(peer)
            .read_line(&mut line)
            .expect("ipc peer should receive error response");
        assert!(line.starts_with("error: Failed to parse key"));
    }

    #[test]
    fn execute_returns_error_when_event_channel_is_disconnected() {
        let (event_tx, event_rx) = channel::unbounded::<AppEvent>();
        drop(event_rx);
        let work_tx = channel::unbounded::<WorkRequest>().0;
        let (stream, _peer) = ipc_stream_pair();
        let cmd = KeybindCommand { key: "a".to_string() };

        let err = cmd
            .execute(&event_tx, &work_tx, stream, &Config::default())
            .expect_err("disconnected event channel should fail");
        assert!(err.to_string().contains("sending on a disconnected channel"));
    }

    #[test]
    fn execute_emits_all_keys_in_order_for_multi_key_sequence() {
        let (event_tx, event_rx) = channel::unbounded::<AppEvent>();
        let work_tx = channel::unbounded::<WorkRequest>().0;
        let (stream, _peer) = ipc_stream_pair();
        let cmd = KeybindCommand { key: "ab".to_string() };

        cmd.execute(&event_tx, &work_tx, stream, &Config::default())
            .expect("multi-key sequence should succeed");

        let first = event_rx.recv().expect("first key should be sent");
        let second = event_rx.recv().expect("second key should be sent");

        match first {
            AppEvent::UserKeyInput(ev) => assert_eq!(ev.code, KeyCode::Char('a')),
            _ => panic!("expected first key event"),
        }
        match second {
            AppEvent::UserKeyInput(ev) => assert_eq!(ev.code, KeyCode::Char('b')),
            _ => panic!("expected second key event"),
        }
    }

    #[test]
    fn execute_preserves_modifiers() {
        let (event_tx, event_rx) = channel::unbounded::<AppEvent>();
        let work_tx = channel::unbounded::<WorkRequest>().0;
        let (stream, _peer) = ipc_stream_pair();
        let cmd = KeybindCommand { key: "<C-a>".to_string() };

        cmd.execute(&event_tx, &work_tx, stream, &Config::default())
            .expect("modified key sequence should succeed");

        let event = event_rx.recv().expect("modified key should be sent");
        match event {
            AppEvent::UserKeyInput(ev) => {
                assert_eq!(ev.code, KeyCode::Char('a'));
                assert!(ev.modifiers.contains(KeyModifiers::CONTROL));
            }
            _ => panic!("expected key event"),
        }
    }
}
