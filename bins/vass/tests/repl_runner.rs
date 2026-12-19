use std::io::Write;
use std::process::{Command, Stdio};

fn run_repl(args: &[&str], input: &str) -> std::process::Output {
  let mut child = Command::new(env!("CARGO_BIN_EXE_vass"))
    .args(["repl"])
    .args(args)
    .stdin(Stdio::piped())
    .stdout(Stdio::piped())
    .stderr(Stdio::piped())
    .spawn()
    .expect("VASS REPL should start");

  child
    .stdin
    .take()
    .expect("stdin should be piped")
    .write_all(input.as_bytes())
    .expect("REPL input should be written");

  child.wait_with_output().expect("REPL should exit cleanly")
}

#[test]
fn braced_repl_compiles_a_multiline_block() {
  let output = run_repl(&[], ".card {\n  color: red;\n}\n:quit\n");
  assert!(
    output.status.success(),
    "{}",
    String::from_utf8_lossy(&output.stderr)
  );
  let stdout = String::from_utf8_lossy(&output.stdout);
  assert!(stdout.contains(".card {"), "{stdout}");
  assert!(stdout.contains("color: red;"), "{stdout}");
}

#[test]
fn repl_keeps_variables_between_submissions() {
  let output = run_repl(
    &[],
    "$brand: rebeccapurple;\n.card { color: $brand; }\n:quit\n",
  );
  assert!(
    output.status.success(),
    "{}",
    String::from_utf8_lossy(&output.stderr)
  );
  let stdout = String::from_utf8_lossy(&output.stdout);
  assert!(stdout.contains("color: rebeccapurple;"), "{stdout}");
}

#[test]
fn indented_repl_submits_on_a_blank_line() {
  let output = run_repl(&["--indented"], ".card\n  color: red\n\n:quit\n");
  assert!(
    output.status.success(),
    "{}",
    String::from_utf8_lossy(&output.stderr)
  );
  let stdout = String::from_utf8_lossy(&output.stdout);
  assert!(stdout.contains(".card {"), "{stdout}");
  assert!(stdout.contains("color: red;"), "{stdout}");
}

#[test]
fn repl_continues_after_a_parse_error() {
  let output = run_repl(
    &[],
    ".broken { color: ; }\n.good { color: green; }\n:quit\n",
  );
  assert!(
    output.status.success(),
    "{}",
    String::from_utf8_lossy(&output.stdout)
  );
  let stderr = String::from_utf8_lossy(&output.stderr);
  let stdout = String::from_utf8_lossy(&output.stdout);
  assert!(!stderr.is_empty(), "expected a diagnostic on stderr");
  assert!(stdout.contains(".good {"), "{stdout}");
  assert!(stdout.contains("color: green;"), "{stdout}");
}

#[test]
fn repl_reset_discards_prior_session_definitions() {
  let output = run_repl(
    &[],
    "$brand: rebeccapurple;\n:reset\n.card { color: red; }\n:quit\n",
  );
  assert!(
    output.status.success(),
    "{}",
    String::from_utf8_lossy(&output.stderr)
  );
  let stdout = String::from_utf8_lossy(&output.stdout);
  assert!(stdout.contains("VASS session reset."), "{stdout}");
  assert!(stdout.contains("color: red;"), "{stdout}");
}
#[test]
fn repl_help_command_and_short_alias_print_usage() {
  let output = run_repl(&[], ":h\n:quit\n");
  assert!(output.status.success());
  let stdout = String::from_utf8_lossy(&output.stdout);
  assert!(stdout.contains("VASS REPL commands:"), "{stdout}");
  assert!(stdout.contains(":reset"), "{stdout}");
  assert!(stdout.contains("blank line to submit"), "{stdout}");
}

#[test]
fn repl_loads_a_prelude_file_before_accepting_input() {
  let dir = tempfile::tempdir().unwrap();
  let prelude = dir.path().join("prelude.vcss");
  std::fs::write(&prelude, "$brand: rebeccapurple;\n.card { color: $brand; }").unwrap();

  let path = prelude.to_string_lossy().into_owned();
  let output = run_repl(&["--file", &path], ":quit\n");
  assert!(
    output.status.success(),
    "{}",
    String::from_utf8_lossy(&output.stderr)
  );
  let stdout = String::from_utf8_lossy(&output.stdout);
  assert!(stdout.contains(".card"), "{stdout}");
  assert!(stdout.contains("rebeccapurple"), "{stdout}");
}
