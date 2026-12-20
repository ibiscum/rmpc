use std::time::Duration;

use anyhow::Result;
use crossbeam::channel::Sender;
use serde::{Deserialize, Serialize};

use crate::{
    AppEvent,
    WorkRequest,
    config::Config,
    shared::{
        events::Level,
        ipc::{IpcStream, SocketCommandExecute},
    },
};

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct StatusMessageCommand {
    pub(crate) message: String,
    pub(crate) level: Level,
    pub(crate) timeout: Duration,
}

impl SocketCommandExecute for StatusMessageCommand {
    fn execute(
        self,
        event_tx: &Sender<AppEvent>,
        _work_tx: &Sender<WorkRequest>,
        _stream: IpcStream,
        _config: &Config,
    ) -> Result<()> {
        event_tx.send(AppEvent::Status(self.message, self.level, self.timeout))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::{os::unix::net::UnixStream, time::Duration};

    use crossbeam::channel;

    use crate::{config::Config, shared::events::Level, shared::ipc::SocketCommandExecute};

    use super::*;

    fn dummy_stream() -> IpcStream {
        let (server, _peer) = UnixStream::pair().expect("UnixStream pair should be created");
        IpcStream::from(server)
    }

    #[test]
    fn execute_sends_status_event_with_exact_payload() {
        let (event_tx, event_rx) = channel::unbounded::<AppEvent>();
        let work_tx = channel::unbounded::<WorkRequest>().0;
        let cmd = StatusMessageCommand {
            message: "hello".to_string(),
            level: Level::Warn,
            timeout: Duration::from_millis(1500),
        };

        cmd.execute(&event_tx, &work_tx, dummy_stream(), &Config::default())
            .expect("status command should succeed");

        match event_rx.recv().expect("status event should be sent") {
            AppEvent::Status(message, level, timeout) => {
                assert_eq!(message, "hello");
                assert!(matches!(level, Level::Warn));
                assert_eq!(timeout, Duration::from_millis(1500));
            }
            _ => panic!("expected AppEvent::Status"),
        }
    }

    #[test]
    fn execute_returns_error_when_event_channel_disconnected() {
        let (event_tx, event_rx) = channel::unbounded::<AppEvent>();
        drop(event_rx);
        let work_tx = channel::unbounded::<WorkRequest>().0;
        let cmd = StatusMessageCommand {
            message: "hello".to_string(),
            level: Level::Info,
            timeout: Duration::from_secs(1),
        };

        cmd.execute(&event_tx, &work_tx, dummy_stream(), &Config::default())
            .expect_err("disconnected event channel should fail");
    }

    #[test]
    fn execute_supports_zero_timeout() {
        let (event_tx, event_rx) = channel::unbounded::<AppEvent>();
        let work_tx = channel::unbounded::<WorkRequest>().0;
        let cmd = StatusMessageCommand {
            message: "instant".to_string(),
            level: Level::Info,
            timeout: Duration::from_millis(0),
        };

        cmd.execute(&event_tx, &work_tx, dummy_stream(), &Config::default())
            .expect("status command with zero timeout should succeed");

        match event_rx.recv().expect("status event should be sent") {
            AppEvent::Status(message, level, timeout) => {
                assert_eq!(message, "instant");
                assert!(matches!(level, Level::Info));
                assert_eq!(timeout, Duration::from_millis(0));
            }
            _ => panic!("expected AppEvent::Status"),
        }
    }
}
