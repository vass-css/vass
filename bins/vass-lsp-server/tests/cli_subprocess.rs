//! Subprocess tests for the standalone language-server CLI paths.

use std::process::Command;

fn lsp_server() -> Command {
  Command::new(env!("CARGO_BIN_EXE_vass-lsp-server"))
}

#[test]
fn version_flag_prints_the_server_version_and_exits_successfully() {
  let output = lsp_server().arg("--version").output().unwrap();
  assert!(output.status.success());
  let stdout = String::from_utf8_lossy(&output.stdout);
  assert!(stdout.starts_with("vass-lsp-server "));
  assert!(stdout.contains(env!("CARGO_PKG_VERSION")));
  assert!(output.stderr.is_empty());
}

#[test]
fn unknown_flag_prints_usage_and_returns_exit_code_two() {
  let output = lsp_server().arg("--not-a-real-option").output().unwrap();
  assert_eq!(output.status.code(), Some(2));
  let stderr = String::from_utf8_lossy(&output.stderr);
  assert!(stderr.contains("unknown argument: --not-a-real-option"));
  assert!(stderr.contains("usage: vass-lsp-server [--version]"));
  assert!(stderr.contains("communicates over stdio"));
}
