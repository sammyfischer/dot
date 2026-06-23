use std::path::PathBuf;

use anyhow::Result;
use clap::Parser;

use crate::App;
use crate::cli::git::GitArgs;
use crate::cli::init::InitArgs;
use crate::cli::install::InstallArgs;
use crate::cli::list::ListArgs;
use crate::config::Config;

mod git;
mod init;
mod install;
mod list;

const REPO_PATH_LONG_HELP: &str = r#"Path to the dotfiles repo. Most commands that use this expect it to exist, but
commands that create a repo will create this dir if it doesn't exist already.

Analagous to git's "--git-dir" option.

Defaults to the configured home_path joined with a dir called ".dotfiles"."#;

const HOME_PATH_LONG_HELP: &str = r#"Path to the working directory of the dotfiles repo. Most commands that use
this expect it to exist, except for the install command which will ensure that
this dir is created.

Analagous to git's "--work-tree" option.

Defaults to the current user's home directory."#;

#[derive(Parser)]
pub struct Args {
  /// Path to the config file
  #[arg(short, long)]
  pub config: Option<PathBuf>,

  /// Path to the dotfiles repo
  #[arg(long, visible_alias = "git-dir", long_help = REPO_PATH_LONG_HELP)]
  pub repo: Option<String>,

  /// Path to the dotfiles working directory
  #[arg(long, visible_alias = "work-tree", long_help = HOME_PATH_LONG_HELP)]
  pub home: Option<String>,

  #[command(subcommand)]
  pub command: Command,
}

#[derive(Parser)]
pub enum Command {
  Init(InitArgs),
  Install(InstallArgs),
  List(ListArgs),
  Git(GitArgs),
}

impl Command {
  pub fn run(&self, app: &App) -> Result<()> {
    match &self {
      Command::Init(args) => args.run(app),
      Command::Install(args) => args.run(app),
      Command::List(args) => args.run(app),
      Command::Git(args) => args.run(app),
    }
  }
}

impl From<&Args> for Config {
  fn from(value: &Args) -> Self {
    Self::new(value.home.clone(), value.repo.clone())
  }
}
