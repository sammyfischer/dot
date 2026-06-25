use std::process::Command;

use anyhow::{Result, ensure};
use clap::Parser;

use crate::config::Config;

const LONG_ABOUT: &str = r#"Runs a git command. All subsequent args are forwareded to git, and "--work-tree"
and "--git-dir" are set automatically."#;

#[derive(Parser)]
#[command(about = "Run a git command", long_about = LONG_ABOUT)]
pub struct GitArgs {
  #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
  pub args: Vec<String>,
}

impl GitArgs {
  pub fn run(&self, config: &Config) -> Result<()> {
    let work_dir = config.home_path()?;
    let repo_dir = config.repo_path()?;

    let status = Command::new("git")
      .args([
        "--git-dir",
        repo_dir
          .to_str()
          .expect("Configured git dir is not valid utf-8"),
        "--work-tree",
        work_dir
          .to_str()
          .expect("Configured home dir is not valid utf-8"),
      ])
      .args(&self.args)
      .status()?;

    ensure!(status.success(), "Git failed with status: {}", status);
    Ok(())
  }
}
