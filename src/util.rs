use anyhow::{Context, Result};
use git2::Repository;

/// Creates a [StyledObject] with format args
#[macro_export]
macro_rules! style {
  ($($arg:tt)*) => {
    console::style(&format!($($arg)*))
  };
}

/// Opens the dotfiles repo with the dir name
pub fn open_repo(name: &str) -> Result<Repository> {
  let path = dirs::home_dir()
    .context("Failed to find HOME dir")?
    .join(name);

  Ok(Repository::open_bare(path)?)
}
