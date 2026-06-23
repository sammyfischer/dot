#![feature(exit_status_error)]

use anyhow::{Context, Result};
use clap::Parser;

use crate::cli::{Args, Command};
use crate::config::{Config, load};

mod cli;
mod config;
mod util;

/// Global state of the app
pub struct App {
  pub config: Config,
  pub command: Command,
}

impl App {
  pub fn new() -> Result<Self> {
    let args = Args::parse();

    let config_path = match args.config.as_ref() {
      Some(it) => it.to_owned(),
      None => dirs::config_dir()
        .context("Failed to find config dir")?
        .join("dot/config.toml"),
    };

    let config = load(&config_path, &args)?;

    Ok(App {
      config,
      command: args.command,
    })
  }
}

fn main() -> Result<()> {
  let app = App::new()?;
  app.command.run(&app)
}
