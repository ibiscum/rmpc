use std::{
    io::{BufRead, Cursor, Read},
    sync::Arc,
};

use anyhow::Result;
use crossbeam::channel::{Receiver, Sender};

use crate::{
    config::{Config, cli_config::CliConfig},
    shared::{
        events::{AppEvent, ClientRequest, LoadAlbumArtResult, WorkDone, WorkRequest},
        lrc::LrcIndex,
        macros::try_skip,
        mpd_query::MpdCommand as QueryCmd,
        ytdlp::{YtDlp, YtDlpDownloadError},
    },
};

pub fn init(
    work_rx: Receiver<WorkRequest>,
    client_tx: Sender<ClientRequest>,
    event_tx: Sender<AppEvent>,
    config: Arc<Config>,
) -> std::io::Result<std::thread::JoinHandle<()>> {
    std::thread::Builder::new().name("work".to_owned()).spawn(move || {
        let ytdlp =
            config.cache_dir.as_ref().map(|dir| YtDlp::new(dir.clone(), &config.extra_yt_dlp_args));
        let cli_config = config.as_ref().into();
        while let Ok(req) = work_rx.recv() {
            let result = handle_work_request(req, &client_tx, &cli_config, ytdlp.as_ref());
            try_skip!(
                event_tx.send(AppEvent::WorkDone(result)),
                "Failed to send work done notification"
            );
        }
    })
}

fn handle_work_request(
    request: WorkRequest,
    client_tx: &Sender<ClientRequest>,
    config: &CliConfig,
    ytdlp: Option<&YtDlp>,
) -> Result<WorkDone> {
    const YTDLP_CACHE_DIR_ERROR: &str = "Youtube support requires 'cache_dir' to be configured";

    match request {
        WorkRequest::Command(command) => {
            let callback = command.execute(config)?; // TODO log
            client_tx
                .send(ClientRequest::Command(QueryCmd { callback }))
                .map_err(|err| anyhow::anyhow!("Failed to send client request to complete command: {err}"))?;
            Ok(WorkDone::None)
        }
        WorkRequest::IndexSingleLrc { path } => {
            let metadata = LrcIndex::index_single(&path)?;
            Ok(WorkDone::SingleLrcIndexed { path, metadata })
        }
        WorkRequest::ResizeImage(fn_once) => Ok(WorkDone::ImageResized { data: fn_once() }),
        WorkRequest::SearchYt { query, kind, limit, interactive, position } => {
            require_ytdlp(ytdlp, YTDLP_CACHE_DIR_ERROR)?;

            let limit = if interactive { limit } else { 1 };
            let items = YtDlp::search(kind, &query, limit)?;

            Ok(WorkDone::SearchYtResults { items, position, interactive })
        }
        WorkRequest::YtDlpDownload { id, url } => {
            let Some(ytdlp) = ytdlp else {
                return Ok(WorkDone::YtDlpDownloaded {
                    id,
                    result: Err(YtDlpDownloadError::InvalidConfig(
                        YTDLP_CACHE_DIR_ERROR,
                    )),
                });
            };

            let result = ytdlp.download_single(&url);
            Ok(WorkDone::YtDlpDownloaded { id, result })
        }
        WorkRequest::YtDlpResolvePlaylist { playlist } => {
            let ytdlp = require_ytdlp(ytdlp, YTDLP_CACHE_DIR_ERROR)?;

            let result = ytdlp.resolve_playlist_urls(&playlist)?;
            Ok(WorkDone::YtDlpPlaylistResolved { urls: result })
        }
        WorkRequest::LoadAlbumArt { file, loader } => {
            let Some((program, args)) = loader.split_first() else {
                return Ok(WorkDone::AlbumArtLoaded {
                    result: LoadAlbumArtResult::Failure {
                        file,
                        message: "no album art loader specified".to_string(),
                    },
                });
            };

            let mut cmd = std::process::Command::new(program);
            cmd.args(args);
            cmd.env("FILE", &file);

            let result = match cmd.output() {
                Ok(result) => result,
                Err(err) => {
                    return Ok(WorkDone::AlbumArtLoaded {
                        result: LoadAlbumArtResult::Failure {
                            file,
                            message: format!("failed to execute album art loader: {err}"),
                        },
                    });
                }
            };

            if !result.status.success() {
                return Ok(WorkDone::AlbumArtLoaded {
                    result: LoadAlbumArtResult::Failure {
                        file,
                        message: format!(
                            "exited with a non-zero exit code: {:?}",
                            result.status.code()
                        ),
                    },
                });
            }

            Ok(WorkDone::AlbumArtLoaded { result: parse_album_art_loader_output(file, result.stdout)? })
        }
    }
}

fn require_ytdlp<'a>(ytdlp: Option<&'a YtDlp>, error_message: &'static str) -> Result<&'a YtDlp> {
    ytdlp.ok_or_else(|| anyhow::anyhow!(error_message))
}

fn parse_album_art_loader_output(file: String, stdout: Vec<u8>) -> Result<LoadAlbumArtResult> {
    let mut cursor = Cursor::new(stdout);
    let mut buf = String::new();
    let mut bytes_to_read = None;

    let result = loop {
        buf.clear();
        let bytes_read = cursor.read_line(&mut buf)?;
        if bytes_read == 0 {
            break LoadAlbumArtResult::Failure {
                file,
                message: "invalid album art loader output".to_string(),
            };
        }

        let trimmed = buf.trim();
        if trimmed.is_empty() {
            continue;
        }

        match trimmed.split_once(':').map(|(a, b)| (a.trim(), b.trim())) {
            Some(("size", size)) => match size.parse::<usize>() {
                Ok(size) => {
                    bytes_to_read = Some(size);
                }
                Err(err) => {
                    break LoadAlbumArtResult::Failure {
                        file,
                        message: format!("invalid album art loader size value: {size}, error: {err}"),
                    };
                }
            },
            Some(("action", action)) => match action {
                "display" => {
                    let Some(bytes) = bytes_to_read else {
                        break LoadAlbumArtResult::Failure {
                            file,
                            message: "missing album art loader size before display action".to_string(),
                        };
                    };
                    let mut data = vec![0u8; bytes];
                    if let Err(e) = cursor.read_exact(&mut data) {
                        break LoadAlbumArtResult::Failure {
                            file,
                            message: format!("failed to read album art loader binary data: {e}"),
                        };
                    }
                    break LoadAlbumArtResult::Loaded { file, data };
                }
                "displaydefault" => {
                    break LoadAlbumArtResult::DisplayDefault { file };
                }
                "fallback" => {
                    break LoadAlbumArtResult::Fallback { file };
                }
                action => {
                    break LoadAlbumArtResult::Failure {
                        file,
                        message: format!(
                            "unknown album art loader action: {action}, possible actions are: display, displaydefault, fallback"
                        ),
                    };
                }
            },
            Some((k, v)) => {
                log::warn!("Unknown album art loader output key: {k} with value: {v}");
            }
            None => {
                log::warn!("Unknown album art loader output line: {trimmed}");
            }
        }
    };

    Ok(result)
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use crossbeam::channel;

    use crate::{
        config::cli::Command,
        shared::{
            events::WorkRequest,
            ytdlp::{DownloadId, YtDlpHost, YtDlpItem, YtDlpPlaylist},
        },
    };

    use super::*;

    fn cli_config() -> CliConfig {
        (&Config::default()).into()
    }

    #[test]
    fn command_request_returns_error_when_client_channel_is_disconnected() {
        let (tx, rx) = channel::unbounded::<ClientRequest>();
        drop(rx);
        let req = WorkRequest::Command(Command::Pause);

        let err = handle_work_request(req, &tx, &cli_config(), None).expect_err("send should fail");
        assert!(err.to_string().contains("Failed to send client request to complete command"));
    }

    #[test]
    fn search_yt_requires_cache_dir() {
        let (tx, _rx) = channel::unbounded::<ClientRequest>();
        let req = WorkRequest::SearchYt {
            query: "demo".to_string(),
            kind: YtDlpHost::Youtube,
            limit: 3,
            interactive: false,
            position: None,
        };

        let err = handle_work_request(req, &tx, &cli_config(), None).expect_err("missing config should fail");
        assert!(err
            .to_string()
            .contains("Youtube support requires 'cache_dir' to be configured"));
    }

    #[test]
    fn resolve_playlist_requires_cache_dir() {
        let (tx, _rx) = channel::unbounded::<ClientRequest>();
        let req = WorkRequest::YtDlpResolvePlaylist {
            playlist: YtDlpPlaylist { kind: YtDlpHost::Youtube, id: "p".to_string() },
        };

        let err = handle_work_request(req, &tx, &cli_config(), None).expect_err("missing config should fail");
        assert!(err
            .to_string()
            .contains("Youtube support requires 'cache_dir' to be configured"));
    }

    #[test]
    fn ytdlp_download_returns_workdone_error_when_cache_dir_missing() {
        let (tx, _rx) = channel::unbounded::<ClientRequest>();
        let req = WorkRequest::YtDlpDownload {
            id: DownloadId::new(),
            url: YtDlpItem {
                id: "abc".to_string(),
                filename: "abc".to_string(),
                kind: YtDlpHost::Youtube,
            },
        };

        let done = handle_work_request(req, &tx, &cli_config(), None).expect("request should complete");
        match done {
            WorkDone::YtDlpDownloaded { result: Err(YtDlpDownloadError::InvalidConfig(msg)), .. } => {
                assert_eq!(msg, "Youtube support requires 'cache_dir' to be configured");
            }
            other => panic!("unexpected result: {other:?}"),
        }
    }

    #[test]
    fn parse_album_art_output_ignores_blank_lines_before_action() {
        let stdout = b"\n\nsize: 3\naction: display\nabc".to_vec();
        let result = parse_album_art_loader_output("song.mp3".to_string(), stdout)
            .expect("parser should not error");

        match result {
            LoadAlbumArtResult::Loaded { file, data } => {
                assert_eq!(file, "song.mp3");
                assert_eq!(data, b"abc");
            }
            other => panic!("unexpected parse result: {other:?}"),
        }
    }

    #[test]
    fn parse_album_art_output_reports_missing_size_for_display() {
        let stdout = b"action: display\n".to_vec();
        let result = parse_album_art_loader_output("song.mp3".to_string(), stdout)
            .expect("parser should not error");

        match result {
            LoadAlbumArtResult::Failure { message, .. } => {
                assert!(message.contains("missing album art loader size before display action"));
            }
            other => panic!("unexpected parse result: {other:?}"),
        }
    }

    #[test]
    fn parse_album_art_output_reports_invalid_size() {
        let stdout = b"size: nope\naction: display\n".to_vec();
        let result = parse_album_art_loader_output("song.mp3".to_string(), stdout)
            .expect("parser should not error");

        match result {
            LoadAlbumArtResult::Failure { message, .. } => {
                assert!(message.contains("invalid album art loader size value"));
            }
            other => panic!("unexpected parse result: {other:?}"),
        }
    }

    #[test]
    fn parse_album_art_output_reports_unknown_action() {
        let stdout = b"action: invalid\n".to_vec();
        let result = parse_album_art_loader_output("song.mp3".to_string(), stdout)
            .expect("parser should not error");

        match result {
            LoadAlbumArtResult::Failure { message, .. } => {
                assert!(message.contains("unknown album art loader action"));
            }
            other => panic!("unexpected parse result: {other:?}"),
        }
    }

    #[test]
    fn parse_album_art_output_supports_displaydefault_action() {
        let stdout = b"action: displaydefault\n".to_vec();
        let result = parse_album_art_loader_output("song.mp3".to_string(), stdout)
            .expect("parser should not error");

        match result {
            LoadAlbumArtResult::DisplayDefault { file } => {
                assert_eq!(file, "song.mp3");
            }
            other => panic!("unexpected parse result: {other:?}"),
        }
    }

    #[test]
    fn parse_album_art_output_supports_fallback_action() {
        let stdout = b"action: fallback\n".to_vec();
        let result = parse_album_art_loader_output("song.mp3".to_string(), stdout)
            .expect("parser should not error");

        match result {
            LoadAlbumArtResult::Fallback { file } => {
                assert_eq!(file, "song.mp3");
            }
            other => panic!("unexpected parse result: {other:?}"),
        }
    }

    #[test]
    fn parse_album_art_output_reports_short_binary_payload() {
        let stdout = b"size: 4\naction: display\nab".to_vec();
        let result = parse_album_art_loader_output("song.mp3".to_string(), stdout)
            .expect("parser should not error");

        match result {
            LoadAlbumArtResult::Failure { message, .. } => {
                assert!(message.contains("failed to read album art loader binary data"));
            }
            other => panic!("unexpected parse result: {other:?}"),
        }
    }

    #[test]
    fn parse_album_art_output_reports_invalid_output_at_eof() {
        let stdout = Vec::new();
        let result = parse_album_art_loader_output("song.mp3".to_string(), stdout)
            .expect("parser should not error");

        match result {
            LoadAlbumArtResult::Failure { message, .. } => {
                assert_eq!(message, "invalid album art loader output");
            }
            other => panic!("unexpected parse result: {other:?}"),
        }
    }

    #[test]
    fn parse_album_art_output_ignores_non_key_value_line() {
        let stdout = b"not-a-key-value-line\naction: fallback\n".to_vec();
        let result = parse_album_art_loader_output("song.mp3".to_string(), stdout)
            .expect("parser should not error");

        match result {
            LoadAlbumArtResult::Fallback { file } => {
                assert_eq!(file, "song.mp3");
            }
            other => panic!("unexpected parse result: {other:?}"),
        }
    }

    #[test]
    fn load_album_art_reports_failure_for_empty_loader() {
        let (tx, _rx) = channel::unbounded::<ClientRequest>();
        let req = WorkRequest::LoadAlbumArt { file: "song.mp3".to_string(), loader: Arc::new(vec![]) };
        let result = handle_work_request(req, &tx, &cli_config(), None).expect("request should complete");

        match result {
            WorkDone::AlbumArtLoaded { result: LoadAlbumArtResult::Failure { message, .. } } => {
                assert!(message.contains("no album art loader specified"));
            }
            other => panic!("unexpected result: {other:?}"),
        }
    }

    #[test]
    fn load_album_art_reports_failure_for_loader_execution_error() {
        let (tx, _rx) = channel::unbounded::<ClientRequest>();
        let req = WorkRequest::LoadAlbumArt {
            file: "song.mp3".to_string(),
            loader: Arc::new(vec!["/definitely/missing/program".to_string()]),
        };
        let result = handle_work_request(req, &tx, &cli_config(), None).expect("request should complete");

        match result {
            WorkDone::AlbumArtLoaded { result: LoadAlbumArtResult::Failure { message, .. } } => {
                assert!(message.contains("failed to execute album art loader"));
            }
            other => panic!("unexpected result: {other:?}"),
        }
    }

    #[test]
    fn load_album_art_reports_failure_for_non_zero_exit() {
        let (tx, _rx) = channel::unbounded::<ClientRequest>();
        let req = WorkRequest::LoadAlbumArt {
            file: "song.mp3".to_string(),
            loader: Arc::new(vec!["/bin/sh".to_string(), "-c".to_string(), "exit 5".to_string()]),
        };
        let result = handle_work_request(req, &tx, &cli_config(), None).expect("request should complete");

        match result {
            WorkDone::AlbumArtLoaded { result: LoadAlbumArtResult::Failure { message, .. } } => {
                assert!(message.contains("exited with a non-zero exit code"));
            }
            other => panic!("unexpected result: {other:?}"),
        }
    }
}
