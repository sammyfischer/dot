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
