use std::fs;
use std::io::ErrorKind;

use anyhow::{Context, Result};
use clap::Parser;
use console::style;
use git2::Repository;

use crate::App;

const LONG_ABOUT: &str = r#"Initialize an empty dotfiles repo in the current HOME directory.

A dotfiles repo is a bare git repo with a default name of ".dotfiles". A custom
name can be set in the config file or with the "--name" option."#;

#[derive(Parser)]
#[command(about = "Initialize a new dotfiles repository", long_about = LONG_ABOUT)]
pub struct InitArgs {
  /// The name of the directory to create
  pub name: Option<String>,
}

impl InitArgs {
  pub fn run(&self, app: &App) -> Result<()> {
    let name = self.name.as_ref().unwrap_or(&app.config.name);
    let path = dirs::home_dir()
      .context("Failed to find HOME dir")?
      .join(name);

    match fs::create_dir(&path) {
      Ok(_) => {}
      Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
      Err(e) => return Err(e.into()),
    }

    Repository::init_bare(&path)?;
    println!(
      "{} dotfiles repo at {}",
      style("Created").green(),
      style(path.to_string_lossy()).cyan()
    );

    Ok(())
  }
}
