//! `vass lint` is an alias for the existing file checker.

pub use super::check::Args;

/// Run the lint command.
pub async fn run(args: Args) -> anyhow::Result<()> {
  super::check::run(args).await
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_lint_args_exist() {
    let _ = Args {
      files: vec!["test.vass".to_string()],
      format: super::super::check::Format::Crisp,
      parse_only: false,
    };
  }
  #[tokio::test]
  async fn lint_command_delegates_valid_files_to_check() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("valid.vass");
    std::fs::write(&file, ".card\n  color: red\n").unwrap();

    run(Args {
      files: vec![file.to_string_lossy().into_owned()],
      format: super::super::check::Format::Simple,
      parse_only: false,
    })
    .await
    .unwrap();
  }
}
