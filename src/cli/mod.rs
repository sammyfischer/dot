use std::path::PathBuf;

use clap::Parser;

use crate::cli::git::GitArgs;
use crate::cli::init::InitArgs;
use crate::cli::install::InstallArgs;
use crate::cli::list::ListArgs;
use crate::config::Config;

pub mod git;
pub mod init;
pub mod install;
pub mod list;

const LONG_ABOUT: &str = r#"Manages dotfiles. If none of the commands below are specified, remaining args
will be forwarded to git. To execute git commands explicitly, use the git
subcommand."#;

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
#[command(about = "Manages dotfiles", long_about = LONG_ABOUT)]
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
  pub command: Option<Command>,

  /// If no command is specified, these will be the remaining args that get
  /// forwarded to git
  #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
  pub git_args: Vec<String>,
}

#[derive(Parser)]
pub enum Command {
  Init(InitArgs),
  Install(InstallArgs),
  List(ListArgs),
  Git(GitArgs),
}

impl From<&Args> for Config {
  fn from(value: &Args) -> Self {
    Self::new(value.home.clone(), value.repo.clone())
  }
}
