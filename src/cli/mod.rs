use std::path::PathBuf;

use anyhow::Result;
use clap::Parser;

use crate::App;
use crate::cli::init::InitArgs;
use crate::cli::list::ListArgs;

mod init;
mod list;

#[derive(Parser)]
pub struct Args {
  /// Path to the config file
  #[arg(short, long)]
  pub config: Option<PathBuf>,

  #[command(subcommand)]
  pub command: Command,
}

#[derive(Parser)]
pub enum Command {
  Init(InitArgs),
  List(ListArgs),
}

impl Args {
  pub fn run(&self, app: &App) -> Result<()> {
    match &self.command {
      Command::Init(args) => args.run(app),
      Command::List(args) => args.run(app),
    }
  }
}
