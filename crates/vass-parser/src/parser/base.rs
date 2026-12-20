//! Shared parser infrastructure: token cursor and helpers

use vass_core::ast::input::{AstNodeKind, AstNodeSpan, Syntax};
use vass_core::error::{Error, Result};
use vass_core::token::{Position, Span};

use crate::lexer::{Tok, Token, tokenize};

/// A recursive-descent parser over a flat token stream
pub struct Parser {
  /// Original source (for raw-text slicing of selectors and at-rules)
  pub src: String,
  /// Token stream (always ends with `Tok::Eof`)
  pub tokens: Vec<Token>,
  /// Cursor into `tokens`
  pub pos: usize,
  /// Which syntax this parser is reading
  pub syntax: Syntax,
  /// A loud comment captured on a declaration line, to be emitted as its
  /// own statement on the next call (indented syntax trailing comments)
  pub pending_comment: Option<(String, u32, Span)>,
  /// Source spans collected for AST nodes while parsing.
  pub(crate) ast_node_spans: Vec<AstNodeSpan>,
  /// Active AST ancestry; each nested parser list adds its parent node.
  ast_node_stack: Vec<(u32, AstNodeKind)>,
  /// Next preorder identifier in this parser instance.
  next_ast_node_id: u32,
  /// Whether this parse call requested a source-span index.
  capture_ast_spans: bool,
}

impl Parser {
  /// Create a parser over `source` (brace syntax by default)
  pub fn new(source: &str) -> Result<Self> {
    Self::with_syntax(source, Syntax::Braces)
  }

  /// Create a parser with an explicit syntax.
  ///
  /// Regular parsing does not allocate the optional AST source-span index.
  pub fn with_syntax(source: &str, syntax: Syntax) -> Result<Self> {
    Self::with_tracking(source, syntax, false)
  }

  /// Create a parser with AST source-span collection enabled.
  pub(crate) fn with_syntax_and_spans(source: &str, syntax: Syntax) -> Result<Self> {
    Self::with_tracking(source, syntax, true)
  }

  fn with_tracking(source: &str, syntax: Syntax, capture_ast_spans: bool) -> Result<Self> {
    // Strip a leading UTF-8 BOM so `src` and the token stream share the
    // same coordinates: raw-text slicing (`raw_between` & friends) indexes
    // `src` with token byte offsets. With a BOM left in `src` every slice
    // shifts by 3 bytes, silently corrupting selectors and property names
    // (e.g. `.card` -> `.ca`) and producing cascading parse errors —
    // the classic "mixin not working" report for files saved on Windows.
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    Ok(Parser {
      src: source.to_string(),
      tokens: tokenize(source)?,
      pos: 0,
      syntax,
      pending_comment: None,
      ast_node_spans: Vec::new(),
      ast_node_stack: Vec::new(),
      next_ast_node_id: 0,
      capture_ast_spans,
    })
  }

  /// Peek at the current token
  pub fn peek(&self) -> &Token {
    &self.tokens[self.pos.min(self.tokens.len() - 1)]
  }

  /// Peek `n` tokens ahead
  pub fn peek_n(&self, n: usize) -> &Token {
    &self.tokens[(self.pos + n).min(self.tokens.len() - 1)]
  }

  /// Consume and return the current token
  pub fn bump(&mut self) -> Token {
    let tok = self.peek().clone();
    if self.pos < self.tokens.len() - 1 {
      self.pos += 1;
    }
    tok
  }

  /// Whether the current token has kind `k`
  pub fn at(&self, k: &Tok) -> bool {
    &self.peek().kind == k
  }

  /// Consume the current token if it has kind `k`; report whether it did
  pub fn eat(&mut self, k: &Tok) -> bool {
    if self.at(k) {
      self.bump();
      true
    } else {
      false
    }
  }

  /// Consume kind `k` or fail with `message`
  pub fn expect(&mut self, k: &Tok, message: impl Into<Box<str>>) -> Result<Token> {
    if self.at(k) {
      Ok(self.bump())
    } else {
      Err(self.error_here(message))
    }
  }

  /// Skip newline tokens
  pub fn skip_newlines(&mut self) {
    while self.at(&Tok::Newline) {
      self.bump();
    }
  }

  /// Skip silent (`//`) comments followed by their newline
  pub fn skip_silent_comments(&mut self) {
    while self.peek().is_silent_comment() {
      self.bump();
      self.eat(&Tok::Newline);
    }
  }

  /// Skip blank lines and silent comments (but keep loud comments)
  pub fn skip_trivia(&mut self) {
    loop {
      if self.at(&Tok::Newline) || self.peek().is_silent_comment() {
        self.bump();
        self.eat(&Tok::Newline);
      } else {
        break;
      }
    }
  }

  /// Skip loud (`/* ... */`) comment tokens. The reference treats a loud
  /// comment inside a declaration VALUE as whitespace and drops it from
  /// the output (`color: red /* c */` serializes as `color: red`), so the
  /// value parser skips them between items and at statement ends.
  pub fn skip_loud_comments(&mut self) {
    while self.peek().is_loud_comment() {
      self.bump();
    }
  }

  /// Advance past tokens until an `LBrace` at paren depth 0 (for vcss
  /// at-rule headers). Interpolation braces (`#{`) are counted as depth.
  pub fn skip_to_lbrace(&mut self) {
    let mut depth = 0i32;
    loop {
      let prev_hash = self
        .pos
        .checked_sub(1)
        .map(|p| self.tokens[p].kind == Tok::Hash)
        .unwrap_or(false);
      match self.peek().kind {
        Tok::LParen | Tok::LBracket => depth += 1,
        Tok::RParen | Tok::RBracket => depth -= 1,
        Tok::LBrace if depth == 0 && !prev_hash => return,
        Tok::LBrace => depth += 1,
        Tok::RBrace => depth -= 1,
        Tok::Eof => return,
        _ => {}
      }
      self.bump();
    }
  }

  /// Advance past tokens until `;`, a newline, or EOF at depth 0
  /// (does not consume the terminator)
  pub fn skip_to_terminator(&mut self) {
    let mut depth = 0i32;
    loop {
      let t = self.peek();
      match t.kind {
        Tok::LParen | Tok::LBrace | Tok::LBracket => depth += 1,
        Tok::RParen | Tok::RBrace | Tok::RBracket => depth -= 1,
        Tok::Semi | Tok::Newline | Tok::Eof if depth <= 0 => return,
        Tok::Eof => return,
        _ => {}
      }
      self.bump();
    }
  }

  /// Raw source text between the start of `a` and the start of `b`, trimmed
  pub fn raw_between(&self, a: &Token, b: &Token) -> String {
    self.src[a.start..b.start].trim().to_string()
  }

  /// Raw source text between the start of `a` and the end of `b`, trimmed
  pub fn raw_through(&self, a: &Token, b: &Token) -> String {
    self.src[a.start..b.end].trim().to_string()
  }

  /// Raw source text from a byte offset to the start of `b`, trimmed
  pub fn raw_from(&self, start: usize, b: &Token) -> String {
    self.src[start..b.start].trim().to_string()
  }

  /// Capture one complete parser node, preserving nested parent relationships.
  pub(crate) fn with_ast_node<T>(
    &mut self,
    kind: AstNodeKind,
    parse: impl FnOnce(&mut Self) -> Result<T>,
  ) -> Result<T> {
    if !self.capture_ast_spans {
      return parse(self);
    }

    let start_pos = self.pos;
    let node_id = self.begin_ast_node(kind);
    match parse(self) {
      Ok(value) => {
        let span = self.consumed_span(start_pos);
        self.finish_ast_node(node_id, span);
        Ok(value)
      }
      Err(error) => {
        self.cancel_ast_node(node_id);
        Err(error)
      }
    }
  }

  /// Capture a nested production whose opening token has already been consumed.
  pub(crate) fn with_ast_node_from_token<T>(
    &mut self,
    kind: AstNodeKind,
    opening: &Token,
    parse: impl FnOnce(&mut Self) -> Result<T>,
  ) -> Result<T> {
    if !self.capture_ast_spans {
      return parse(self);
    }

    let start_pos = self.pos;
    let node_id = self.begin_ast_node(kind);
    match parse(self) {
      Ok(value) => {
        let span = span_of(opening).merge(&self.consumed_span(start_pos));
        self.finish_ast_node(node_id, span);
        Ok(value)
      }
      Err(error) => {
        self.cancel_ast_node(node_id);
        Err(error)
      }
    }
  }

  /// Begin an AST node and return its preorder identifier.
  pub(crate) fn begin_ast_node(&mut self, kind: AstNodeKind) -> u32 {
    if !self.capture_ast_spans {
      return u32::MAX;
    }
    let id = self.next_ast_node_id;
    self.next_ast_node_id = self.next_ast_node_id.saturating_add(1);
    self.ast_node_stack.push((id, kind));
    id
  }

  /// Finish the currently active AST node with its exact source range.
  pub(crate) fn finish_ast_node(&mut self, node_id: u32, span: Span) {
    if !self.capture_ast_spans {
      return;
    }
    let (active_id, kind) = self
      .ast_node_stack
      .pop()
      .expect("AST node stack must contain the node being completed");
    debug_assert_eq!(active_id, node_id, "AST nodes must close in LIFO order");
    let parent_id = self.ast_node_stack.last().map(|(id, _)| *id);
    self.ast_node_spans.push(AstNodeSpan {
      node_id,
      parent_id,
      kind,
      span,
    });
  }

  /// Cancel a node after a parse error; failed parses never expose a partial index.
  pub(crate) fn cancel_ast_node(&mut self, node_id: u32) {
    if !self.capture_ast_spans {
      return;
    }
    let (active_id, _) = self
      .ast_node_stack
      .pop()
      .expect("AST node stack must contain the node being cancelled");
    debug_assert_eq!(active_id, node_id, "AST nodes must close in LIFO order");
  }

  /// Record a node which was materialized after its token was consumed.
  pub(crate) fn record_ast_node(&mut self, kind: AstNodeKind, span: Span) {
    if !self.capture_ast_spans {
      return;
    }
    let node_id = self.next_ast_node_id;
    self.next_ast_node_id = self.next_ast_node_id.saturating_add(1);
    let parent_id = self.ast_node_stack.last().map(|(id, _)| *id);
    self.ast_node_spans.push(AstNodeSpan {
      node_id,
      parent_id,
      kind,
      span,
    });
  }

  /// Source range from the first token at start_pos through the last consumed token.
  pub(crate) fn consumed_span(&self, start_pos: usize) -> Span {
    let first = self.tokens.get(start_pos).unwrap_or_else(|| self.peek());
    let last_index = if let Some((_, _, comment_span)) = &self.pending_comment {
      let comment_index = self
        .tokens
        .iter()
        .position(|token| {
          token.start == comment_span.start.offset && token.end == comment_span.end.offset
        })
        .unwrap_or_else(|| self.pos.saturating_sub(1));
      comment_index.saturating_sub(1).max(start_pos)
    } else {
      self.pos.saturating_sub(1).max(start_pos)
    };
    let last = self.tokens.get(last_index).unwrap_or(first);
    Span::from_positions(
      Position::new(first.start, first.line, first.col),
      Position::new(last.end, last.end_line, last.end_col),
    )
  }

  /// Whether this parser is collecting the optional AST span index.
  pub(crate) fn captures_ast_spans(&self) -> bool {
    self.capture_ast_spans
  }

  /// Merge expression spans parsed from an interpolation snippet back into
  /// this parser's original-source coordinate space.
  pub(crate) fn append_nested_ast_spans(
    &mut self,
    nested_spans: Vec<AstNodeSpan>,
    source_offset: usize,
  ) {
    if !self.capture_ast_spans || nested_spans.is_empty() {
      return;
    }

    let id_base = self.next_ast_node_id;
    let enclosing_id = self.ast_node_stack.last().map(|(id, _)| *id);
    let count = nested_spans.len() as u32;
    for entry in nested_spans {
      let node_id = id_base.saturating_add(entry.node_id);
      let parent_id = entry
        .parent_id
        .map(|parent| id_base.saturating_add(parent))
        .or(enclosing_id);
      let start_offset = source_offset.saturating_add(entry.span.start.offset);
      let end_offset = source_offset.saturating_add(entry.span.end.offset);
      self.ast_node_spans.push(AstNodeSpan {
        node_id,
        parent_id,
        kind: entry.kind,
        span: Span::from_positions(self.position_at(start_offset), self.position_at(end_offset)),
      });
    }
    self.next_ast_node_id = id_base.saturating_add(count);
  }

  fn position_at(&self, offset: usize) -> Position {
    let offset = offset.min(self.src.len());
    let prefix = self.src.get(..offset).unwrap_or_default();
    let line = prefix
      .chars()
      .filter(|character| *character == '\n')
      .count() as u32
      + 1;
    let column = prefix
      .rsplit('\n')
      .next()
      .unwrap_or_default()
      .chars()
      .count() as u32
      + 1;
    Position::new(offset, line, column)
  }

  /// Return spans in preorder identifier order.
  pub(crate) fn take_ast_node_spans(&mut self) -> Vec<AstNodeSpan> {
    let mut spans = std::mem::take(&mut self.ast_node_spans);
    spans.sort_by_key(|entry| entry.node_id);
    spans
  }

  /// A syntax error anchored at the current token
  pub fn error_here(&self, message: impl Into<Box<str>>) -> Error {
    Error::syntax(message).with_span(span_of(self.peek()))
  }

  /// A syntax error anchored at an explicit token
  pub fn error_at(&self, tok: &Token, message: impl Into<Box<str>>) -> Error {
    Error::syntax(message).with_span(span_of(tok))
  }
}

/// The core span covered by a token
pub fn span_of(tok: &Token) -> Span {
  Span::from_positions(
    Position::new(tok.start, tok.line, tok.col),
    Position::new(tok.end, tok.end_line, tok.end_col),
  )
}
