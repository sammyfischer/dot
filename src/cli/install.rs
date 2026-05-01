use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use chrono::Local;
use clap::Parser;
use console::style;
use git2::build::{CheckoutBuilder, RepoBuilder};
use git2::{
  Branch,
  Cred,
  CredentialType,
  ErrorClass,
  ErrorCode,
  FetchOptions,
  ObjectType,
  Reference,
  RemoteCallbacks,
  Repository,
  TreeWalkMode,
  TreeWalkResult,
};

use crate::{App, style};

const LONG_ABOUT: &str = r#"Clones an existing dotfiles repo, checks out all the files (backing up
existing files as necessary), and sets some convenient git config options.

Backed up files can be found inside the git dir."#;

#[derive(Parser)]
#[command(about = "Install a dotfiles repo", long_about = LONG_ABOUT)]
pub struct InstallArgs {
  /// The name of the directory to create
  #[arg(short, long)]
  pub name: Option<String>,

  /// The repo to clone
  pub url: String,
}

impl InstallArgs {
  pub fn run(&self, app: &App) -> Result<()> {
    let repo_name = self.name.as_ref().unwrap_or(&app.config.name);
    let wt_dir = dirs::home_dir().context("Failed to find HOME dir")?;
    let git_dir = wt_dir.join(repo_name);

    // configure clone
    let mut cbs = RemoteCallbacks::new();
    cbs.credentials(credentials_cb);

    let mut fetch_opts = FetchOptions::new();
    fetch_opts.remote_callbacks(cbs);

    let mut builder = RepoBuilder::new();
    builder.fetch_options(fetch_opts);
    builder.bare(true);

    // clone
    let repo = builder.clone(&self.url, &git_dir)?;
    repo.set_workdir(&wt_dir, false)?;

    let head = repo.head()?;

    let backup_dir = self.backup_files(&head, &wt_dir, &git_dir)?;
    if backup_dir.is_some() {
      // space out the backup output with any subsequent output
      println!();
    }

    // configure checkout
    let mut co_opts = CheckoutBuilder::new();
    co_opts.force(); // force since we backed up the files
    co_opts.use_theirs(true); // theirs = upstream

    // checkout
    repo.checkout_head(Some(&mut co_opts))?;
    repo.set_head(&String::from_utf8_lossy(head.name_bytes()))?;

    // configure repo
    let mut config = repo.config()?;
    if let Err(e) = config.set_bool("status.showUntrackedFiles", false) {
      println!(
        "{} to set status.showUntrackedFiles to false: {}",
        style("Failed").yellow(),
        e
      );
      println!("\nRun \"dot git config status.showUntrackedFiles no\" to set it manually\n");
    }

    self.set_upstream(&repo)?;

    println!("{} dotfiles!", style("Installed").green());
    println!(
      "  {}",
      style!("Git dir: {}", git_dir.to_string_lossy()).dim()
    );

    if let Some(dir) = backup_dir {
      println!("  {}", style!("Backup dir: {}", dir.to_string_lossy()));
    }

    Ok(())
  }

  /// Backs up files that would be overwritten by a checkout
  ///
  /// # Returns
  ///
  /// The path of the backup dir, if one was created.
  fn backup_files(
    &self,
    head: &Reference,
    wt_dir: &Path,
    git_dir: &Path,
  ) -> Result<Option<PathBuf>> {
    let timestamp = Local::now().format("%Y-%m-%d-%H-%M-%S");
    let backup_dir = git_dir.join(format!("backup-{}", timestamp));
    let tree = head.peel_to_tree()?;

    let mut conflicts: Vec<PathBuf> = Vec::new();
    tree.walk(TreeWalkMode::PreOrder, |dir, entry| {
      // if entry is a file
      if entry.kind().is_some_and(|it| it == ObjectType::Blob) {
        let rel_path =
          PathBuf::from(dir).join(String::from_utf8_lossy(entry.name_bytes()).to_string());
        let abs_path = wt_dir.join(&rel_path);

        // if it already exists on the filesystem, it will need to be backed up
        if abs_path.exists() {
          conflicts.push(PathBuf::from(&rel_path));
        }
      }

      TreeWalkResult::Ok
    })?;

    let mut backup_occured = false;
    for file in &conflicts {
      let src = wt_dir.join(file);
      let dst = backup_dir.join(file);

      // ensure all necessary parent dirs exist
      if let Some(dir) = dst.parent() {
        fs::create_dir_all(dir)
          .with_context(|| format!("Failed to create backup dir: {}", dir.to_string_lossy()))?;
      }

      // move the file
      fs::rename(&src, &dst)
        .with_context(|| format!("Failed to create backup: {}", file.to_string_lossy()))?;

      backup_occured = true;

      println!(
        "{} {} {}",
        style("Backed up").green(),
        style(file.to_string_lossy()).cyan(),
        style!("(at {})", dst.to_string_lossy()).dim()
      );
    }

    Ok(if backup_occured {
      Some(backup_dir)
    } else {
      None
    })
  }

  fn set_upstream(&self, repo: &Repository) -> Result<()> {
    let head = repo.head()?;
    let mut branch = Branch::wrap(head);
    let branch_name = String::from_utf8_lossy(branch.name_bytes()?).to_string();

    let remote_name = repo
      .remotes()?
      .iter()
      .flatten()
      .nth(0)
      .context("Failed to find a default remote name")?
      .to_string();

    match branch.set_upstream(Some(&format!("{}/{}", remote_name, branch_name))) {
      Ok(_) => {}
      // this error always occurs in a bare repo, but the branch's upstream config is still set
      // correctly
      Err(e) if e.class() == ErrorClass::Reference && e.code() == ErrorCode::NotFound => {}
      Err(e) => {
        println!("{} to set upstream: {}", style("Failed").yellow(), e);
        println!(
          "\nRun \"dot git branch -u {0}/{1} {1}\" to set it manually\n",
          remote_name, branch_name
        );
      }
    };

    Ok(())
  }
}

pub fn credentials_cb(
  url: &str,
  username_from_url: Option<&str>,
  allowed_types: CredentialType,
) -> Result<Cred, git2::Error> {
  if allowed_types.contains(CredentialType::SSH_KEY) {
    return Cred::ssh_key_from_agent(username_from_url.unwrap_or("git"));
  }

  if allowed_types.contains(CredentialType::USER_PASS_PLAINTEXT) {
    if let Ok(cred) =
      Cred::credential_helper(&git2::Config::open_default()?, url, username_from_url)
    {
      return Ok(cred);
    }

    // fallback to git token env var
    let token = std::env::var("GIT_TOKEN").map_err(|_| {
      git2::Error::from_str(
        "Failed to find credentials. Try setting the GIT_TOKEN environment variable",
      )
    })?;

    return Cred::userpass_plaintext(username_from_url.unwrap_or("git"), &token);
  }

  if allowed_types.contains(CredentialType::DEFAULT) {
    return Cred::default();
  }

  Err(git2::Error::from_str(&format!(
    "No supported credential type for {}",
    url
  )))
}
