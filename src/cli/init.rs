use anyhow::Result;
use clap::Parser;
use console::style;
use git2::Repository;

use crate::config::Config;
use crate::util::ensure_dirs;

const LONG_ABOUT: &str = r#"Initialize an empty dotfiles repo in the home dir.

A dotfiles repo is a bare git repo with a default name of ".dotfiles". A custom
path can be set with the global "--repo" flag or with the "repo_path" config
file option. This directory doesn't need to be in the home dir.

For convenience, this also sets the git "status.showUntrackedFiles" option to
false in the repo's config."#;

#[derive(Parser)]
#[command(about = "Initialize a new dotfiles repository", long_about = LONG_ABOUT)]
pub struct InitArgs {}

impl InitArgs {
  pub fn run(&self, config: &Config) -> Result<()> {
    let repo_dir = config.repo_path()?;
    ensure_dirs(&repo_dir)?;

    let repo = Repository::init_bare(&repo_dir)?;
    let mut config = repo.config()?;
    config.set_bool("status.showUntrackedFiles", false)?;

    println!(
      "{} dotfiles repo at {}",
      style("Created").green(),
      style(repo_dir.to_string_lossy()).cyan()
    );

    Ok(())
  }
}
