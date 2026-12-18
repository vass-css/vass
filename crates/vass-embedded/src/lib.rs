//! # VASS Embedded
//!
//! A host-application API for compiling VASS stylesheets without spawning the
//! command-line executable.
//!
//! The crate deliberately exposes the same parser, evaluator, and renderer
//! pipeline used by the VASS CLI. File compilation enables the evaluator's
//! normal relative `@use`, `@forward`, and `@import` resolution.

#![warn(missing_docs)]
#![warn(rustdoc::broken_intra_doc_links)]

use std::path::{Path, PathBuf};

use vass_core::ast::input::Syntax;
use vass_evaluator::{EvalOptions, evaluate_with};
use vass_transpiler::{OutputStyle, render};

/// Crate result type alias.
pub type Result<T> = std::result::Result<T, Error>;

/// Errors returned by the embedded compiler.
#[derive(Debug, thiserror::Error)]
pub enum Error {
  /// Protocol or host-integration error.
  #[error("Protocol error: {0}")]
  Protocol(String),

  /// Source file could not be read.
  #[error("I/O error: {0}")]
  Io(#[from] std::io::Error),

  /// Source text could not be parsed.
  #[error("VASS parse error: {0}")]
  Parse(String),

  /// A valid syntax tree could not be evaluated.
  #[error("VASS evaluation error: {0}")]
  Evaluation(String),
}

/// Options shared by in-memory and file-based compilation.
#[derive(Debug, Clone)]
pub struct CompileOptions {
  /// CSS serialization style.
  pub style: OutputStyle,
  /// Optional entry path used to resolve relative modules for in-memory input.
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

/// Compile source text using an explicitly selected VASS syntax.
///
/// The function runs the same parser, evaluator, module loader, and CSS
/// renderer as the CLI. When `options.entry` is set, relative module
/// references are resolved from that entry path.
pub fn compile_string(
  source: &str,
  syntax: Syntax,
  options: &CompileOptions,
) -> Result<String> {
  let sheet = vass_parser::parse(source, syntax)
    .map_err(|error| Error::Parse(error.to_string()))?;
  let eval_options = EvalOptions {
    entry: options.entry.clone(),
    load_paths: options.load_paths.clone(),
    loader: None,
  };
  let css = evaluate_with(&sheet, eval_options)
    .map_err(|error| Error::Evaluation(error.to_string()))?;
  Ok(render(&css, options.style))
}

/// Compile a `.vass` or `.vcss` file using its extension to select syntax.
///
/// The source file becomes the evaluator entry point, so file-backed
/// `@use`, `@forward`, and `@import` rules use the same relative path
/// resolution behavior as the CLI.
pub fn compile_file(path: impl AsRef<Path>, options: &CompileOptions) -> Result<String> {
  let path = path.as_ref();
  let source = std::fs::read_to_string(path)?;
  let syntax = vass_parser::detect_syntax(path);
  let file_options = CompileOptions {
    entry: Some(path.to_path_buf()),
    ..options.clone()
  };
  compile_string(&source, syntax, &file_options)
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn compile_options_default_to_expanded_output() {
    let options = CompileOptions::default();
    assert_eq!(options.style, OutputStyle::Expanded);
    assert!(options.entry.is_none());
    assert!(options.load_paths.is_empty());
  }

  #[test]
  fn parse_errors_are_reported_as_parse_errors() {
    let error = compile_string(
      ".card { color: ; }",
      Syntax::Braces,
      &CompileOptions::default(),
    )
    .unwrap_err();
    assert!(matches!(error, Error::Parse(_)));
  }

  #[test]
  fn io_errors_are_reported_without_panicking() {
    let missing = std::env::temp_dir().join(format!(
      "vass-embedded-missing-{}-{}.vcss",
      std::process::id(),
      std::thread::current().name().unwrap_or("test")
    ));
    let error = compile_file(&missing, &CompileOptions::default()).unwrap_err();
    assert!(matches!(error, Error::Io(_)));
  }
}
