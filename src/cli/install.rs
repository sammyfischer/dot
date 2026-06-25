use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use anyhow::{Context, Result, ensure};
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
use indicatif::{MultiProgress, ProgressBar, ProgressStyle};

use crate::config::Config;
use crate::style;
use crate::util::{PROGRESS_CHARS, TICK_STRINGS, ensure_dirs};

const LONG_ABOUT: &str = r#"Clones an existing dotfiles repo, checks out all the files (backing up
existing files as necessary), and sets some convenient git config options.

Backed up files can be found inside the repo dir.

You can perform a test installation by specifying a different "--home"."#;

#[derive(Parser)]
#[command(about = "Install a dotfiles repo", long_about = LONG_ABOUT)]
pub struct InstallArgs {
  /// The repo to clone
  pub url: String,
}

impl InstallArgs {
  pub fn run(&self, config: &Config) -> Result<()> {
    let work_dir = config.home_path()?;
    let repo_dir = config.repo_path()?;

    ensure_dirs(&work_dir)?;
    ensure_dirs(&repo_dir)?;

    let multi = MultiProgress::new();

    // main progress bar, shows current phase
    let progress = multi.add(
      ProgressBar::new_spinner().with_style(
        ProgressStyle::with_template("{spinner:.green} {elapsed:.dim} [{pos}/{len}] {msg}")
          .expect("Invalid template for main progress bar")
          .tick_strings(&TICK_STRINGS),
      ),
    );
    progress.set_length(5);

    // phase 1: clone
    progress.set_position(1);
    progress.set_message("Cloning");
    progress.enable_steady_tick(Duration::from_millis(100));

    let repo = self.clone_repo(&multi, &repo_dir)?;
    repo.set_workdir(&work_dir, false)?;

    let head = repo.head()?;

    // phase 2: backup files
    progress.set_position(2);
    progress.set_message("Backing up files");
    let backup_dir = self.backup_files(&multi, &head, &work_dir, &repo_dir)?;

    // phase 3: checkout
    progress.set_position(3);
    progress.set_message("Checking out");
    self.checkout(&multi, &repo, &head)?;

    // phase 4: repo config
    // if these steps fail, they will print notices but the installation process will continue
    let mut notices = Vec::new();

    progress.set_position(4);
    progress.set_message("Configuring");
    let mut config = repo.config()?;

    // showUntrackedFiles doesn't support boolean values, it silently works until you try to commit
    // or add or something
    if let Err(e) = config.set_str("status.showUntrackedFiles", "no") {
      notices.push(format!(
        "{} to set status.showUntrackedFiles to 'no': {}",
        style("Failed").yellow(),
        e
      ));

      notices
        .push("\nRun \"git config status.showUntrackedFiles no\" to set it manually\n".to_string());
    }

    // still phase 4
    if let Err(e) = self.set_upstream(&repo) {
      notices.push(e.to_string());
    };

    // phase 5: post install script
    progress.set_position(5);
    progress.set_message("Running post-install script");
    self
      .post_install(&repo, &work_dir)
      .context("Failed to run post-install script")?;

    progress.finish_with_message("Done");

    println!("{} dotfiles!", style("Installed").green());
    println!(
      "  {}",
      style!("Git dir: {}", repo_dir.to_string_lossy()).dim()
    );

    if let Some(dir) = backup_dir {
      println!("  {}", style!("Backup dir: {}", dir).dim());
    }

    for notice in &notices {
      eprintln!("{}", notice);
    }

    Ok(())
  }

  /// Phase 1: clone repo
  fn clone_repo(&self, multi: &MultiProgress, into: &Path) -> Result<Repository> {
    // configure clone
    let mut cbs = RemoteCallbacks::new();
    cbs.credentials(credentials_cb);

    // insert_from_back(1, ...) will always insert just above the main progress
    // spinner, which is pinned to the bottom
    let progress = multi.insert_from_back(
      1,
      ProgressBar::new(0).with_style(
        ProgressStyle::with_template(
          "{spinner:.green} {elapsed:.dim} [{bar:40.cyan}] Downloading objects: {pos}/{len}",
        )?
        .tick_strings(&TICK_STRINGS)
        .progress_chars(PROGRESS_CHARS),
      ),
    );
    progress.enable_steady_tick(Duration::from_millis(100));

    cbs.transfer_progress(move |transfer| {
      // set max length if not already
      if progress.length().is_none_or(|it| it == 0) {
        progress.set_length(transfer.total_objects() as u64);
      }

      progress.set_position(transfer.received_objects() as u64);

      if transfer.received_objects() == transfer.total_objects() {
        progress.finish();
      }

      true
    });

    let mut fetch_opts = FetchOptions::new();
    fetch_opts.remote_callbacks(cbs);

    let mut builder = RepoBuilder::new();
    builder.fetch_options(fetch_opts);
    builder.bare(true);

    // clone
    let repo = builder.clone(&self.url, into)?;
    Ok(repo)
  }

  /// Phase 2: back up files that would be overwritten by a checkout
  ///
  /// # Returns
  /// The name of the backup dir, if any, and a list of the backed up files.
  fn backup_files(
    &self,
    multi: &MultiProgress,
    head: &Reference,
    work_dir: &Path,
    repo_dir: &Path,
  ) -> Result<Option<String>> {
    let timestamp = Local::now().format("%Y-%m-%d-%H-%M-%S");
    let backup_dir = repo_dir.join(format!("backup-{}", timestamp));
    let tree = head.peel_to_tree()?;

    let mut conflicts: Vec<PathBuf> = Vec::new();
    tree.walk(TreeWalkMode::PreOrder, |dir, entry| {
      // if entry is a file
      if entry.kind().is_some_and(|it| it == ObjectType::Blob) {
        let rel_path =
          PathBuf::from(dir).join(String::from_utf8_lossy(entry.name_bytes()).to_string());
        let abs_path = work_dir.join(&rel_path);

        // if it already exists on the filesystem, it will need to be backed up
        if abs_path.exists() {
          conflicts.push(PathBuf::from(&rel_path));
        }
      }

      TreeWalkResult::Ok
    })?;

    if conflicts.is_empty() {
      return Ok(None);
    }

    let progress = multi.insert_from_back(
      1,
      ProgressBar::new(conflicts.len() as u64).with_style(
        ProgressStyle::with_template(
          "{spinner:.green} {elapsed:.dim} [{bar:40.cyan}] Creating backups: {pos}/{len} {msg:.dim}",
        )?
        .tick_strings(&TICK_STRINGS)
        .progress_chars(PROGRESS_CHARS),
      ),
    );
    progress.enable_steady_tick(Duration::from_millis(100));

    for (i, file) in conflicts.iter().enumerate() {
      progress.set_message(file.to_string_lossy().to_string());
      progress.set_position(i as u64);

      let src = work_dir.join(file);
      let dst = backup_dir.join(file);

      // ensure all necessary parent dirs exist
      if let Some(dir) = dst.parent() {
        fs::create_dir_all(dir)
          .with_context(|| format!("Failed to create backup dir: {}", dir.to_string_lossy()))?;
      }

      // move the file
      fs::rename(&src, &dst)
        .with_context(|| format!("Failed to create backup: {}", file.to_string_lossy()))?;
    }

    progress.finish_with_message("");

    Ok(Some(
      backup_dir
        .file_name()
        .expect("Backup dir should have a base name")
        .to_string_lossy()
        .to_string(),
    ))
  }

  /// Phase 3: checkout
  fn checkout(&self, multi: &MultiProgress, repo: &Repository, head: &Reference) -> Result<()> {
    let progress = multi.insert_from_back(
      1,
      ProgressBar::new(0).with_style(
        ProgressStyle::with_template(
          "{spinner:.green} {elapsed:.dim} [{bar:40.cyan}] Checking out: {pos}/{len}",
        )?
        .tick_strings(&TICK_STRINGS)
        .progress_chars(PROGRESS_CHARS),
      ),
    );

    let mut co_opts = CheckoutBuilder::new();
    co_opts.force(); // force since we backed up the files
    co_opts.use_theirs(true); // theirs = upstream

    co_opts.progress(|_, step, total| {
      if progress.length().is_none_or(|it| it == 0) {
        progress.set_length(total as u64);
      }

      progress.set_position(step as u64);

      if step == total {
        progress.finish();
      }
    });

    repo.checkout_head(Some(&mut co_opts))?;
    repo.set_head(&String::from_utf8_lossy(head.name_bytes()))?;
    Ok(())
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
      .context("No remote names found")?
      .context("Remote name is not valid utf-8")?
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

  /// Phase 5: Runs the post install script (dotrc)
  fn post_install(&self, repo: &Repository, work_dir: &Path) -> Result<()> {
    let script = repo.path().join("dotrc");
    if !script.exists() {
      return Ok(());
    }

    let status = Command::new(script).current_dir(work_dir).status()?;
    ensure!(
      status.success(),
      "Post-install script failed with status: {}",
      status
    );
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
