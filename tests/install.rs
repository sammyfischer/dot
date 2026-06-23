#![feature(trim_prefix_suffix)]

use std::fs::{self, Permissions};
use std::os::unix::fs::PermissionsExt;

use tempfile::TempDir;

use crate::common::setup_remote;

mod common;

/// Install should succeed when there are no conflicting files
#[test]
fn installs_without_conflicts() {
  let files = [
    (".bashrc", "alias ls='ls --color=auto'\n"),
    (".config/nvim/init.lua", "vim.cmd('source ~/.vimrc')\n"),
  ];

  let (_, remote) = setup_remote(&files);
  let home = TempDir::with_prefix("home-").unwrap();

  dot!(home.path(); "install", remote.path().to_str().unwrap())
    .env("HOME", home.path().to_str().unwrap())
    .assert()
    .success();

  // check that each file is now in the home dir with matching contents
  for (rel_path, contents) in files {
    let abs_path = home.path().join(rel_path);
    assert_eq!(contents, fs::read_to_string(abs_path).unwrap());
  }

  let git_args = [
    "--git-dir".into(),
    home.path().join(".dotfiles").to_string_lossy().to_string(),
    "--work-tree".into(),
    home.path().to_string_lossy().to_string(),
  ];

  // check that we've checked out to the right branch
  let head = home.path().join(".dotfiles/HEAD");
  let branch = fs::read_to_string(head).unwrap();
  let branch = branch.trim_prefix("ref: ").trim();

  // HEAD points to the correct branch
  assert_eq!("refs/heads/main", branch);

  // ref to the branch exists
  assert!(home.path().join(".dotfiles").join(branch).exists());

  // check branch's remote config
  let cmd = git!()
    .args(&git_args)
    .args(["config", "branch.main.remote"])
    .assert()
    .success();
  assert_eq!(
    "origin",
    String::from_utf8_lossy(&cmd.get_output().stdout).trim(),
    "branch.main.remote should be set to 'origin'"
  );

  // check branch's merge config
  let cmd = git!()
    .args(&git_args)
    .args(["config", "branch.main.merge"])
    .assert()
    .success();
  assert_eq!(
    "refs/heads/main",
    String::from_utf8_lossy(&cmd.get_output().stdout).trim(),
    "branch.main.merge should be set to 'refs/heads/main'"
  );

  // check status.showUntrackedFiles
  let cmd = git!()
    .args(&git_args)
    .args(["config", "status.showUntrackedFiles"])
    .assert()
    .success();
  assert_eq!(
    "false",
    String::from_utf8_lossy(&cmd.get_output().stdout).trim(),
    "status.showUntrackedFiles should be false"
  );
}

/// Install should succeed when there are conflicted files, and should back them up
#[test]
fn installs_with_conflicts() {
  let remote_files = [
    (".bashrc", "# bashrc from remote\n"),
    (".config/nvim/init.lua", "-- init.lua from remote\n"),
  ];
  let local_files = [
    (".bashrc", "# bashrc from local\n"),
    (".config/nvim/init.lua", "-- init.lua from local\n"),
  ];

  let (_, remote) = setup_remote(&remote_files);
  let home = TempDir::with_prefix("home-").unwrap();

  // make the same files
  for (rel_path, contents) in local_files {
    let abs_path = home.path().join(rel_path);

    if let Some(dir) = abs_path.parent() {
      fs::create_dir_all(dir).unwrap();
    }

    fs::write(&abs_path, contents).unwrap();
  }

  // install should still succeed
  dot!(home.path(); "install", remote.path().to_str().unwrap())
    .env("HOME", home.path().to_str().unwrap())
    .assert()
    .success();

  // each file in home dir should have remote contents
  for (rel_path, contents) in remote_files {
    let abs_path = home.path().join(rel_path);
    assert_eq!(contents, fs::read_to_string(abs_path).unwrap());
  }

  let git_dir = fs::read_dir(home.path().join(".dotfiles")).unwrap();

  let mut backup_dir = None;
  for entry in git_dir.flatten() {
    let path = entry.path();
    let last_part = path.file_name().unwrap().to_str().unwrap(); // unintuitively, this can be a dir name

    if last_part.starts_with("backup-") {
      backup_dir = Some(path);
    }
  }

  let backup_dir = backup_dir.expect("Backup dir should exist");

  // each file in backup dir should have original local contents
  for (rel_path, contents) in local_files {
    let abs_path = backup_dir.join(rel_path);
    assert_eq!(contents, fs::read_to_string(abs_path).unwrap());
  }
}

/// Should use the directories specified by the cli options
#[test]
fn uses_cli_opts() {
  let files = [
    (".bashrc", "alias ls='ls --color=auto'\n"),
    (".config/nvim/init.lua", "vim.cmd('source ~/.vimrc')\n"),
  ];

  let (_, remote) = setup_remote(&files);

  let home = TempDir::with_prefix("home-").unwrap();
  let work_dir = TempDir::with_prefix("workdir-").unwrap();
  let repo_dir = TempDir::with_prefix(".dot-").unwrap();

  dot!(
    "--home",
    work_dir.path().to_str().unwrap(),
    "--repo",
    repo_dir.path().to_str().unwrap(),
    "install",
    remote.path().to_str().unwrap()
  )
  .env("HOME", home.path().to_str().unwrap())
  .assert()
  .success();

  // each file in work dir should have remote contents
  for (rel_path, contents) in files {
    let abs_path = work_dir.path().join(rel_path);
    assert_eq!(contents, fs::read_to_string(abs_path).unwrap());
  }

  // bare repo should exist
  assert!(
    repo_dir.path().join("HEAD").exists(),
    "Bare repo should've been cloned into repo dir"
  );
}

/// Should use the directories specified by environment variables
#[test]
fn uses_env_vars() {
  let files = [
    (".bashrc", "alias ls='ls --color=auto'\n"),
    (".config/nvim/init.lua", "vim.cmd('source ~/.vimrc')\n"),
  ];

  let (_, remote) = setup_remote(&files);

  let home = TempDir::with_prefix("home-").unwrap();
  let work_dir = TempDir::with_prefix("workdir-").unwrap();
  let repo_dir = TempDir::with_prefix(".dot-").unwrap();

  dot!("install", remote.path().to_str().unwrap())
    .env("HOME", home.path().to_str().unwrap())
    .env("DOT_HOME_PATH", work_dir.path().to_str().unwrap())
    .env("DOT_REPO_PATH", repo_dir.path().to_str().unwrap())
    .assert()
    .success();

  // each file in work dir should have remote contents
  for (rel_path, contents) in files {
    let abs_path = work_dir.path().join(rel_path);
    assert_eq!(contents, fs::read_to_string(abs_path).unwrap());
  }

  // bare repo should exist
  assert!(
    repo_dir.path().join("HEAD").exists(),
    "Bare repo should've been cloned into repo dir"
  );
}

/// Runs the post install script found in the repo
#[test]
fn post_install() {
  let files = [(".dotfiles/dotrc", "#!/bin/bash\ntouch hello.txt")];

  let (local, remote) = setup_remote(&files);

  // setup remote doesn't create the file with executable permissions, we need to change and commit
  // that
  fs::set_permissions(
    local.path().join(".dotfiles/dotrc"),
    Permissions::from_mode(0o755),
  )
  .unwrap();

  git!(local.path(); "add", ".").assert().success();

  git!(local.path(); "commit", "-m", "set dotrc permissions")
    .assert()
    .success();

  git!(local.path(); "push").assert().success();

  let home = TempDir::with_prefix("home-").unwrap();
  dot!(home.path(); "install", remote.path().to_str().unwrap())
    .env("HOME", home.path().to_str().unwrap())
    .assert()
    .success();

  assert!(home.path().join("hello.txt").exists());
}
