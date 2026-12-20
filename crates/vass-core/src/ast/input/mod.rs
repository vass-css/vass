//! VASS AST (input)
//!
//! The tree the parser builds from `.vass` (indented) or `.vcss` (braces)
//! source before evaluation.

pub mod expression;
pub mod statement;

pub use expression::Expr;
pub use statement::{Statement, Stylesheet};

use crate::token::Span;

/// Kind of syntax-tree node associated with an AstNodeSpan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AstNodeKind {
  /// A stylesheet statement (rule, declaration, directive, comment, and so on).
  Statement,
  /// A complete value-expression production parsed by the expression parser.
  Expression,
}

/// Source location for a node in parser preorder.
///
/// node_id is unique within one parsed stylesheet. parent_id identifies the
/// enclosing statement or expression, when one exists. Spans use UTF-8 byte
/// offsets and one-based line/column positions from the original source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AstNodeSpan {
  /// Preorder node identifier.
  pub node_id: u32,
  /// Identifier of the enclosing AST node, if any.
  pub parent_id: Option<u32>,
  /// Node category.
  pub kind: AstNodeKind,
  /// Exact source range occupied by this node.
  pub span: Span,
}

/// A parsed stylesheet together with its source-span index.
#[derive(Debug, Clone, PartialEq)]
pub struct ParsedStylesheet {
  /// Parsed VASS syntax tree.
  pub stylesheet: Stylesheet,
  /// Statement and complete value-expression spans in preorder.
  pub node_spans: Vec<AstNodeSpan>,
}

/// Which source syntax a stylesheet was written in
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Syntax {
  /// Indented syntax (`.vass`), like VASS
  Indented,
  /// Brace syntax (`.vcss`), like VCSS
  Braces,
}
