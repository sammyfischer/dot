#![feature(exit_status_error)]

use anyhow::{Context, Result};
use clap::Parser;

use crate::cli::git::GitArgs;
use crate::cli::{Args, Command};
use crate::config::load;

mod cli;
mod config;
mod util;

fn main() -> Result<()> {
  let args = Args::parse();

  let config = {
    let config_path = match args.config.as_ref() {
      Some(it) => it.to_owned(),
      None => dirs::config_dir()
        .context("Failed to find config dir")?
        .join("dot/config.toml"),
    };
    load(&config_path, &args)?
  };

  match args.command {
    Some(Command::Init(args)) => args.run(&config),
    Some(Command::Install(args)) => args.run(&config),
    Some(Command::List(args)) => args.run(&config),
    Some(Command::Git(args)) => args.run(&config),

    // if no subcommand is recognized, just forward everything to git
    None => {
      let args = GitArgs {
        args: args.git_args,
      };
      args.run(&config)
    }
  }
}
