use std::fs;

use tempfile::TempDir;

use crate::common::setup_remote;

mod common;

/// Should run a git command and automatically specify the right directory
#[test]
fn runs_git_commands() {
  let files = [
    (".bashrc", "alias ls='ls --color=auto'\n"),
    (".config/nvim/init.lua", "vim.cmd('source ~/.vimrc')\n"),
  ];

  let (local, remote) = setup_remote(&files);
  fs::write(local.path().join(".vimrc"), "let mapleader = \" \"").unwrap();
  git!(local.path(); "add", ".").assert().success();
  git!(local.path(); "commit", "-m", "new dotfiles commit")
    .assert()
    .success();
  git!(local.path(); "push").assert().success();

  let home = TempDir::with_prefix("home-").unwrap();
  dot!(home.path(); "install", remote.path().to_str().unwrap())
    .env("HOME", home.path().to_str().unwrap())
    .assert()
    .success();

  dot!("git", "log", "--format=%s")
    .env("HOME", home.path().to_str().unwrap())
    .assert()
    .success()
    .stdout("new dotfiles commit\ninitial commit\n");
}

/// When no subcommand is recognized, args should be forwarded to git
#[test]
fn implicitly_forwards_to_git() {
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

  dot!("git", "config", "user.name", "Test")
    .env("HOME", home.path())
    .assert()
    .success();
  dot!("git", "config", "user.email", "test@test.com")
    .env("HOME", home.path())
    .assert()
    .success();

  fs::write(home.path().join(".vimrc"), "let mapleader = \" \"").unwrap();

  // "add" is not a dot subcommand, should forward to git
  dot!("add", ".").env("HOME", home.path()).assert().success();

  dot!("commit", "-m", "new dotfiles commit")
    .env("HOME", home.path())
    .assert()
    .success();

  dot!("log", "--format=%s")
    .env("HOME", home.path())
    .assert()
    .success()
    .stdout("new dotfiles commit\ninitial commit\n");
}
