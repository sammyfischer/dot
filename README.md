# Dot

A simple dotfiles manager

## Features

- install
  - clones and checks out a dotfiles repo
  - automatically backs up conflicting files
  - automatically sets useful git config
  - run a custom post-install script to perform any additional setup
  - uses progress bars to neatly display each step of the installation
- init
  - create a dotfiles repo
- list
  - list all tracked files in the repo line-by-line
  - can be easily piped into fzf
- git
  - run any git command without having to specify `--git-dir` and `--work-tree`
  - commands can be run from any directory
