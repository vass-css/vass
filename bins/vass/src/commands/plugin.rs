//! Plugin command

use clap::{Args as ClapArgs, Subcommand};

/// Manage plugins (not yet implemented)
#[derive(ClapArgs, Debug)]
pub struct Args {
  #[command(subcommand)]
  command: PluginCommands,
}

#[derive(Subcommand, Debug)]
enum PluginCommands {
  /// List installed plugins (not yet implemented)
  List,
  /// Install a plugin (not yet implemented)
  Install { name: String },
  /// Remove a plugin (not yet implemented)
  Remove { name: String },
  /// Update plugins (not yet implemented)
  Update,
}

/// Run the plugin command
pub async fn run(_args: Args) -> anyhow::Result<()> {
  anyhow::bail!("plugin management is not implemented yet")
}

#[cfg(test)]
mod tests {
  use super::*;

  fn assert_not_implemented(result: anyhow::Result<()>) {
    assert_eq!(
      result.unwrap_err().to_string(),
      "plugin management is not implemented yet"
    );
  }

  #[tokio::test]
  async fn test_plugin_run_list() {
    assert_not_implemented(
      run(Args {
        command: PluginCommands::List,
      })
      .await,
    );
  }

  #[tokio::test]
  async fn test_plugin_run_install() {
    assert_not_implemented(
      run(Args {
        command: PluginCommands::Install {
          name: "test-plugin".to_string(),
        },
      })
      .await,
    );
  }

  #[tokio::test]
  async fn test_plugin_run_remove() {
    assert_not_implemented(
      run(Args {
        command: PluginCommands::Remove {
          name: "test-plugin".to_string(),
        },
      })
      .await,
    );
  }

  #[tokio::test]
  async fn test_plugin_run_update() {
    assert_not_implemented(
      run(Args {
        command: PluginCommands::Update,
      })
      .await,
    );
  }
}
