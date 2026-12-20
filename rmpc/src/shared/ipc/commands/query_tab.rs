use anyhow::Result;
use crossbeam::channel::Sender;
use serde::{Deserialize, Serialize};

use crate::{
    AppEvent,
    WorkRequest,
    config::{Config, cli::RemoteCommandQuery},
    shared::ipc::{IpcStream, SocketCommandExecute},
};

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct QueryCommand {
    pub targets: Vec<RemoteCommandQuery>,
}

impl SocketCommandExecute for QueryCommand {
    fn execute(
        self,
        event_tx: &Sender<AppEvent>,
        _work_tx: &Sender<WorkRequest>,
        stream: IpcStream,
        _config: &Config,
    ) -> Result<()> {
        event_tx
            .send(AppEvent::IpcQuery { stream, targets: self.targets })
            .map_err(|err| anyhow::anyhow!("Failed to send Query event: {err}"))?;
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
    fn execute_sends_ipc_query_event_with_targets() {
        let (event_tx, event_rx) = channel::unbounded::<AppEvent>();
        let work_tx = channel::unbounded::<WorkRequest>().0;
        let command = QueryCommand { targets: vec![RemoteCommandQuery::ActiveTab] };

        command
            .execute(&event_tx, &work_tx, dummy_stream(), &Config::default())
            .expect("query execute should succeed");

        match event_rx.recv().expect("event should be sent") {
            AppEvent::IpcQuery { targets, .. } => {
                assert_eq!(targets, vec![RemoteCommandQuery::ActiveTab]);
            }
            _ => panic!("expected AppEvent::IpcQuery"),
        }
    }

    #[test]
    fn execute_returns_error_when_event_channel_is_disconnected() {
        let (event_tx, event_rx) = channel::unbounded::<AppEvent>();
        drop(event_rx);
        let work_tx = channel::unbounded::<WorkRequest>().0;
        let command = QueryCommand { targets: vec![RemoteCommandQuery::ActiveTab] };

        let err = command
            .execute(&event_tx, &work_tx, dummy_stream(), &Config::default())
            .expect_err("query execute should fail when event channel is disconnected");
        assert!(err.to_string().contains("Failed to send Query event"));
    }
}
