use std::{
    env,
    fs,
    io::{BufRead, BufReader, Write},
    os::unix::{
        fs::PermissionsExt,
        net::{UnixListener, UnixStream},
    },
    path::PathBuf,
};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use tracing::warn;

use crate::{
    capture::CaptureBackend,
    cli::{CaptureOptions, ScreenOptions},
    overlay::OverlaySession,
};

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind", content = "options", rename_all = "snake_case")]
pub enum DaemonRequest {
    Area(CaptureOptions),
    Screen(ScreenOptions),
}

#[derive(Debug, Serialize, Deserialize)]
struct DaemonResponse {
    ok: bool,
    error: Option<String>,
}

fn socket_path() -> Result<PathBuf> {
    let runtime_dir = env::var_os("XDG_RUNTIME_DIR")
        .context("XDG_RUNTIME_DIR is not set; cannot create the snappers daemon socket")?;
    Ok(PathBuf::from(runtime_dir).join("snappers.sock"))
}

/// Returns true if a daemon handled the request, false if no daemon is running.
pub fn try_send(request: DaemonRequest) -> Result<bool> {
    if env::var_os("XDG_RUNTIME_DIR").is_none() {
        return Ok(false);
    }
    let path = socket_path()?;
    let mut stream = match UnixStream::connect(&path) {
        Ok(stream) => stream,
        Err(error)
            if matches!(
                error.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::ConnectionRefused
            ) =>
        {
            return Ok(false);
        }
        Err(error) => {
            return Err(error).with_context(|| {
                format!("failed to connect to snappers daemon at {}", path.display())
            });
        }
    };

    serde_json::to_writer(&mut stream, &request)
        .context("failed to encode daemon request")?;
    stream.write_all(b"\n").context("failed to send daemon request")?;
    stream.flush().context("failed to flush daemon request")?;

    let mut response = String::new();
    BufReader::new(stream)
        .read_line(&mut response)
        .context("failed to read response from snappers daemon")?;
    if response.is_empty() {
        bail!("snappers daemon closed the connection without replying");
    }

    let response: DaemonResponse =
        serde_json::from_str(&response).context("invalid response from snappers daemon")?;
    if !response.ok {
        bail!(
            "snappers daemon: {}",
            response.error.unwrap_or_else(|| "unknown error".to_owned())
        );
    }

    Ok(true)
}

pub fn serve() -> Result<()> {
    let path = socket_path()?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create runtime directory {}", parent.display()))?;
    }

    if path.exists() {
        match UnixStream::connect(&path) {
            Ok(_) => bail!("snappers daemon is already running"),
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::ConnectionRefused | std::io::ErrorKind::NotFound
                ) =>
            {
                fs::remove_file(&path)
                    .with_context(|| format!("failed to remove stale socket {}", path.display()))?;
            }
            Err(error) => {
                return Err(error).with_context(|| {
                    format!("cannot inspect existing socket {}", path.display())
                });
            }
        }
    }

    let listener = UnixListener::bind(&path)
        .with_context(|| format!("failed to bind daemon socket {}", path.display()))?;
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600))
        .with_context(|| format!("failed to secure daemon socket {}", path.display()))?;

    let backend = CaptureBackend::new()?;
    let mut overlay_session: Option<OverlaySession> = None;
    println!("snappers daemon listening on {}", path.display());

    for incoming in listener.incoming() {
        match incoming {
            Ok(stream) => {
                if let Err(error) = handle_client(stream, &backend, &mut overlay_session) {
                    warn!("daemon request failed: {error:#}");
                }
            }
            Err(error) => warn!("failed to accept daemon connection: {error}"),
        }
    }

    let _ = fs::remove_file(path);
    Ok(())
}

fn handle_client(
    mut stream: UnixStream,
    backend: &CaptureBackend,
    overlay_session: &mut Option<OverlaySession>,
) -> Result<()> {
    let mut request_line = String::new();
    BufReader::new(stream.try_clone()?)
        .read_line(&mut request_line)
        .context("failed to read daemon request")?;

    let response = if request_line.trim().is_empty() {
        DaemonResponse {
            ok: true,
            error: None,
        }
    } else {
        match serde_json::from_str::<DaemonRequest>(&request_line)
            .context("invalid daemon request")
            .and_then(|request| crate::handle_daemon_request(backend, request, overlay_session))
        {
            Ok(()) => DaemonResponse {
                ok: true,
                error: None,
            },
            Err(error) => DaemonResponse {
                ok: false,
                error: Some(format!("{error:#}")),
            },
        }
    };

    serde_json::to_writer(&mut stream, &response).context("failed to encode daemon response")?;
    stream.write_all(b"\n").context("failed to send daemon response")?;
    stream.flush().context("failed to flush daemon response")?;
    Ok(())
}
