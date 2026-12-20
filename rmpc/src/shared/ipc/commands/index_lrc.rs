use std::path::PathBuf;

use anyhow::{Result, bail};
use crossbeam::channel::Sender;
use serde::{Deserialize, Serialize};

use crate::{
    AppEvent,
    WorkRequest,
    config::Config,
    shared::ipc::{IpcStream, SocketCommandExecute},
};

#[derive(Debug, Deserialize, Serialize)]
pub(crate) struct IndexLrcCommand {
    pub(crate) path: PathBuf,
}

impl SocketCommandExecute for IndexLrcCommand {
    fn execute(
        self,
        _event_tx: &Sender<AppEvent>,
        work_tx: &Sender<WorkRequest>,
        _stream: IpcStream,
        _config: &Config,
    ) -> Result<()> {
        if !self.path.is_absolute() {
            bail!("Expected absolute path for LRC indexing, got '{}'", self.path.display());
        }
        work_tx.send(WorkRequest::IndexSingleLrc { path: self.path })?;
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
    fn execute_sends_index_single_lrc_request_for_absolute_path() {
        let event_tx = channel::unbounded::<AppEvent>().0;
        let (work_tx, work_rx) = channel::unbounded::<WorkRequest>();

        let cmd = IndexLrcCommand { path: PathBuf::from("/tmp/test.lrc") };
        cmd.execute(&event_tx, &work_tx, dummy_stream(), &Config::default())
            .expect("execute should succeed");

        match work_rx.recv().expect("work request should be sent") {
            WorkRequest::IndexSingleLrc { path } => assert_eq!(path, PathBuf::from("/tmp/test.lrc")),
            _ => panic!("unexpected work request variant"),
        }
    }

    #[test]
    fn execute_returns_error_when_work_channel_is_disconnected() {
        let (work_tx, work_rx) = channel::unbounded::<WorkRequest>();
        drop(work_rx);
        let event_tx = channel::unbounded::<AppEvent>().0;
        let cmd = IndexLrcCommand { path: PathBuf::from("/tmp/test.lrc") };

        let err = cmd
            .execute(&event_tx, &work_tx, dummy_stream(), &Config::default())
            .expect_err("execute should fail when work channel is disconnected");
        assert!(err.to_string().contains("sending on a disconnected channel"));
    }

    #[test]
    fn execute_rejects_relative_path() {
        let event_tx = channel::unbounded::<AppEvent>().0;
        let (work_tx, _work_rx) = channel::unbounded::<WorkRequest>();
        let cmd = IndexLrcCommand { path: PathBuf::from("relative/test.lrc") };

        let err = cmd
            .execute(&event_tx, &work_tx, dummy_stream(), &Config::default())
            .expect_err("relative path should be rejected");
        assert!(err.to_string().contains("Expected absolute path for LRC indexing"));
    }
}
