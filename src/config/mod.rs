use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use figment::Figment;
use figment::providers::{Env, Format, Serialized, Toml};
use serde::{Deserialize, Serialize};

use crate::cli::Args;

/// The app config
#[derive(Default, Serialize, Deserialize)]
pub struct Config {
  /// Path to the dotfiles working directory
  home_path: Option<String>,

  /// Path to the dotfiles repo
  repo_path: Option<String>,
}

impl Config {
  pub fn new(home_path: Option<String>, repo_path: Option<String>) -> Self {
    Self {
      home_path,
      repo_path,
    }
  }

  pub fn home_path(&self) -> Result<PathBuf> {
    Ok(
      self
        .home_path
        .as_ref()
        .map(PathBuf::from)
        .unwrap_or(dirs::home_dir().context("Failed to find home dir")?),
    )
  }

  pub fn repo_path(&self) -> Result<PathBuf> {
    Ok(
      self
        .repo_path
        .as_ref()
        .map(PathBuf::from)
        .unwrap_or(self.home_path()?.join(".dotfiles")),
    )
  }
}

/// Loads a config file from the given path. If the path doesn't exist, a default config will be
/// returned.
pub fn load(file: &Path, args: &Args) -> Result<Config> {
  let mut figment = Figment::new().merge(Serialized::defaults(Config::default()));

  if file.exists() {
    figment = figment.merge(Toml::file(file));
  }

  figment = figment.merge(Serialized::defaults(Config::from(args)));
  figment = figment.merge(Env::prefixed("DOT_"));

  let config: Config = figment.extract()?;
  Ok(config)
}
