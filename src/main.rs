use anyhow::{Context, Result};
use std::path::PathBuf;

use clap::Parser;

use crate::app::App;

pub mod app;
pub mod event;
pub mod logging;
pub mod ui;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long)]
    input: PathBuf,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    let terminal = ratatui::init();
    let result = App::new(args.input)
        .await
        .context("Could not instantiate app")?
        .run(terminal)
        .await;
    ratatui::restore();
    result
}
