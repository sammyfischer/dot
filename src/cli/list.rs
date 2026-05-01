use anyhow::Result;
use clap::Parser;

use crate::App;
use crate::util::open_repo;

const LONG_ABOUT: &str = r#"List files currently tracked by the repo."#;

#[derive(Parser)]
#[command(about = "List tracked dotfiles", long_about = LONG_ABOUT)]
pub struct ListArgs {}

impl ListArgs {
  pub fn run(&self, app: &App) -> Result<()> {
    let repo = open_repo(&app.config.name)?;
    let index = repo.index()?;

    for entry in index.iter() {
      println!("{}", String::from_utf8_lossy(&entry.path));
    }

    Ok(())
  }
}
