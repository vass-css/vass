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

  fn assert_complete_span_index(source: &str, parsed: &ParsedStylesheet) {
    let spans = &parsed.node_spans;
    assert!(
      !spans.is_empty(),
      "span-aware parsing must return AST source spans"
    );

    for (expected_id, entry) in spans.iter().enumerate() {
      assert_eq!(entry.node_id, expected_id as u32);
      assert!(!entry.span.is_empty(), "AST spans must not be empty");
      assert!(
        source.get(entry.span.range()).is_some(),
        "AST spans must use valid UTF-8 byte boundaries"
      );
      assert!(entry.span.start.line >= 1);
      assert!(entry.span.start.column >= 1);
      assert!(entry.span.end.line >= entry.span.start.line);
      if let Some(parent_id) = entry.parent_id {
        assert!(
          parent_id < entry.node_id,
          "parents must precede their children"
        );
        assert!(
          spans.iter().any(|candidate| candidate.node_id == parent_id),
          "every parent ID must resolve to a node in this parse result"
        );
      }
    }

    let statements: Vec<_> = spans
      .iter()
      .filter(|entry| entry.kind == AstNodeKind::Statement)
      .collect();
    assert_eq!(statements.len(), 4, "fixture has four statement AST nodes");
    assert_eq!(statements[0].parent_id, None);
    assert_eq!(statements[1].parent_id, Some(statements[0].node_id));
    assert_eq!(statements[2].parent_id, Some(statements[0].node_id));
    assert_eq!(statements[3].parent_id, Some(statements[2].node_id));

    let expressions: Vec<_> = spans
      .iter()
      .filter(|entry| entry.kind == AstNodeKind::Expression)
      .collect();
    assert!(
      expressions.len() > 4,
      "every expression grammar production must be represented, not only the root value"
    );
    assert!(
      expressions.iter().any(|entry| {
        entry.parent_id.is_some_and(|parent_id| {
          spans
            .iter()
            .any(|parent| parent.node_id == parent_id && parent.kind == AstNodeKind::Expression)
        })
      }),
      "nested expression productions must retain their parent relationship"
    );

    let declaration = statements[1];
    assert!(
      expressions
        .iter()
        .any(|entry| entry.parent_id == Some(declaration.node_id)),
      "declaration value expression must be parented to its declaration"
    );
  }

  #[test]
  fn test_braces_ast_spans_cover_nested_statements_and_expression_productions() {
    let source = ".root { color: \"বাংলা\"; .nested { width: 1px; } }";
    let parsed = parse_with_spans(source, Syntax::Braces).unwrap();
    assert_complete_span_index(source, &parsed);

    let root = parsed
      .node_spans
      .iter()
      .find(|entry| entry.kind == AstNodeKind::Statement && entry.parent_id.is_none())
      .unwrap();
    let root_source = source.get(root.span.range()).unwrap();
    assert!(root_source.starts_with(".root"));
    assert!(root_source.ends_with('}'));
  }

  #[test]
  fn test_indented_ast_spans_cover_nested_statements_and_expression_productions() {
    let source = ".root\n  color: red\n  .nested\n    width: 1px\n";
    let parsed = parse_with_spans(source, Syntax::Indented).unwrap();
    assert_complete_span_index(source, &parsed);

    let root = parsed
      .node_spans
      .iter()
      .find(|entry| entry.kind == AstNodeKind::Statement && entry.parent_id.is_none())
      .unwrap();
    let root_source = source.get(root.span.range()).unwrap();
    assert!(root_source.starts_with(".root"));
    assert!(root_source.contains(".nested"));
  }

  #[test]
  fn test_interpolation_expression_spans_are_rebased_to_original_source() {
    let source = ".root { content: \"x#{1 + 2}y\"; }";
    let parsed = parse_with_spans(source, Syntax::Braces).unwrap();

    let embedded = parsed
      .node_spans
      .iter()
      .find(|entry| {
        entry.kind == AstNodeKind::Expression && source.get(entry.span.range()) == Some("1 + 2")
      })
      .expect("interpolated expression must retain its exact source range");
    let parent = parsed
      .node_spans
      .iter()
      .find(|entry| Some(entry.node_id) == embedded.parent_id)
      .expect("interpolation expression parent must be present");
    assert_eq!(parent.kind, AstNodeKind::Expression);
    assert_eq!(
      source.get(parent.span.range()),
      Some("\"x#{1 + 2}y\""),
      "the interpolation expression must be nested under its string primary"
    );

    let legacy = parse(source, Syntax::Braces).unwrap();
    assert_eq!(
      parsed.stylesheet, legacy,
      "span-aware parsing must preserve the legacy AST payload"
    );
  }

  #[test]
  fn test_grouped_expression_spans_include_opening_and_closing_delimiters() {
    let source = ".root { value: (1 + [2]); }";
    let parsed = parse_with_spans(source, Syntax::Braces).unwrap();

    for expected in ["(1 + [2])", "[2]"] {
      assert!(
        parsed
          .node_spans
          .iter()
          .filter(|entry| entry.kind == AstNodeKind::Expression)
          .any(|entry| source.get(entry.span.range()) == Some(expected)),
        "missing complete grouped expression span for {expected}"
      );
    }

    assert_eq!(
      parsed.stylesheet,
      parse(source, Syntax::Braces).unwrap(),
      "span-aware parse must not alter the language AST"
    );
  }

  #[test]
  fn test_indented_trailing_comment_has_separate_non_overlapping_span() {
    let source = ".root\n  color: red /*! trailing */\n";
    let parsed = parse_with_spans(source, Syntax::Indented).unwrap();

    let declaration = parsed
      .node_spans
      .iter()
      .find(|entry| {
        entry.kind == AstNodeKind::Statement && source.get(entry.span.range()) == Some("color: red")
      })
      .unwrap_or_else(|| {
        let captured: Vec<_> = parsed
          .node_spans
          .iter()
          .map(|entry| {
            source
              .get(entry.span.range())
              .unwrap_or("<invalid UTF-8 range>")
          })
          .collect();
        panic!("declaration span must exclude its trailing comment; captured spans: {captured:?}");
      });
    let comment = parsed
      .node_spans
      .iter()
      .find(|entry| {
        entry.kind == AstNodeKind::Statement
          && source.get(entry.span.range()) == Some("/*! trailing */")
      })
      .expect("trailing comment must have its own source span");

    assert!(declaration.span.end.offset <= comment.span.start.offset);
    assert_eq!(declaration.parent_id, comment.parent_id);
    assert_eq!(
      parsed.stylesheet,
      parse(source, Syntax::Indented).unwrap(),
      "span-aware parsing must preserve statement and comment AST nodes"
    );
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
