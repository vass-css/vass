//! Reusable syntax and semantic validation for VASS stylesheets.
//!
//! The linter shares the parser's balance scanner and the evaluator used by
//! the compiler. It returns structured diagnostics instead of printing,
//! exiting the process, or writing files, so CLIs and editor integrations can
//! consume the same results.
//!
//! This crate currently performs syntax and evaluation checks. It does not
//! claim style-rule autofixes; those require dedicated rule definitions and
//! source edits.

#![warn(missing_docs)]

use std::path::{Path, PathBuf};

use vass_core::ast::input::Syntax;
use vass_core::error::{Diagnostic, Error as CoreError};
use vass_evaluator::{EvalOptions, evaluate_with};
use vass_parser::{detect_syntax, parse, scan_balance};

/// Crate result type alias retained for API compatibility.
pub type Result<T> = std::result::Result<T, Error>;

/// Linter errors retained for API compatibility.
#[derive(Debug, thiserror::Error)]
pub enum Error {
  /// A lint rule failed.
  #[error("Lint error: {0}")]
  LintRule(String),
}

/// Configuration for linting a source document.
#[derive(Debug, Clone, Default)]
pub struct LintOptions {
  /// Stop after parsing and do not evaluate expressions or imported modules.
  pub parse_only: bool,
  /// Optional entry file for resolving relative modules in in-memory source.
  pub entry: Option<PathBuf>,
  /// Additional directories searched by the evaluator for modules.
  pub load_paths: Vec<PathBuf>,
}

/// Lint source text with an explicitly selected syntax.
///
/// Bracket-balance diagnostics are emitted first. If bracket errors exist,
/// parsing is skipped to avoid cascading parser messages. Otherwise the
/// stylesheet is parsed and, unless parse_only is set, evaluated with the
/// configured entry path and module search paths.
pub fn lint_source(source: &str, syntax: Syntax, options: &LintOptions) -> Vec<Diagnostic> {
  let file = options
    .entry
    .as_deref()
    .map(|path| path.display().to_string());
  let attach_file = |error: CoreError| match &file {
    Some(file) => error.with_file_if_none(file.clone()),
    None => error,
  };

  let mut diagnostics = Vec::new();
  let balance_errors = scan_balance(source);
  if !balance_errors.is_empty() {
    diagnostics.extend(
      balance_errors
        .into_iter()
        .map(|error| Diagnostic::from_error(&attach_file(error))),
    );
    return diagnostics;
  }

  let stylesheet = match parse(source, syntax) {
    Ok(stylesheet) => stylesheet,
    Err(error) => {
      diagnostics.push(Diagnostic::from_error(&attach_file(error)));
      return diagnostics;
    }
  };

  if !options.parse_only {
    let eval_options = EvalOptions {
      entry: options.entry.clone(),
      load_paths: options.load_paths.clone(),
      loader: None,
    };
    if let Err(error) = evaluate_with(&stylesheet, eval_options) {
      diagnostics.push(Diagnostic::from_error(&attach_file(error)));
    }
  }

  diagnostics
}

/// Read and lint one source file.
///
/// Syntax is selected from the file extension. File-backed relative module
/// resolution is enabled by setting the file as the evaluator entry point.
pub fn lint_file(path: impl AsRef<Path>, options: &LintOptions) -> Vec<Diagnostic> {
  let path = path.as_ref();
  let file = path.display().to_string();
  match std::fs::read_to_string(path) {
    Ok(source) => {
      let mut file_options = options.clone();
      file_options.entry = Some(path.to_path_buf());
      lint_source(&source, detect_syntax(path), &file_options)
    }
    Err(error) => {
      let diagnostic = CoreError::io(format!("can't read file {file}: {error}")).with_file(file);
      vec![Diagnostic::from_error(&diagnostic)]
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use vass_core::error::Severity;

  #[test]
  fn valid_braced_source_has_no_diagnostics() {
    let diagnostics = lint_source(
      ".card { color: red; }",
      Syntax::Braces,
      &LintOptions::default(),
    );
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
  }

  #[test]
  fn valid_indented_source_has_no_diagnostics() {
    let diagnostics = lint_source(
      ".card\n  color: red\n",
      Syntax::Indented,
      &LintOptions::default(),
    );
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
  }

  #[test]
  fn reports_multiple_bracket_errors_without_parser_cascade() {
    let diagnostics = lint_source(
      ".card { color: (red; }\n.other { width: 1px)); }",
      Syntax::Braces,
      &LintOptions::default(),
    );
    assert_eq!(diagnostics.len(), 3, "{diagnostics:?}");
    assert!(
      diagnostics
        .iter()
        .all(|item| item.code.as_deref() == Some("E0014"))
    );
  }

  #[test]
  fn semantic_errors_are_reported() {
    let diagnostics = lint_source(
      ".card { color: $missing; }",
      Syntax::Braces,
      &LintOptions::default(),
    );
    assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
    assert_eq!(diagnostics[0].code.as_deref(), Some("E0004"));
    assert_eq!(diagnostics[0].severity, Severity::Error);
  }

  #[test]
  fn parse_only_skips_semantic_evaluation() {
    let diagnostics = lint_source(
      ".card { color: $missing; }",
      Syntax::Braces,
      &LintOptions {
        parse_only: true,
        ..LintOptions::default()
      },
    );
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
  }

  #[test]
  fn diagnostics_keep_the_entry_file_path() {
    let path = PathBuf::from("src/main.vcss");
    let diagnostics = lint_source(
      ".card { color: $missing; }",
      Syntax::Braces,
      &LintOptions {
        entry: Some(path.clone()),
        ..LintOptions::default()
      },
    );
    assert_eq!(diagnostics[0].file.as_deref(), Some("src/main.vcss"));
  }

  #[test]
  fn lint_file_reads_and_detects_syntax_from_extension() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("main.vass");
    std::fs::write(&path, ".card\n  color: red\n").unwrap();
    let diagnostics = lint_file(&path, &LintOptions::default());
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
  }

  #[test]
  fn lint_file_reports_io_errors_as_diagnostics() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("missing.vcss");
    let diagnostics = lint_file(&path, &LintOptions::default());
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].severity, Severity::Warning);
    assert_eq!(
      diagnostics[0].file.as_deref(),
      Some(path.to_string_lossy().as_ref())
    );
  }
}
