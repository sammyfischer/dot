use std::fs;

use tempfile::TempDir;

/// Creates a git command. Valid forms are:
///
/// ```
/// git!(args...)
/// git!(working_dir; args...)
/// ```
/// where `args` are comma separated.
#[macro_export]
macro_rules! git {
  ($($arg:expr),* $(,)?) => {
    {
      let mut cmd = assert_cmd::Command::new("git");
      $(
      cmd.arg($arg);
      )*
      cmd
    }
  };

  ($cwd:expr; $($arg:expr),* $(,)?) => {
    {
      let mut cmd = assert_cmd::Command::new("git");
      cmd.current_dir($cwd);
      $(
      cmd.arg($arg);
      )*
      cmd
    }
  }
}

/// Creates a dot command. Valid forms are:
///
/// ```
/// dot!(args...)
/// dot!(working_dir; args...)
/// ```
///
/// where `args` are comma separated.
#[macro_export]
macro_rules! dot {
  ($($arg:expr),* $(,)?) => {
    {
      let mut cmd = assert_cmd::cargo::cargo_bin_cmd!();
      $(
      cmd.arg($arg);
      )*
      cmd
    }
  };

  ($cwd:expr; $($arg:expr),* $(,)?) => {
    {
      let mut cmd = assert_cmd::cargo::cargo_bin_cmd!();
      cmd.current_dir($cwd);
      $(
      cmd.arg($arg);
      )*
      cmd
    }
  }
}

/// Sets up a remote dotfiles repo with the given files.
///
/// # Params
/// - `files` - a slice of tuples. Each tuple contains the file name and file contents.
///
/// # Returns
/// The local and remote repo (in that order). The local isn't needed most of the time but can be
/// used to make later changes (e.g. changing file modes). Changes must be pushed to the remote.
pub fn setup_remote(files: &[(&str, &str)]) -> (TempDir, TempDir) {
  let remote = TempDir::with_prefix("remote-").unwrap();
  let local = TempDir::with_prefix("repo-").unwrap();

  git!(local.path(); "init", "-b", "main").assert().success();

  git!(local.path(); "config", "user.name", "test")
    .assert()
    .success();

  git!(local.path(); "config", "user.email", "test@test.com")
    .assert()
    .success();

  // create and add files
  for (rel_path, contents) in files {
    let abs_path = local.path().join(rel_path);

    if let Some(dir) = abs_path.parent() {
      fs::create_dir_all(dir).unwrap();
    }

    fs::write(&abs_path, contents).unwrap();
    git!(local.path(); "add", rel_path).assert().success();
  }

  git!(local.path(); "commit", "-m", "initial commit")
    .assert()
    .success();

  git!(remote.path(); "init", "--bare", remote.path())
    .assert()
    .success();

  git!(local.path(); "remote", "add", "origin", remote.path())
    .assert()
    .success();

  git!(local.path(); "push", "-u", "origin", "main")
    .assert()
    .success();

  // make sure remote's head points to main. this isn't done automatically since it's a bare repo
  git!(remote.path(); "symbolic-ref", "HEAD", "refs/heads/main")
    .assert()
    .success();

  (local, remote)
}
