//! Parser module
//!
//! Entry points for parsing `.vass` (indented) and `.vcss` (braces) source.

pub mod base;
pub mod braces;
pub mod indented;
pub mod selector;
pub mod stylesheet;

pub use stylesheet::{parse_expr_snippet, parse_interp_text};
pub use vass_core::ast::input::statement::Stylesheet;
pub use vass_core::ast::input::{AstNodeKind, AstNodeSpan, ParsedStylesheet, Syntax};
pub use vass_core::error::Result;

/// Parse `source` using `syntax`
pub fn parse(source: &str, syntax: Syntax) -> Result<Stylesheet> {
  match syntax {
    Syntax::Indented => indented::parse(source),
    Syntax::Braces => braces::parse(source),
  }
}

/// Parse source using syntax and retain statement/expression source spans.
pub fn parse_with_spans(source: &str, syntax: Syntax) -> Result<ParsedStylesheet> {
  match syntax {
    Syntax::Indented => indented::parse_with_spans(source),
    Syntax::Braces => braces::parse_with_spans(source),
  }
}

/// Guess the syntax from a file extension
pub fn detect_syntax(path: &std::path::Path) -> Syntax {
  match path.extension().and_then(|e| e.to_str()) {
    Some("vass") => Syntax::Indented,
    _ => Syntax::Braces,
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_parse_braces() {
    let result = parse(".a { color: red; }", Syntax::Braces);
    assert!(result.is_ok());
  }

  #[test]
  fn test_parse_indented() {
    let result = parse(".a\n  color: red\n", Syntax::Indented);
    assert!(result.is_ok());
  }

  #[test]
  fn test_braces_ast_spans_cover_nested_statements_and_expressions() {
    let source = ".root { color: \"বাংলা\"; .nested { width: 1px; } }";
    let parsed = parse_with_spans(source, Syntax::Braces).unwrap();
    let spans = &parsed.node_spans;

    assert_eq!(spans.len(), 6);
    for (expected_id, entry) in spans.iter().enumerate() {
      assert_eq!(entry.node_id, expected_id as u32);
      assert!(
        source.get(entry.span.range()).is_some(),
        "span must use UTF-8 byte boundaries"
      );
    }
    assert_eq!(spans[0].kind, AstNodeKind::Statement);
    assert_eq!(spans[0].parent_id, None);
    assert_eq!(spans[1].parent_id, Some(0));
    assert_eq!(spans[2].kind, AstNodeKind::Expression);
    assert_eq!(spans[2].parent_id, Some(1));
    assert_eq!(spans[3].parent_id, Some(0));
    assert_eq!(spans[4].parent_id, Some(3));
    assert_eq!(spans[5].parent_id, Some(4));
  }

  #[test]
  fn test_indented_ast_spans_cover_nested_statements() {
    let source = ".root\n  color: red\n  .nested\n    width: 1px\n";
    let parsed = parse_with_spans(source, Syntax::Indented).unwrap();
    let spans = &parsed.node_spans;
    assert_eq!(spans.len(), 6);
    assert_eq!(spans[0].parent_id, None);
    assert_eq!(spans[1].parent_id, Some(0));
    assert_eq!(spans[2].parent_id, Some(1));
    assert_eq!(spans[3].parent_id, Some(0));
    assert_eq!(spans[4].parent_id, Some(3));
    assert_eq!(spans[5].parent_id, Some(4));
    for entry in spans {
      assert!(source.get(entry.span.range()).is_some());
    }
  }

  #[test]
  fn test_detect_syntax_vass() {
    let path = std::path::Path::new("test.vass");
    assert_eq!(detect_syntax(path), Syntax::Indented);
  }

  #[test]
  fn test_detect_syntax_vcss() {
    let path = std::path::Path::new("test.vcss");
    assert_eq!(detect_syntax(path), Syntax::Braces);
  }

  #[test]
  fn test_detect_syntax_unknown() {
    let path = std::path::Path::new("test.css");
    assert_eq!(detect_syntax(path), Syntax::Braces);
  }

  #[test]
  fn test_detect_syntax_no_extension() {
    let path = std::path::Path::new("test");
    assert_eq!(detect_syntax(path), Syntax::Braces);
  }
}
