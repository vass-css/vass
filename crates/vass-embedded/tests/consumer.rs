//! Integration tests for the public host-application API.
//!
//! These tests intentionally import the crate as an external consumer would.

use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use vass_core::ast::input::Syntax;
use vass_embedded::{CompileOptions, Error, compile_file, compile_string};
use vass_transpiler::OutputStyle;

fn project_dir(label: &str) -> std::path::PathBuf {
  let nonce = SystemTime::now()
    .duration_since(UNIX_EPOCH)
    .expect("system clock must be after UNIX epoch")
    .as_nanos();
  let path = std::env::temp_dir().join(format!(
    "vass-embedded-{label}-{}-{nonce}",
    std::process::id()
  ));
  fs::create_dir_all(&path).expect("temporary project directory must be created");
  path
}

#[test]
fn external_consumer_compiles_braced_source() {
  let css = compile_string(
    ".card { color: red; }",
    Syntax::Braces,
    &CompileOptions::default(),
  )
  .expect("valid braced VASS should compile");
  assert_eq!(css, ".card {\n  color: red;\n}\n");
}

#[test]
fn external_consumer_compiles_indented_source() {
  let css = compile_string(
    ".card\n  color: red\n",
    Syntax::Indented,
    &CompileOptions::default(),
  )
  .expect("valid indented VASS should compile");
  assert_eq!(css, ".card {\n  color: red;\n}\n");
}

#[test]
fn external_consumer_can_select_compressed_output() {
  let options = CompileOptions {
    style: OutputStyle::Compressed,
    ..CompileOptions::default()
  };
  let css = compile_string(".card { color: red; }", Syntax::Braces, &options)
    .expect("valid source should compile in compressed mode");
  assert_eq!(css, ".card{color:red}\n");
}

#[test]
fn file_consumer_resolves_relative_imports_from_the_entry_file() {
  let project = project_dir("relative-import");
  let tokens = project.join("tokens.vcss");
  let entry = project.join("main.vcss");

  fs::write(&tokens, ".token { color: red; }\n").expect("import fixture must be written");
  fs::write(&entry, "@import \"tokens.vcss\";\n.main { color: blue; }\n")
    .expect("entry fixture must be written");

  let css = compile_file(&entry, &CompileOptions::default())
    .expect("entry should compile and resolve its relative import");
  assert!(
    css.contains(".token"),
    "imported rule must be emitted: {css}"
  );
  assert!(
    css.contains("color: red"),
    "imported declaration must be emitted: {css}"
  );
  assert!(css.contains(".main"), "entry rule must be emitted: {css}");
  assert!(
    css.contains("color: blue"),
    "entry declaration must be emitted: {css}"
  );

  fs::remove_dir_all(project).expect("temporary project should be removable");
}

#[test]
fn file_consumer_reports_missing_entry_files() {
  let missing = project_dir("missing-entry").join("missing.vcss");
  let error = compile_file(&missing, &CompileOptions::default())
    .expect_err("missing input should return an error rather than panic");
  assert!(matches!(error, Error::Io(_)));
}
