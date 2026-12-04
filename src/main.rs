mod capture;
mod cli;
mod clipboard;
mod config;
mod daemon;
mod geometry;
mod overlay;
mod overlay_renderer;
mod render;
mod save;
mod state;
mod theme;

use anyhow::{Context, Result};
use clap::Parser;
use tracing_subscriber::EnvFilter;

use crate::{
    capture::CaptureBackend,
    cli::{Cli, Command, ScreenOptions, CaptureOptions},
    clipboard::serve_png_clipboard,
    config::AppConfig,
    daemon::{DaemonRequest, try_send},
    overlay::{OverlaySession, select_region},
    save::persist_capture,
};

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .without_time()
        .init();

    match Cli::parse().command {
        Command::ClipboardServe => serve_png_clipboard(),
        Command::ConfigPath => {
            println!("{}", crate::config::config_path()?.display());
            Ok(())
        }
        Command::Daemon => daemon::serve(),
        Command::Screen(options) => {
            if try_send(DaemonRequest::Screen(options.clone()))? {
                return Ok(());
            }
            let config = AppConfig::load()?;
            let backend = CaptureBackend::new()?;
            capture_screen(&backend, options, &config)
        }
        Command::Area(options) => {
            if try_send(DaemonRequest::Area(options.clone()))? {
                return Ok(());
            }
            let config = AppConfig::load()?;
            let backend = CaptureBackend::new()?;
            capture_area(&backend, options, &config)
        }
    }
}

pub(crate) fn handle_daemon_request(
    backend: &CaptureBackend,
    request: DaemonRequest,
    overlay_session: &mut Option<OverlaySession>,
) -> Result<()> {
    let config = AppConfig::load()?;
    match request {
        DaemonRequest::Screen(options) => capture_screen(backend, options, &config),
        DaemonRequest::Area(options) => {
            let snapshot = backend.snapshot()?;
            if overlay_session.is_none() {
                *overlay_session = Some(OverlaySession::new(snapshot.clone(), config.clone())?);
            }
            let result = capture_area_with_snapshot(
                backend,
                options,
                &config,
                snapshot,
                overlay_session.as_mut(),
            );
            if result.is_err() {
                *overlay_session = None;
            }
            result
        }
    }
}

fn capture_screen(
    backend: &CaptureBackend,
    options: ScreenOptions,
    config: &AppConfig,
) -> Result<()> {
    let image = backend.screenshot_output(
        options.output.as_deref(),
        options.capture.show_pointer,
    )?;
    let path = if options.capture.write_to_disk {
        config.resolve_output_path(options.capture.path.as_deref())?
    } else {
        None
    };
    persist_capture(&image, path, options.capture.write_to_disk)?;
    Ok(())
}

fn capture_area(
    backend: &CaptureBackend,
    options: CaptureOptions,
    config: &AppConfig,
) -> Result<()> {
    let snapshot = backend.snapshot()?;
    capture_area_with_snapshot(backend, options, config, snapshot, None)
}

fn capture_area_with_snapshot(
    backend: &CaptureBackend,
    options: CaptureOptions,
    config: &AppConfig,
    snapshot: crate::capture::CaptureSnapshot,
    overlay_session: Option<&mut OverlaySession>,
) -> Result<()> {
    let selection = match overlay_session {
        Some(session) => session.select_region(snapshot, options.show_pointer)?,
        None => select_region(snapshot, config.clone(), options.show_pointer)?,
    };

    let Some(selection) = selection else {
        return Ok(());
    };

    let image = backend
        .screenshot_region(selection.region, selection.show_pointer)
        .with_context(|| {
            let outputs = backend.describe_outputs();
            if outputs.is_empty() {
                format!(
                    "failed to capture the selected region {} and no outputs are currently available",
                    selection.region
                )
            } else {
                format!(
                    "failed to capture the selected region {} across outputs: {}",
                    selection.region, outputs
                )
            }
        })?;
    let write_to_disk = options.write_to_disk && selection.write_to_disk;
    let path = if write_to_disk {
        config.resolve_output_path(options.path.as_deref())?
    } else {
        None
    };
    persist_capture(&image, path, write_to_disk)?;
    Ok(())
}
