use anyhow::{Context, Result};
use clap::Parser;

use crate::cli::Args;
use crate::config::{Config, load};

mod cli;
mod config;
mod util;

/// Global state of the app
pub struct App {
  pub args: Args,
  pub config: Config,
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

    let config = load(&config_path)?;

    Ok(App { args, config })
  }
}

fn main() -> Result<()> {
  let app = App::new()?;
  app.args.run(&app)
}
