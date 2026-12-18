//! REPL command

use clap::Args as ClapArgs;

/// Start an interactive REPL
#[derive(ClapArgs, Debug)]
pub struct Args {
  /// Initial file to load
  #[arg(short, long)]
  pub file: Option<String>,
}

/// Run the REPL command
pub async fn run(_args: Args) -> anyhow::Result<()> {
  anyhow::bail!("the REPL is not implemented yet")
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_repl_args_exist() {
    let _ = Args { file: None };
    let _ = Args {
      file: Some("test.vass".to_string()),
    };
  }

  #[tokio::test]
  async fn test_repl_reports_not_implemented() {
    let error = run(Args { file: None }).await.unwrap_err();
    assert!(error.to_string().contains("not implemented"));
  }
}
