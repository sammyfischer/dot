set shell := ["bash", "-c"]

# list recipes
[default]
help:
  just --list

# run app
run *args:
  cargo run -- {{args}}

# run tests
test target="":
  #!/usr/bin/env bash
  if [ -n "{{target}}" ]; then
    echo "Testing {{target}}"
    cargo test --test {{target}}
  else
    echo "Testing all"
    cargo test
  fi

# format with dprint
fmt:
  dprint fmt --diff

# lint with clippy
lint:
  cargo clippy

# compliance checks
check:
   just fmt
   just lint
   cargo check
   just test

install:
  cargo install --path .

uninstall:
  cargo uninstall dot

# sets up the project (installs pre-commit hook)
init:
  #!/bin/bash
  cp pre-commit.sh .git/hooks/pre-commit
  chmod 775 .git/hooks/pre-commit
