//! File-system integration for the VASS compiler.
//!
//! This crate composes the parser, evaluator, and CSS renderer for
//! applications that compile files or source strings without using the CLI.
//! Relative module loading is delegated to the evaluator, so @use,
//! @forward, and @import follow the same resolution rules as the compiler.
//! Synchronous and Tokio-based asynchronous file entry points are available.

#![warn(missing_docs)]

use std::path::{Path, PathBuf};

use vass_core::ast::input::Syntax;
use vass_core::error::ErrorKind;
use vass_evaluator::{EvalOptions, evaluate_with};
use vass_transpiler::{OutputStyle, render};

/// Crate result type alias.
pub type Result<T> = std::result::Result<T, Error>;

/// Errors returned by the file and compilation APIs.
#[derive(Debug, thiserror::Error)]
pub enum Error {
  /// File not found.
  #[error("File not found: {0}")]
  FileNotFound(String),

  /// Other file-system or stream error.
  #[error("IO error: {0}")]
  Io(#[from] std::io::Error),

  /// Module resolution error.
  #[error("Import error: {0}")]
  Import(String),

  /// Source parsing failed.
  #[error("Parse error: {0}")]
  Parse(String),

  /// Parsed source could not be evaluated.
  #[error("Evaluation error: {0}")]
  Evaluation(String),

  /// The output path resolves to the input file.
  #[error("Output would overwrite the input file: {0}")]
  OutputWouldOverwriteInput(String),
}

/// Options shared by source-string and file compilation.
#[derive(Debug, Clone)]
pub struct CompileOptions {
  /// CSS output style.
  pub style: OutputStyle,
  /// Optional entry path used for relative module resolution.
  pub entry: Option<PathBuf>,
  /// Additional module search directories.
  pub load_paths: Vec<PathBuf>,
}

impl Default for CompileOptions {
  fn default() -> Self {
    Self {
      style: OutputStyle::Expanded,
      entry: None,
      load_paths: Vec::new(),
    }
  }
}

/// Read a file to a string with a friendlier not-found error.
pub fn read_to_string(path: impl AsRef<Path>) -> Result<String> {
  let path = path.as_ref();
  std::fs::read_to_string(path).map_err(|error| map_read_error(path, error))
}

/// Read a file asynchronously using Tokio.
pub async fn read_to_string_async(path: impl AsRef<Path>) -> Result<String> {
  let path = path.as_ref();
  tokio::fs::read_to_string(path)
    .await
    .map_err(|error| map_read_error(path, error))
}

/// Compile source text with an explicit syntax and the shared evaluator.
pub fn compile_string(source: &str, syntax: Syntax, options: &CompileOptions) -> Result<String> {
  let stylesheet =
    vass_parser::parse(source, syntax).map_err(|error| Error::Parse(error.to_string()))?;
  let eval_options = EvalOptions {
    entry: options.entry.clone(),
    load_paths: options.load_paths.clone(),
    loader: None,
  };
  let css = evaluate_with(&stylesheet, eval_options).map_err(|error| match &error.kind {
    ErrorKind::Import => Error::Import(error.to_string()),
    ErrorKind::Io => Error::Io(std::io::Error::other(error.to_string())),
    _ => Error::Evaluation(error.to_string()),
  })?;
  Ok(render(&css, options.style))
}

/// Compile one file, selecting syntax from its extension.
///
/// The file is used as the evaluator entry point, enabling relative module
/// resolution for file-backed imports.
pub fn compile_file(path: impl AsRef<Path>, options: &CompileOptions) -> Result<String> {
  let path = path.as_ref();
  let source = read_to_string(path)?;
  compile_file_source(&source, path, options)
}

/// Compile one file asynchronously. Parsing and evaluation remain the same
/// as the synchronous API; only the initial file read is asynchronous.
pub async fn compile_file_async(
  path: impl AsRef<Path>,
  options: &CompileOptions,
) -> Result<String> {
  let path = path.as_ref();
  let source = read_to_string_async(path).await?;
  compile_file_source(&source, path, options)
}

/// Compile an input file and write CSS to an output path.
///
/// The parent directory is created when needed. The function rejects an
/// output path that resolves to the input file so a caller cannot
/// accidentally replace its source with generated CSS.
pub fn compile_to_file(
  input: impl AsRef<Path>,
  output: impl AsRef<Path>,
  options: &CompileOptions,
) -> Result<()> {
  let input = input.as_ref();
  let output = output.as_ref();
  ensure_distinct_paths(input, output)?;
  let css = compile_file(input, options)?;
  create_output_parent(output)?;
  std::fs::write(output, css)?;
  Ok(())
}

/// Asynchronous counterpart to compile_to_file.
pub async fn compile_to_file_async(
  input: impl AsRef<Path>,
  output: impl AsRef<Path>,
  options: &CompileOptions,
) -> Result<()> {
  let input = input.as_ref();
  let output = output.as_ref();
  ensure_distinct_paths(input, output)?;
  let css = compile_file_async(input, options).await?;
  let parent = output_parent(output);
  tokio::fs::create_dir_all(parent).await?;
  tokio::fs::write(output, css).await?;
  Ok(())
}

fn compile_file_source(source: &str, path: &Path, options: &CompileOptions) -> Result<String> {
  let syntax = vass_parser::detect_syntax(path);
  let file_options = CompileOptions {
    entry: Some(path.to_path_buf()),
    ..options.clone()
  };
  compile_string(source, syntax, &file_options)
}

fn map_read_error(path: &Path, error: std::io::Error) -> Error {
  if error.kind() == std::io::ErrorKind::NotFound {
    Error::FileNotFound(path.display().to_string())
  } else {
    Error::Io(error)
  }
}

fn output_parent(path: &Path) -> &Path {
  path
    .parent()
    .filter(|parent| !parent.as_os_str().is_empty())
    .unwrap_or_else(|| Path::new("."))
}

fn create_output_parent(path: &Path) -> Result<()> {
  std::fs::create_dir_all(output_parent(path))?;
  Ok(())
}

fn ensure_distinct_paths(input: &Path, output: &Path) -> Result<()> {
  if paths_equal(&comparison_path(input), &comparison_path(output)) {
    return Err(Error::OutputWouldOverwriteInput(
      input.display().to_string(),
    ));
  }
  Ok(())
}

fn comparison_path(path: &Path) -> PathBuf {
  if let Ok(path) = std::fs::canonicalize(path) {
    return path;
  }

  let parent = output_parent(path);
  let file_name = path.file_name().unwrap_or_default();
  std::fs::canonicalize(parent)
    .unwrap_or_else(|_| parent.to_path_buf())
    .join(file_name)
}

#[cfg(windows)]
fn paths_equal(left: &Path, right: &Path) -> bool {
  left
    .to_string_lossy()
    .eq_ignore_ascii_case(&right.to_string_lossy())
}

#[cfg(not(windows))]
fn paths_equal(left: &Path, right: &Path) -> bool {
  left == right
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn defaults_use_expanded_output() {
    let options = CompileOptions::default();
    assert_eq!(options.style, OutputStyle::Expanded);
    assert!(options.entry.is_none());
    assert!(options.load_paths.is_empty());
  }

  #[test]
  fn compiles_indented_source() {
    let css = compile_string(
      ".card\n  color: red\n",
      Syntax::Indented,
      &CompileOptions::default(),
    )
    .unwrap();
    assert_eq!(css, ".card {\n  color: red;\n}\n");
  }

  #[test]
  fn compiles_braced_source_with_compressed_output() {
    let options = CompileOptions {
      style: OutputStyle::Compressed,
      ..CompileOptions::default()
    };
    let css = compile_string(".card { color: red; }", Syntax::Braces, &options).unwrap();
    assert_eq!(css, ".card{color:red}\n");
  }

  #[test]
  fn parse_and_evaluation_failures_are_distinct() {
    let parse_error = compile_string(
      ".card { color: ; }",
      Syntax::Braces,
      &CompileOptions::default(),
    )
    .unwrap_err();
    assert!(matches!(parse_error, Error::Parse(_)));

    let eval_error = compile_string(
      ".card { color: $missing; }",
      Syntax::Braces,
      &CompileOptions::default(),
    )
    .unwrap_err();
    assert!(matches!(eval_error, Error::Evaluation(_)));
  }

  #[test]
  fn reads_and_compiles_a_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("main.vcss");
    std::fs::write(&path, ".card { color: red; }").unwrap();
    let css = compile_file(&path, &CompileOptions::default()).unwrap();
    assert!(css.contains("color: red"));
  }

  #[tokio::test]
  async fn asynchronously_reads_and_compiles_a_file() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("main.vass");
    std::fs::write(&path, ".card\n  color: red\n").unwrap();
    let css = compile_file_async(&path, &CompileOptions::default())
      .await
      .unwrap();
    assert!(css.contains("color: red"));
  }

  #[test]
  fn compile_to_file_creates_parent_directories() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("main.vcss");
    let output = dir.path().join("generated/nested/main.css");
    std::fs::write(&input, ".card { color: red; }").unwrap();
    compile_to_file(&input, &output, &CompileOptions::default()).unwrap();
    let css = std::fs::read_to_string(output).unwrap();
    assert!(css.contains("color: red"));
  }
  #[test]
  fn resolves_relative_modules_from_the_entry_file() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("main.vcss");
    let module_dir = dir.path().join("lib");
    std::fs::create_dir_all(&module_dir).unwrap();
    std::fs::write(module_dir.join("_button.vcss"), "$accent: #ff0000;").unwrap();
    std::fs::write(
      &input,
      "@use \"lib/button\";\n.btn { color: button.$accent; }",
    )
    .unwrap();

    let css = compile_file(&input, &CompileOptions::default()).unwrap();
    assert!(css.contains("color: #ff0000"), "{css}");
  }

  #[test]
  fn unresolved_modules_have_an_import_error() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("main.vcss");
    std::fs::write(&input, "@use \"missing-module\"; .card { color: red; }").unwrap();
    let error = compile_file(&input, &CompileOptions::default()).unwrap_err();
    assert!(matches!(error, Error::Import(_)), "{error:?}");
  }

  #[tokio::test]
  async fn compile_to_file_async_creates_output() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("main.vcss");
    let output = dir.path().join("async-output/main.css");
    std::fs::write(&input, ".card { color: blue; }").unwrap();
    compile_to_file_async(&input, &output, &CompileOptions::default())
      .await
      .unwrap();
    let css = tokio::fs::read_to_string(output).await.unwrap();
    assert!(css.contains("color: blue"));
  }


  #[test]
  fn output_cannot_replace_input() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("main.vcss");
    std::fs::write(&input, ".card { color: red; }").unwrap();
    let error = compile_to_file(&input, &input, &CompileOptions::default()).unwrap_err();
    assert!(matches!(error, Error::OutputWouldOverwriteInput(_)));
    assert_eq!(
      std::fs::read_to_string(input).unwrap(),
      ".card { color: red; }"
    );
  }

  #[test]
  fn missing_file_has_a_specific_error() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("missing.vcss");
    let error = read_to_string(&path).unwrap_err();
    assert!(matches!(error, Error::FileNotFound(_)));
  }
}
