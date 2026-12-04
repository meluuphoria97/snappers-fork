use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};
use serde::{Deserialize, Serialize};

#[derive(Debug, Parser)]
#[command(
    name = "snappers",
    version,
    about = "Standalone niri-style screenshot tool for wlroots compositors"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Open the interactive region selection UI.
    Area(CaptureOptions),
    /// Capture a whole output directly.
    Screen(ScreenOptions),
    /// Run the persistent screenshot daemon in the foreground.
    Daemon,
    /// Print the resolved config path.
    ConfigPath,
    #[command(hide = true)]
    ClipboardServe,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hidden_clipboard_subcommand() {
        let cli = Cli::parse_from(["snappers", "clipboard-serve"]);
        assert!(matches!(cli.command, Command::ClipboardServe));
    }

    #[test]
    fn parses_daemon_subcommand() {
        let cli = Cli::parse_from(["snappers", "daemon"]);
        assert!(matches!(cli.command, Command::Daemon));
    }
}

#[derive(Debug, Clone, Args, Serialize, Deserialize)]
pub struct CaptureOptions {
    /// Save to the configured screenshot path after copying to the clipboard.
    #[arg(long, default_value_t = true, action = clap::ArgAction::Set)]
    pub write_to_disk: bool,
    /// Include the pointer in the initial screenshot.
    #[arg(long, default_value_t = true, action = clap::ArgAction::Set)]
    pub show_pointer: bool,
    /// Override the output path for this capture.
    #[arg(long)]
    pub path: Option<PathBuf>,
}

#[derive(Debug, Clone, Args, Serialize, Deserialize)]
pub struct ScreenOptions {
    #[command(flatten)]
    pub capture: CaptureOptions,
    /// Capture a specific output by name.
    #[arg(long)]
    pub output: Option<String>,
}
