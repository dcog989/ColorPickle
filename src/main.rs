mod capture;
mod cli;
mod clipboard;
mod color;
mod config;
mod desktop_integration;
mod logging;
mod persistence;
mod state;
mod ui;

use anyhow::Result;
use clap::Parser;

use crate::cli::Cli;
use crate::config::LaunchMode;

fn main() -> Result<()> {
    if clipboard::is_server() {
        return clipboard::serve();
    }
    let cli = Cli::parse();
    // Kept for the whole run: dropping the guard discards lines still queued for the log file.
    let (logging, _log_guard) = logging::init();
    // Apply the command-line level before the startup work so it filters that
    // work too; the config level is applied below once the file is read.
    if let Some(level) = cli.log_level {
        logging.set_level(level);
    }
    desktop_integration::install();
    let config = config::Config::load();
    if cli.log_level.is_none() {
        logging.set_level(config.log_level);
    }

    let launch_mode = cli.launch_mode.unwrap_or(config.launch_mode);

    tracing::info!(?launch_mode, "starting ColorPickle");

    match launch_mode {
        LaunchMode::UiFirst => ui::run_ui(config, state::State::load(), logging),
        LaunchMode::PickerFirst => ui::run_picker(config),
    }
}
