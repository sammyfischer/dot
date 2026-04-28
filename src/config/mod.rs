use std::path::Path;

use anyhow::Result;
use figment::Figment;
use figment::providers::{Format, Serialized, Toml};
use serde::{Deserialize, Serialize};

/// The app config
#[derive(Serialize, Deserialize)]
pub struct Config {
  /// The dir name of the dotfiles repo
  pub name: String,
}

impl Default for Config {
  fn default() -> Self {
    Self {
      name: ".dotfiles".into(),
    }
  }
}

/// Loads a config file from the given path. If the path doesn't exist, a default config will be
/// returned.
pub fn load(file: &Path) -> Result<Config> {
  let mut figment = Figment::new().merge(Serialized::defaults(Config::default()));

  if file.exists() {
    figment = figment.merge(Toml::file(file));
  }

  let config: Config = figment.extract()?;
  Ok(config)
}
