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
pub(crate) struct SwitchTabCommand {
    pub(crate) tab: String,
}

impl SocketCommandExecute for SwitchTabCommand {
    fn execute(
        self,
        event_tx: &Sender<AppEvent>,
        _work_tx: &Sender<WorkRequest>,
        _stream: IpcStream,
        _config: &Config,
    ) -> Result<()> {
        // Skipping validation here due to config hot reload, the config passed
        // here might be stale since hot reloading only updates config
        // in the main thread. Let the main event loop handle validation
        // with the current config.
        event_tx.send(AppEvent::RemoteSwitchTab { tab_name: self.tab })?;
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
    fn execute_sends_remote_switch_tab_event_verbatim() {
        let (event_tx, event_rx) = channel::unbounded::<AppEvent>();
        let work_tx = channel::unbounded::<WorkRequest>().0;
        let cmd = SwitchTabCommand { tab: "QuEuE".to_string() };

        cmd.execute(&event_tx, &work_tx, dummy_stream(), &Config::default())
            .expect("switch tab command should succeed");

        match event_rx.recv().expect("event should be sent") {
            AppEvent::RemoteSwitchTab { tab_name } => assert_eq!(tab_name, "QuEuE"),
            _ => panic!("expected RemoteSwitchTab event"),
        }
    }

    #[test]
    fn execute_returns_error_when_event_channel_disconnected() {
        let (event_tx, event_rx) = channel::unbounded::<AppEvent>();
        drop(event_rx);
        let work_tx = channel::unbounded::<WorkRequest>().0;
        let cmd = SwitchTabCommand { tab: "Queue".to_string() };

        cmd.execute(&event_tx, &work_tx, dummy_stream(), &Config::default())
            .expect_err("disconnected event channel should fail");
    }
}
