use anyhow::Result;
use clap::Parser;
use git2::Repository;

use crate::App;

const LONG_ABOUT: &str = r#"List files currently tracked by the repo."#;

#[derive(Parser)]
#[command(visible_alias = "ls", about = "List tracked dotfiles", long_about = LONG_ABOUT)]
pub struct ListArgs {}

impl ListArgs {
  pub fn run(&self, app: &App) -> Result<()> {
    let repo = Repository::open_bare(app.config.repo_path()?)?;
    let index = repo.index()?;

    for entry in index.iter() {
      println!("{}", String::from_utf8_lossy(&entry.path));
    }

    Ok(())
  }
}
