use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use anyhow::Result;

/// Creates a [StyledObject] with format args
#[macro_export]
macro_rules! style {
  ($($arg:tt)*) => {
    console::style(&format!($($arg)*))
  };
}

/// Ensure `dir` and all its parents exist
pub fn ensure_dirs(dir: &Path) -> Result<()> {
  match fs::create_dir_all(dir) {
    Ok(_) => Ok(()),
    Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(()),
    Err(e) => Err(e.into()),
  }
}
