use std::{
    io::{BufRead, BufReader},
    os::unix::fs::FileTypeExt,
    os::unix::net::UnixListener,
    path::{Path, PathBuf},
    sync::Arc,
};

use anyhow::{Context, Result, bail};
use crossbeam::channel::Sender;

use crate::{
    AppEvent,
    WorkRequest,
    config::Config,
    shared::{
        ipc::{SocketCommand, SocketCommandExecute, get_socket_path},
        macros::try_cont,
    },
    try_skip,
};

pub(crate) fn init(
    event_tx: Sender<AppEvent>,
    work_tx: Sender<WorkRequest>,
    config: Arc<Config>,
) -> Result<SocketGuard> {
    let pid = std::process::id();
    let addr = get_socket_path(pid);
    prepare_socket_path_for_bind(&addr)?;
    let guard = SocketGuard(addr.clone());
    let listener = UnixListener::bind(&addr).context("Failed to bind to unix socket")?;

    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let stream = try_cont!(stream, "Failed to connect to socket client");
            let mut reader = BufReader::new(&stream);

            let mut buf = String::new();
            let bytes_read = try_cont!(reader.read_line(&mut buf), "Failed to read from socket client");
            if bytes_read == 0 {
                log::warn!("Received empty socket payload");
                continue;
            }
            let command = try_cont!(parse_socket_command(&buf), "Failed to parse socket command");

            log::debug!(command:?, addr:?; "Got command from unix socket");
            try_skip!(
                command.execute(&event_tx, &work_tx, stream.into(), &config),
                "Socket command execution failed"
            );
        }
    });
    Ok(guard)
}

/// The guard handles deletion of the unix domain socket upon dropping
#[must_use]
pub struct SocketGuard(PathBuf);
impl Drop for SocketGuard {
    fn drop(&mut self) {
        // Ignore, the app is exiting, there's nothing else we can do
        _ = std::fs::remove_file(&self.0);
    }
}

fn prepare_socket_path_for_bind(path: &Path) -> Result<()> {
    let metadata = match std::fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(err) => return Err(err).with_context(|| format!("Failed to inspect '{}'", path.display())),
    };

    if !metadata.file_type().is_socket() {
        bail!("Refusing to remove non-socket path '{}'", path.display());
    }

    std::fs::remove_file(path)
        .with_context(|| format!("Failed to remove stale socket '{}'", path.display()))?;
    Ok(())
}

fn parse_socket_command(payload: &str) -> Result<SocketCommand> {
    let payload = payload.trim();
    if payload.is_empty() {
        bail!("Empty socket command payload");
    }
    Ok(serde_json::from_str(payload)?)
}

#[cfg(test)]
mod tests {
    use std::{
        path::PathBuf,
        time::{SystemTime, UNIX_EPOCH},
    };

    use crate::{
        config::cli::{RemoteCmd, RemoteCommandQuery},
        shared::ipc::SocketCommand,
    };

    use super::*;

    fn test_socket_path() -> PathBuf {
        let mut path = std::env::temp_dir();
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock should be after unix epoch")
            .as_nanos();
        path.push(format!("rmpc-socket-test-{}-{nanos}.sock", std::process::id()));
        path
    }

    #[test]
    fn prepare_socket_path_removes_stale_socket_file() {
        let path = test_socket_path();
        let listener = UnixListener::bind(&path).expect("socket should bind");
        drop(listener);
        assert!(path.exists());

        prepare_socket_path_for_bind(&path).expect("stale socket should be removable");
        assert!(!path.exists());
    }

    #[test]
    fn prepare_socket_path_rejects_non_socket_path() {
        let path = test_socket_path();
        std::fs::File::create(&path).expect("regular file should be creatable");

        let err = prepare_socket_path_for_bind(&path).expect_err("regular file should be rejected");
        assert!(err.to_string().contains("Refusing to remove non-socket path"));

        std::fs::remove_file(path).expect("test file should be removable");
    }

    #[test]
    fn prepare_socket_path_allows_missing_path() {
        let path = test_socket_path();
        if path.exists() {
            std::fs::remove_file(&path).expect("stale test path should be removable");
        }

        prepare_socket_path_for_bind(&path).expect("missing path should be accepted");
    }

    #[test]
    fn parse_socket_command_rejects_empty_payload() {
        let err = parse_socket_command(" \n\t ").expect_err("empty payload should fail");
        assert!(err.to_string().contains("Empty socket command payload"));
    }

    #[test]
    fn parse_socket_command_rejects_invalid_json_payload() {
        let err =
            parse_socket_command("{ definitely not valid json }").expect_err("invalid json should fail");
        let err_message = err.to_string();
        assert!(!err_message.is_empty());
        assert!(!err_message.contains("Empty socket command payload"));
    }

    #[test]
    fn parse_socket_command_parses_valid_command() {
        let remote_cmd = RemoteCmd::Query { targets: vec![RemoteCommandQuery::ActiveTab] };
        let socket_cmd = SocketCommand::try_from(&remote_cmd).expect("command conversion should succeed");
        let payload = serde_json::to_string(&socket_cmd).expect("command should serialize");

        let parsed = parse_socket_command(&payload).expect("payload should parse");
        match parsed {
            SocketCommand::Query(query) => {
                assert_eq!(query.targets, vec![RemoteCommandQuery::ActiveTab]);
            }
            other => panic!("unexpected command variant: {other:?}"),
        }
    }

    #[test]
    fn parse_socket_command_parses_payload_with_whitespace() {
        let remote_cmd = RemoteCmd::Query { targets: vec![RemoteCommandQuery::ActiveTab] };
        let socket_cmd = SocketCommand::try_from(&remote_cmd).expect("command conversion should succeed");
        let payload = format!("  {}\n", serde_json::to_string(&socket_cmd).expect("serialize"));

        let parsed = parse_socket_command(&payload).expect("payload with whitespace should parse");
        match parsed {
            SocketCommand::Query(query) => {
                assert_eq!(query.targets, vec![RemoteCommandQuery::ActiveTab]);
            }
            other => panic!("unexpected command variant: {other:?}"),
        }
    }

    #[test]
    fn socket_guard_drop_ignores_missing_file() {
        let path = test_socket_path();
        let guard = SocketGuard(path);
        drop(guard);
    }
}
