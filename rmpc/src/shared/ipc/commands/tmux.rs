use anyhow::Result;
use crossbeam::channel::Sender;
use serde::{Deserialize, Serialize};

use crate::{
    AppEvent,
    WorkRequest,
    config::Config,
    shared::ipc::{IpcStream, SocketCommandExecute},
};

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct TmuxHookCommand {
    pub(crate) hook: String,
}

impl SocketCommandExecute for TmuxHookCommand {
    fn execute(
        self,
        event_tx: &Sender<AppEvent>,
        _work_tx: &Sender<WorkRequest>,
        _stream: IpcStream,
        _config: &Config,
    ) -> Result<()> {
        event_tx.send(AppEvent::TmuxHook { hook: self.hook })?;
        Ok(())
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
    fn execute_sends_tmux_hook_event() {
        let (event_tx, event_rx) = channel::unbounded::<AppEvent>();
        let work_tx = channel::unbounded::<WorkRequest>().0;
        let cmd = TmuxHookCommand { hook: "client-session-changed".to_string() };

        cmd.execute(&event_tx, &work_tx, dummy_stream(), &Config::default())
            .expect("tmux command should succeed");

        match event_rx.recv().expect("event should be sent") {
            AppEvent::TmuxHook { hook } => assert_eq!(hook, "client-session-changed"),
            _ => panic!("expected TmuxHook event"),
        }
    }

    #[test]
    fn execute_returns_error_when_event_channel_disconnected() {
        let (event_tx, event_rx) = channel::unbounded::<AppEvent>();
        drop(event_rx);
        let work_tx = channel::unbounded::<WorkRequest>().0;
        let cmd = TmuxHookCommand { hook: "hook".to_string() };

        cmd.execute(&event_tx, &work_tx, dummy_stream(), &Config::default())
            .expect_err("disconnected event channel should fail");
    }
}
