//! Lightweight source analysis: extract variables, mixins, functions and a
//! document-symbol tree directly from the raw text.
//!
//! Works on both syntaxes (`.vass` indented and `.vcss` braced) and is
//! comment/string aware. Positions are 0-based LSP positions.

use serde_json::Value;

use std::collections::{HashMap, HashSet};

use vass_core::ast::input::statement::{CallableDecl, Statement, UseRule};
use vass_core::ast::input::{AstNodeKind, Syntax};
use vass_parser::parse_with_spans;

/// A top-level or nested symbol found in the source
#[derive(Debug, Clone)]
pub struct Symbol {
  /// Symbol name (variable name without `$`, mixin/function name)
  pub name: String,
  /// Signature or value preview
  pub detail: String,
  /// 0-based line of the declaration
  pub line: u32,
  /// 0-based character of the name start
  pub col: u32,
  /// Kind of symbol
  pub kind: SymbolKind,
}

/// Kind of an indexed symbol
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SymbolKind {
  /// `$name: value`
  Variable,
  /// `@mixin name(params)`
  Mixin,
  /// `@function name(params)`
  Function,
  /// A style rule selector
  Rule,
  /// An at-rule such as `@media`
  AtRule,
}

/// Category of an identifier occurrence relevant to local symbol navigation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdentifierKind {
  /// A Sass-style variable reference with its leading dollar sign.
  Variable,
  /// A function or mixin name used in a call or include directive.
  Callable,
}

/// One identifier occurrence with a zero-based UTF-16 source range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdentifierOccurrence {
  /// Identifier text; variable names retain their leading dollar sign.
  pub name: String,
  /// Zero-based document line.
  pub line: u32,
  /// Zero-based UTF-16 start column, inclusive.
  pub start: u32,
  /// Zero-based UTF-16 end column, exclusive.
  pub end: u32,
  /// Identifier category.
  pub kind: IdentifierKind,
  /// Whether this range is the matching declaration in this document.
  pub is_declaration: bool,
}

/// LSP semantic-token type indices used by the VASS semantic-token legend.
#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SemanticTokenKind {
  /// Namespace or module identifier.
  Namespace = 0,
  /// Element selector or generic type identifier.
  Type = 1,
  /// Class, ID, or placeholder selector.
  Class = 2,
  /// Enum-like value.
  Enum = 3,
  /// Interface-like identifier.
  Interface = 4,
  /// Struct-like identifier.
  Struct = 5,
  /// Type parameter.
  TypeParameter = 6,
  /// Function or mixin parameter.
  Parameter = 7,
  /// Sass-style variable.
  Variable = 8,
  /// CSS property name.
  Property = 9,
  /// Enum member.
  EnumMember = 10,
  /// Event identifier.
  Event = 11,
  /// Function call.
  Function = 12,
  /// Mixin invocation or method.
  Method = 13,
  /// Macro-like directive.
  Macro = 14,
  /// Language directive or boolean-like keyword.
  Keyword = 15,
  /// Modifier keyword.
  Modifier = 16,
  /// Comment.
  Comment = 17,
  /// Quoted string.
  String = 18,
  /// Numeric literal including a CSS unit.
  Number = 19,
  /// Regular expression.
  Regexp = 20,
  /// Operator or structural punctuation.
  Operator = 21,
  /// Decorator.
  Decorator = 22,
}

/// One semantic token with a zero-based UTF-16 source range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemanticToken {
  /// Zero-based line number.
  pub line: u32,
  /// Zero-based UTF-16 start column.
  pub start: u32,
  /// Token length in UTF-16 code units.
  pub length: u32,
  /// LSP semantic-token type index.
  pub token_type: SemanticTokenKind,
  /// Bitset of LSP semantic-token modifiers.
  pub modifiers: u32,
}

/// Semantic-token modifier bit: the token is a declaration.
pub const SEMANTIC_MODIFIER_DECLARATION: u32 = 1 << 0;
/// Semantic-token modifier bit: the token is a definition.
pub const SEMANTIC_MODIFIER_DEFINITION: u32 = 1 << 1;

/// The full index of a document
#[derive(Debug, Clone, Default)]
pub struct Index {
  /// Variables, mixins and functions declared in the document
  pub symbols: Vec<Symbol>,
  /// LSP `DocumentSymbol[]` tree
  pub doc_symbols: Vec<Value>,
}

/// Comment/string-aware copy of the source where comments are removed and
/// string contents blanked, so brace counting and keyword matching are safe.
fn push_masked_char(output: &mut String, ch: char) {
  for _ in 0..ch.len_utf16() {
    output.push(' ');
  }
}

/// Comment/string-aware UTF-8-safe source view. Masking preserves UTF-16 width
/// so cursor and document-symbol positions remain aligned after non-BMP text.
fn code_view(source: &str) -> Vec<String> {
  let mut out_lines = Vec::new();
  let mut in_block_comment = false;
  for (line_index, raw_line) in source.lines().enumerate() {
    let line = if line_index == 0 {
      raw_line.strip_prefix('\u{feff}').unwrap_or(raw_line)
    } else {
      raw_line
    };
    let mut output = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
      if in_block_comment {
        if ch == '*' && chars.peek() == Some(&'/') {
          chars.next();
          push_masked_char(&mut output, '*');
          push_masked_char(&mut output, '/');
          in_block_comment = false;
        } else {
          push_masked_char(&mut output, ch);
        }
        continue;
      }
      match ch {
        '/' if chars.peek() == Some(&'*') => {
          chars.next();
          push_masked_char(&mut output, '/');
          push_masked_char(&mut output, '*');
          in_block_comment = true;
        }
        '/' if chars.peek() == Some(&'/') => break,
        '"' | '\'' => {
          output.push(ch);
          let quote = ch;
          while let Some(inner) = chars.next() {
            if inner == '\\' {
              push_masked_char(&mut output, inner);
              if let Some(escaped) = chars.next() {
                push_masked_char(&mut output, escaped);
              }
              continue;
            }
            if inner == quote {
              output.push(inner);
              break;
            }
            push_masked_char(&mut output, inner);
          }
        }
        _ => output.push(ch),
      }
    }
    out_lines.push(output);
  }
  out_lines
}

fn strip_line_comment(line: &str) -> &str {
  let bytes = line.as_bytes();
  let mut in_str: Option<u8> = None;
  let mut i = 0;
  while i < bytes.len() {
    let b = bytes[i];
    match in_str {
      Some(q) => {
        if b == b'\\' {
          i += 1;
        } else if b == q {
          in_str = None;
        }
      }
      None => match b {
        b'"' | b'\'' => in_str = Some(b),
        b'/' if i + 1 < bytes.len() && bytes[i + 1] == b'/' => return &line[..i],
        _ => {}
      },
    }
    i += 1;
  }
  line
}

/// Find the declaration `:` in `$name: value` (skipping `:` inside parens)
fn find_decl_colon(s: &str) -> Option<usize> {
  let mut paren = 0i32;
  for (i, c) in s.char_indices() {
    match c {
      '(' => paren += 1,
      ')' => paren -= 1,
      ':' if paren == 0 => return Some(i),
      _ => {}
    }
  }
  None
}

fn sanitize_ident(raw: &str) -> String {
  raw
    .chars()
    .take_while(|c| c.is_alphanumeric() || *c == '-' || *c == '_')
    .collect()
}

/// Is `s` (the text before `{` on a line) a `property: value` declaration
/// rather than a selector? Requires a space after the colon — pseudo-class
/// selectors like `.a:hover` / `a:focus` have none.
fn looks_like_decl(s: &str) -> bool {
  let t = s.trim();
  match t.find(':') {
    Some(i) => {
      // `color: red` has a space after ':'; `.a:hover` does not
      match t[i + 1..].chars().next() {
        Some(' ') | Some('\t') => {
          let key = &t[..i];
          !key.is_empty()
            && !key.contains([
              '.', '#', '>', '+', '~', '[', ']', '&', '*', ',', '(', ')', '@',
            ])
        }
        _ => false,
      }
    }
    None => false,
  }
}

struct Scope {
  /// Scope closes when brace depth drops to this value (braces syntax)
  close_at: u32,
  /// Header-line indent (indented syntax)
  indent: u32,
  node: Value,
}

fn attach(node: Value, stack: &mut [Scope], roots: &mut Vec<Value>) {
  if let Some(parent) = stack.last_mut() {
    parent.node["children"].as_array_mut().unwrap().push(node);
  } else {
    roots.push(node);
  }
}

/// Scan a source and build the symbol index + document-symbol tree.
pub fn analyze(source: &str) -> Index {
  let code = code_view(source);
  let braces = code.iter().any(|l| l.contains('{'));

  let mut symbols: Vec<Symbol> = Vec::new();
  let mut doc_symbols: Vec<Value> = Vec::new();
  let mut stack: Vec<Scope> = Vec::new();
  let mut depth: u32 = 0;

  for (ln, (raw, original_line)) in code.iter().zip(source.lines()).enumerate() {
    let line_no = ln as u32;
    let original_line = if ln == 0 {
      original_line
        .strip_prefix('\u{feff}')
        .unwrap_or(original_line)
    } else {
      original_line
    };
    let source_line = strip_line_comment(original_line).trim_end();
    let line = strip_line_comment(raw).trim_end();
    let trimmed = line.trim_start();
    if trimmed.is_empty() {
      continue;
    }
    let indent = (line.len() - trimmed.len()) as u32;
    let opens = trimmed.matches('{').count() as u32;
    let closes = trimmed.matches('}').count() as u32;

    // ---- indented syntax: close scopes at indent <= current ----
    if !braces {
      while let Some(top) = stack.last() {
        if top.indent >= indent {
          let s = stack.pop().unwrap();
          attach(s.node, &mut stack, &mut doc_symbols);
        } else {
          break;
        }
      }
    }

    // ---- variable declarations (both syntaxes) ----
    if trimmed.starts_with('$')
      && let Some(colon) = find_decl_colon(trimmed)
    {
      let name = sanitize_ident(&trimmed[1..colon]);
      if !name.is_empty() {
        let value = trimmed[colon + 1..].trim().trim_end_matches(';').trim();
        symbols.push(Symbol {
          detail: format!("${name}: {value}"),
          line: line_no,
          col: indent + 1,
          kind: SymbolKind::Variable,
          name: name.clone(),
        });
        // leaf node for the document outline
        let var_node = serde_json::json!({
            "name": format!("${name}"),
            "kind": 13,
            "detail": value,
            "range": {
                "start": { "line": line_no, "character": indent },
                "end": { "line": line_no, "character": source_line.encode_utf16().count() as u32 },
            },
            "selectionRange": {
                "start": { "line": line_no, "character": indent + 1 },
                "end": { "line": line_no, "character": indent + 1 + name.encode_utf16().count() as u32 },
            },
            "children": [],
        });
        if let Some(parent) = stack.last_mut() {
          parent.node["children"]
            .as_array_mut()
            .unwrap()
            .push(var_node);
        } else {
          doc_symbols.push(var_node);
        }
      }
    }

    // ---- mixin / function declarations (both syntaxes) ----
    for (marker, kind) in [
      ("@mixin ", SymbolKind::Mixin),
      ("@function ", SymbolKind::Function),
    ] {
      if let Some(rest) = trimmed.strip_prefix(marker) {
        let head = rest.split('{').next().unwrap_or(rest);
        let head = head.trim().trim_end_matches('{').trim();
        let (name, params) = match head.split_once('(') {
          Some((n, p)) => (
            n.trim().to_string(),
            p.split(')').next().unwrap_or("").trim().to_string(),
          ),
          None => (head.to_string(), String::new()),
        };
        if !name.is_empty() {
          let rest_offset = rest.as_ptr() as usize - trimmed.as_ptr() as usize;
          let name_col = trimmed[..rest_offset].encode_utf16().count() as u32;
          symbols.push(Symbol {
            detail: format!("{marker}{name}({params})"),
            line: line_no,
            col: name_col,
            kind,
            name,
          });
        }
      }
    }

    // ---- document-tree headers ----
    let is_at = trimmed.starts_with('@');
    let header = if braces {
      let before = trimmed.split('{').next().unwrap_or("");
      opens > 0 && !before.trim().is_empty() && (is_at || !looks_like_decl(before))
    } else {
      next_line_deeper(&code, ln, indent)
    };

    if header {
      let (name, sym_kind, name_col) = if is_at {
        let head = trimmed.split_whitespace().next().unwrap_or("@");
        let at_name = head.trim_start_matches('@');
        if at_name == "mixin" || at_name == "function" {
          let nm = symbols
            .iter()
            .rev()
            .find(|s| s.kind != SymbolKind::Variable && s.line == line_no)
            .map(|s| s.name.clone())
            .unwrap_or_else(|| at_name.to_string());
          (
            nm,
            if at_name == "mixin" {
              SymbolKind::Mixin
            } else {
              SymbolKind::Function
            },
            indent + 1,
          )
        } else {
          (at_name.to_string(), SymbolKind::AtRule, indent)
        }
      } else {
        let sel = if braces {
          trimmed.split('{').next().unwrap_or(trimmed).trim()
        } else {
          trimmed.trim()
        };
        (sel.to_string(), SymbolKind::Rule, indent)
      };
      let node = serde_json::json!({
          "name": name,
          "kind": symbol_lsp_kind(sym_kind),
          "range": {
              "start": { "line": line_no, "character": name_col },
              "end": { "line": line_no, "character": source_line.encode_utf16().count() as u32 },
          },
          "selectionRange": {
              "start": { "line": line_no, "character": name_col },
              "end": { "line": line_no, "character": name_col + name.encode_utf16().count() as u32 },
          },
          "children": [],
      });
      if braces {
        // this scope closes when depth returns to the pre-line depth
        stack.push(Scope {
          close_at: depth,
          indent,
          node,
        });
      } else {
        stack.push(Scope {
          close_at: 0,
          indent,
          node,
        });
      }
    }

    // ---- advance state ----
    if braces {
      depth = (depth + opens).saturating_sub(closes);
      while let Some(top) = stack.last() {
        if depth <= top.close_at {
          let s = stack.pop().unwrap();
          attach(s.node, &mut stack, &mut doc_symbols);
        } else {
          break;
        }
      }
    }
  }

  while let Some(s) = stack.pop() {
    attach(s.node, &mut stack, &mut doc_symbols);
  }

  Index {
    symbols,
    doc_symbols,
  }
}

/// Does the next non-empty code line have a deeper indent?
fn next_line_deeper(code: &[String], ln: usize, indent: u32) -> bool {
  for later in code.iter().skip(ln + 1) {
    let t = later.trim_start();
    if t.is_empty() {
      continue;
    }
    return (later.len() - t.len()) as u32 > indent;
  }
  false
}

fn symbol_lsp_kind(k: SymbolKind) -> u32 {
  match k {
    SymbolKind::Variable => 13,
    SymbolKind::Mixin => 6,     // Method
    SymbolKind::Function => 12, // Function
    SymbolKind::Rule => 5,      // Class
    SymbolKind::AtRule => 3,    // Namespace
  }
}

/// Collect variable and callable identifier occurrences from a stylesheet.
///
/// The scanner uses the same comment/string-aware source view as document
/// analysis. It returns UTF-16 ranges and keeps occurrences even when the
/// declaration is in another document, allowing workspace consumers to
/// resolve references against a separately indexed declaration.
pub fn collect_occurrences(source: &str) -> Vec<IdentifierOccurrence> {
  let code = code_view(source);
  let symbols = analyze(source).symbols;
  let mut occurrences = Vec::new();

  for (line_number, line) in code.iter().enumerate() {
    let characters: Vec<(usize, char)> = line.char_indices().collect();
    let mut index = 0usize;

    while index < characters.len() {
      let (start_byte, first) = characters[index];

      if first == '$' {
        let mut end_index = index + 1;
        while end_index < characters.len() {
          let scalar = characters[end_index].1;
          if scalar.is_alphanumeric() || scalar == '_' || scalar == '-' {
            end_index += 1;
          } else {
            break;
          }
        }

        if end_index > index + 1 {
          let end_byte = if end_index < characters.len() {
            characters[end_index].0
          } else {
            line.len()
          };
          let name = line[start_byte..end_byte].to_string();
          let start = line[..start_byte].encode_utf16().count() as u32;
          let end = line[..end_byte].encode_utf16().count() as u32;
          let is_declaration = symbols.iter().any(|symbol| {
            symbol.kind == SymbolKind::Variable
              && symbol.name == name.trim_start_matches('$')
              && symbol.line == line_number as u32
              && symbol.col.saturating_sub(1) == start
          });

          occurrences.push(IdentifierOccurrence {
            name,
            line: line_number as u32,
            start,
            end,
            kind: IdentifierKind::Variable,
            is_declaration,
          });
          index = end_index;
          continue;
        }
      }

      let is_identifier_start = first.is_alphanumeric() || first == '_' || first == '-';
      if is_identifier_start {
        let mut end_index = index + 1;
        while end_index < characters.len() {
          let scalar = characters[end_index].1;
          if scalar.is_alphanumeric() || scalar == '_' || scalar == '-' {
            end_index += 1;
          } else {
            break;
          }
        }

        let end_byte = if end_index < characters.len() {
          characters[end_index].0
        } else {
          line.len()
        };
        let before = line[..start_byte].trim_end();
        let after = line[end_byte..].trim_start();
        let is_include_target = before.ends_with("@include");
        let is_call_target = after.starts_with('(');

        if is_include_target || is_call_target {
          let name = line[start_byte..end_byte].to_string();
          let start = line[..start_byte].encode_utf16().count() as u32;
          let end = line[..end_byte].encode_utf16().count() as u32;
          let is_declaration = symbols.iter().any(|symbol| {
            matches!(symbol.kind, SymbolKind::Mixin | SymbolKind::Function)
              && symbol.name == name
              && symbol.line == line_number as u32
              && symbol.col == start
          });

          occurrences.push(IdentifierOccurrence {
            name,
            line: line_number as u32,
            start,
            end,
            kind: IdentifierKind::Callable,
            is_declaration,
          });
          index = end_index;
          continue;
        }
        index = end_index;
        continue;
      }

      index += 1;
    }
  }

  occurrences
}

/// One parsed module dependency declared by @use or @forward.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModuleUse {
  /// Import URL without source quotes.
  pub url: String,
  /// Explicit namespace; None means the default namespace and Some("") means as *.
  pub namespace: Option<String>,
  /// True for @forward, false for @use.
  pub is_forward: bool,
  /// Optional public member allow-list.
  pub show: Vec<String>,
  /// Public member deny-list.
  pub hide: Vec<String>,
  /// Optional forwarded member prefix.
  pub prefix: Option<String>,
}

fn module_use_from_rule(rule: &UseRule, is_forward: bool) -> ModuleUse {
  ModuleUse {
    url: rule.url.clone(),
    namespace: rule.namespace.clone(),
    is_forward,
    show: rule.show.clone(),
    hide: rule.hide.clone(),
    prefix: rule.prefix.clone(),
  }
}

/// Extract top-level module dependencies using the real parser AST.
///
/// Invalid or incomplete documents return an empty list rather than making
/// editor navigation fail while the user is typing.
pub fn module_uses(source: &str, syntax: Syntax) -> Vec<ModuleUse> {
  let Ok(parsed) = parse_with_spans(normalized_source(source), syntax) else {
    return Vec::new();
  };
  parsed
    .stylesheet
    .body
    .iter()
    .filter_map(|statement| match statement {
      Statement::Use(rule) => Some(module_use_from_rule(rule, false)),
      Statement::Forward(rule) => Some(module_use_from_rule(rule, true)),
      _ => None,
    })
    .collect()
}

/// The semantic category of a symbol resolved by the navigation index.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResolvedSymbolKind {
  /// A Sass-style variable binding.
  Variable,
  /// A user-defined mixin.
  Mixin,
  /// A user-defined function.
  Function,
}

/// Stable identity for one lexical binding in a document.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ResolvedSymbol {
  /// Identity unique within this document analysis.
  pub id: u32,
  /// Spelling, including the leading dollar sign for variables.
  pub name: String,
  /// Symbol category.
  pub kind: ResolvedSymbolKind,
  /// Zero-based declaration line.
  pub line: u32,
  /// Zero-based UTF-16 declaration start.
  pub start: u32,
  /// Zero-based UTF-16 declaration end.
  pub end: u32,
}

/// One source occurrence together with the lexical binding it refers to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedOccurrence {
  /// Original lexical occurrence.
  pub occurrence: IdentifierOccurrence,
  /// Resolved binding, or None for external/unknown identifiers.
  pub symbol: Option<ResolvedSymbol>,
  /// Whether this occurrence declares or writes the binding.
  pub is_declaration: bool,
}

#[derive(Debug, Clone)]
struct LexicalScope {
  parent: Option<usize>,
  start: usize,
  end: usize,
  depth: usize,
  /// Mirrors evaluator assignment behaviour inside style-rule bodies.
  local_assign: bool,
}

#[derive(Debug, Clone)]
enum BindingEventKind {
  Variable {
    name: String,
    occurrence: usize,
    global: bool,
    guarded: bool,
    force_local: bool,
  },
  Callable {
    name: String,
    occurrence: usize,
    kind: ResolvedSymbolKind,
  },
}

#[derive(Debug, Clone)]
struct BindingEvent {
  offset: usize,
  scope: usize,
  kind: BindingEventKind,
}

fn normalized_source(source: &str) -> &str {
  source.strip_prefix('\u{feff}').unwrap_or(source)
}

fn occurrence_byte_offset(source: &str, occurrence: &IdentifierOccurrence) -> Option<usize> {
  let source = normalized_source(source);
  let mut line_start = 0usize;
  for (line_number, raw_line) in source.split('\n').enumerate() {
    if line_number == occurrence.line as usize {
      let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
      return Some(line_start + utf16_column_to_byte_index(line, occurrence.start));
    }
    line_start = line_start.saturating_add(raw_line.len()).saturating_add(1);
  }
  None
}

fn statement_count(statements: &[Statement]) -> usize {
  statements
    .iter()
    .map(|statement| {
      1 + match statement {
        Statement::Declaration { children, .. } => statement_count(children),
        Statement::StyleRule { body, .. }
        | Statement::AtRule { body, .. }
        | Statement::MixinDecl(CallableDecl { body, .. })
        | Statement::FunctionDecl(CallableDecl { body, .. })
        | Statement::Each { body, .. }
        | Statement::For { body, .. }
        | Statement::While { body, .. }
        | Statement::AtRoot { body, .. } => statement_count(body),
        Statement::Include { content, .. } => {
          content.as_deref().map(statement_count).unwrap_or_default()
        }
        Statement::If(chain) => {
          chain
            .clauses
            .iter()
            .map(|(_, body)| statement_count(body))
            .sum::<usize>()
            + chain
              .else_body
              .as_deref()
              .map(statement_count)
              .unwrap_or_default()
        }
        _ => 0,
      }
    })
    .sum()
}

fn add_body_scope(
  statements: &[Statement],
  statement_spans: &[vass_core::ast::input::AstNodeSpan],
  cursor: usize,
  parent: usize,
  local_assign: bool,
  scopes: &mut Vec<LexicalScope>,
) -> Option<usize> {
  let count = statement_count(statements);
  if count == 0 || cursor.checked_add(count)? > statement_spans.len() {
    return None;
  }
  let start = statement_spans.get(cursor)?.span.start.offset;
  let end = statement_spans.get(cursor + count - 1)?.span.end.offset;
  let depth = scopes.get(parent)?.depth.saturating_add(1);
  let id = scopes.len();
  scopes.push(LexicalScope {
    parent: Some(parent),
    start,
    end,
    depth,
    local_assign,
  });
  Some(id)
}

fn occurrence_in_range(
  occurrences: &[IdentifierOccurrence],
  offsets: &[usize],
  reserved: &HashSet<usize>,
  name: &str,
  start: usize,
  end: usize,
  declaration_only: bool,
) -> Option<usize> {
  occurrences
    .iter()
    .enumerate()
    .filter(|(index, occurrence)| {
      !reserved.contains(index)
        && occurrence.name == name
        && offsets
          .get(*index)
          .is_some_and(|offset| *offset >= start && *offset < end)
        && (!declaration_only || occurrence.is_declaration)
    })
    .min_by_key(|(index, _)| offsets[*index])
    .map(|(index, _)| index)
}

struct ResolverContext<'a> {
  occurrences: &'a [IdentifierOccurrence],
  offsets: &'a [usize],
  reserved: &'a mut HashSet<usize>,
  events: &'a mut Vec<BindingEvent>,
  scopes: &'a mut Vec<LexicalScope>,
}

fn add_parameter_event(
  name: &str,
  header_start: usize,
  body_start: usize,
  scope: usize,
  context: &mut ResolverContext<'_>,
) {
  let spelling = format!("${name}");
  if let Some(index) = occurrence_in_range(
    context.occurrences,
    context.offsets,
    context.reserved,
    &spelling,
    header_start,
    body_start,
    false,
  ) {
    context.reserved.insert(index);
    context.events.push(BindingEvent {
      offset: body_start,
      scope,
      kind: BindingEventKind::Variable {
        name: spelling,
        occurrence: index,
        global: false,
        guarded: false,
        force_local: true,
      },
    });
  }
}

fn add_variable_declaration_event(
  name: &str,
  global: bool,
  guarded: bool,
  span: &vass_core::ast::input::AstNodeSpan,
  scope: usize,
  context: &mut ResolverContext<'_>,
) {
  let spelling = format!("${name}");
  if let Some(index) = occurrence_in_range(
    context.occurrences,
    context.offsets,
    context.reserved,
    &spelling,
    span.span.start.offset,
    span.span.end.offset.saturating_add(1),
    true,
  ) {
    context.reserved.insert(index);
    context.events.push(BindingEvent {
      offset: span.span.end.offset,
      scope,
      kind: BindingEventKind::Variable {
        name: spelling,
        occurrence: index,
        global,
        guarded,
        force_local: false,
      },
    });
  }
}

fn add_callable_declaration_event(
  declaration: &CallableDecl,
  kind: ResolvedSymbolKind,
  span: &vass_core::ast::input::AstNodeSpan,
  body_start: usize,
  context: &mut ResolverContext<'_>,
) {
  if let Some(index) = occurrence_in_range(
    context.occurrences,
    context.offsets,
    context.reserved,
    &declaration.name,
    span.span.start.offset,
    body_start,
    true,
  ) {
    context.reserved.insert(index);
    context.events.push(BindingEvent {
      offset: body_start,
      scope: 0,
      kind: BindingEventKind::Callable {
        name: declaration.name.clone(),
        occurrence: index,
        kind,
      },
    });
  }
}

fn walk_statement_tree(
  statements: &[Statement],
  parent_scope: usize,
  statement_spans: &[vass_core::ast::input::AstNodeSpan],
  cursor: &mut usize,
  context: &mut ResolverContext<'_>,
) {
  for statement in statements {
    let Some(span) = statement_spans.get(*cursor).cloned() else {
      return;
    };
    *cursor += 1;

    match statement {
      Statement::VariableDecl {
        name,
        guarded,
        global,
        ..
      } => add_variable_declaration_event(name, *global, *guarded, &span, parent_scope, context),
      Statement::Declaration { children, .. } => {
        walk_statement_tree(children, parent_scope, statement_spans, cursor, context)
      }
      Statement::StyleRule { body, .. } => {
        if let Some(scope) = add_body_scope(
          body,
          statement_spans,
          *cursor,
          parent_scope,
          true,
          context.scopes,
        ) {
          walk_statement_tree(body, scope, statement_spans, cursor, context);
        }
      }
      Statement::AtRule { body, .. } => {
        let inherited = context.scopes[parent_scope].local_assign;
        if let Some(scope) = add_body_scope(
          body,
          statement_spans,
          *cursor,
          parent_scope,
          inherited,
          context.scopes,
        ) {
          walk_statement_tree(body, scope, statement_spans, cursor, context);
        }
      }
      Statement::MixinDecl(declaration) => {
        if let Some(scope) = add_body_scope(
          &declaration.body,
          statement_spans,
          *cursor,
          parent_scope,
          true,
          context.scopes,
        ) {
          let body_start = context.scopes[scope].start;
          add_callable_declaration_event(
            declaration,
            ResolvedSymbolKind::Mixin,
            &span,
            body_start,
            context,
          );
          for parameter in &declaration.params {
            add_parameter_event(
              &parameter.name,
              span.span.start.offset,
              body_start,
              scope,
              context,
            );
          }
          walk_statement_tree(&declaration.body, scope, statement_spans, cursor, context);
        }
      }
      Statement::FunctionDecl(declaration) => {
        if let Some(scope) = add_body_scope(
          &declaration.body,
          statement_spans,
          *cursor,
          parent_scope,
          false,
          context.scopes,
        ) {
          let body_start = context.scopes[scope].start;
          add_callable_declaration_event(
            declaration,
            ResolvedSymbolKind::Function,
            &span,
            body_start,
            context,
          );
          for parameter in &declaration.params {
            add_parameter_event(
              &parameter.name,
              span.span.start.offset,
              body_start,
              scope,
              context,
            );
          }
          walk_statement_tree(&declaration.body, scope, statement_spans, cursor, context);
        }
      }
      Statement::Include {
        content: Some(body),
        using,
        ..
      } => {
        let inherited = context.scopes[parent_scope].local_assign;
        if let Some(scope) = add_body_scope(
          body,
          statement_spans,
          *cursor,
          parent_scope,
          inherited,
          context.scopes,
        ) {
          let body_start = context.scopes[scope].start;
          for parameter in using {
            add_parameter_event(
              &parameter.name,
              span.span.start.offset,
              body_start,
              scope,
              context,
            );
          }
          walk_statement_tree(body, scope, statement_spans, cursor, context);
        }
      }
      Statement::If(chain) => {
        for (_, body) in &chain.clauses {
          walk_statement_tree(body, parent_scope, statement_spans, cursor, context);
        }
        if let Some(body) = &chain.else_body {
          walk_statement_tree(body, parent_scope, statement_spans, cursor, context);
        }
      }
      Statement::Each { vars, body, .. } => {
        let inherited = context.scopes[parent_scope].local_assign;
        if let Some(scope) = add_body_scope(
          body,
          statement_spans,
          *cursor,
          parent_scope,
          inherited,
          context.scopes,
        ) {
          let body_start = context.scopes[scope].start;
          for name in vars {
            add_parameter_event(name, span.span.start.offset, body_start, scope, context);
          }
          walk_statement_tree(body, scope, statement_spans, cursor, context);
        }
      }
      Statement::For { var, body, .. } => {
        let inherited = context.scopes[parent_scope].local_assign;
        if let Some(scope) = add_body_scope(
          body,
          statement_spans,
          *cursor,
          parent_scope,
          inherited,
          context.scopes,
        ) {
          let body_start = context.scopes[scope].start;
          add_parameter_event(var, span.span.start.offset, body_start, scope, context);
          walk_statement_tree(body, scope, statement_spans, cursor, context);
        }
      }
      // @if and @while share the surrounding evaluator scope.
      Statement::While { body, .. } => {
        walk_statement_tree(body, parent_scope, statement_spans, cursor, context);
      }
      Statement::AtRoot { body, .. } => {
        let inherited = context.scopes[parent_scope].local_assign;
        if let Some(scope) = add_body_scope(
          body,
          statement_spans,
          *cursor,
          parent_scope,
          inherited,
          context.scopes,
        ) {
          walk_statement_tree(body, scope, statement_spans, cursor, context);
        }
      }
      _ => {}
    }
  }
}

fn scope_at(scopes: &[LexicalScope], offset: usize) -> usize {
  scopes
    .iter()
    .enumerate()
    .filter(|(_, scope)| offset >= scope.start && offset < scope.end)
    .max_by_key(|(_, scope)| scope.depth)
    .map(|(index, _)| index)
    .unwrap_or(0)
}

fn nearest_variable_binding(
  scopes: &[LexicalScope],
  bindings: &[HashMap<String, ResolvedSymbol>],
  mut scope: usize,
  name: &str,
  include_root: bool,
) -> Option<(usize, ResolvedSymbol)> {
  loop {
    if (include_root || scope != 0)
      && let Some(symbol) = bindings.get(scope).and_then(|items| items.get(name))
    {
      return Some((scope, symbol.clone()));
    }
    let Some(parent) = scopes.get(scope).and_then(|entry| entry.parent) else {
      break;
    };
    scope = parent;
  }
  None
}

fn make_resolved_symbol(
  next_id: &mut u32,
  kind: ResolvedSymbolKind,
  name: String,
  occurrence: &IdentifierOccurrence,
) -> ResolvedSymbol {
  let symbol = ResolvedSymbol {
    id: *next_id,
    name,
    kind,
    line: occurrence.line,
    start: occurrence.start,
    end: occurrence.end,
  };
  *next_id = next_id.saturating_add(1);
  symbol
}

fn is_mixin_call(source: &str, occurrence: &IdentifierOccurrence) -> bool {
  let Some(line) = line_text_at(source, occurrence.line) else {
    return false;
  };
  let start = utf16_column_to_byte_index(line, occurrence.start);
  let before = line[..start].trim_end();
  before.ends_with("@include")
    || before.rsplit_once("@include").is_some_and(|(_, trailing)| {
      trailing.trim().chars().all(|scalar| {
        scalar.is_alphanumeric() || matches!(scalar, '_' | '-' | '.' | '$')
      })
    })
}

/// Whether a callable occurrence is written as an @include target.
pub fn is_mixin_occurrence(source: &str, occurrence: &IdentifierOccurrence) -> bool {
  occurrence.kind == IdentifierKind::Callable && is_mixin_call(source, occurrence)
}

/// Resolve variable, function and mixin occurrences using the parser's AST
/// statement spans and the evaluator's lexical assignment rules.
///
/// This index resolves symbols within one document. Import-aware cross-file
/// linking is handled by the workspace module index.
pub fn resolve_occurrences(source: &str, syntax: Syntax) -> Vec<ResolvedOccurrence> {
  let occurrences = collect_occurrences(source);
  let normalized = normalized_source(source);
  let offsets: Vec<usize> = occurrences
    .iter()
    .map(|occurrence| occurrence_byte_offset(normalized, occurrence).unwrap_or(usize::MAX))
    .collect();
  let mut resolved = vec![None; occurrences.len()];
  let mut reserved = HashSet::new();
  let mut scopes = vec![LexicalScope {
    parent: None,
    start: 0,
    end: normalized.len(),
    depth: 0,
    local_assign: false,
  }];
  let parsed = match parse_with_spans(normalized, syntax) {
    Ok(parsed) => parsed,
    Err(_) => {
      return occurrences
        .into_iter()
        .map(|occurrence| ResolvedOccurrence {
          is_declaration: occurrence.is_declaration,
          occurrence,
          symbol: None,
        })
        .collect();
    }
  };
  let statement_spans: Vec<_> = parsed
    .node_spans
    .into_iter()
    .filter(|entry| entry.kind == AstNodeKind::Statement)
    .collect();
  let mut events = Vec::new();
  let mut cursor = 0usize;
  {
    let mut context = ResolverContext {
      occurrences: &occurrences,
      offsets: &offsets,
      reserved: &mut reserved,
      events: &mut events,
      scopes: &mut scopes,
    };
    walk_statement_tree(
      &parsed.stylesheet.body,
      0,
      &statement_spans,
      &mut cursor,
      &mut context,
    );
  }

  // Binding events at an offset run before references beginning at that offset.
  let mut actions: Vec<(usize, u8, usize)> = Vec::new();
  for (event_index, event) in events.iter().enumerate() {
    actions.push((event.offset, 0, event_index));
  }
  for (occurrence_index, offset) in offsets.iter().enumerate() {
    if !reserved.contains(&occurrence_index) && *offset != usize::MAX {
      actions.push((*offset, 1, occurrence_index));
    }
  }
  actions.sort_by_key(|action| (action.0, action.1));

  let mut variable_bindings: Vec<HashMap<String, ResolvedSymbol>> =
    (0..scopes.len()).map(|_| HashMap::new()).collect();
  let mut mixin_bindings: HashMap<String, ResolvedSymbol> = HashMap::new();
  let mut function_bindings: HashMap<String, ResolvedSymbol> = HashMap::new();
  let mut next_symbol_id = 1u32;

  for (_, action_kind, index) in actions {
    if action_kind == 0 {
      let event = &events[index];
      match &event.kind {
        BindingEventKind::Variable {
          name,
          occurrence,
          global,
          guarded,
          force_local,
        } => {
          let existing =
            nearest_variable_binding(&scopes, &variable_bindings, event.scope, name, true);
          let target = if *force_local {
            Some((
              event.scope,
              variable_bindings[event.scope].get(name).cloned(),
            ))
          } else if *guarded && existing.is_some() {
            existing
              .as_ref()
              .map(|(scope, symbol)| (*scope, Some(symbol.clone())))
          } else if *global {
            Some((0, variable_bindings[0].get(name).cloned()))
          } else if scopes[event.scope].local_assign {
            nearest_variable_binding(&scopes, &variable_bindings, event.scope, name, false)
              .map(|(scope, symbol)| (scope, Some(symbol)))
              .or_else(|| {
                Some((
                  event.scope,
                  variable_bindings[event.scope].get(name).cloned(),
                ))
              })
          } else {
            existing
              .clone()
              .map(|(scope, symbol)| (scope, Some(symbol)))
              .or_else(|| {
                Some((
                  event.scope,
                  variable_bindings[event.scope].get(name).cloned(),
                ))
              })
          };

          if let Some((target_scope, previous)) = target {
            let symbol = if *guarded && existing.is_some() {
              previous.expect("guarded binding must retain the visible definition")
            } else if let Some(previous) = previous {
              previous
            } else {
              make_resolved_symbol(
                &mut next_symbol_id,
                ResolvedSymbolKind::Variable,
                name.clone(),
                &occurrences[*occurrence],
              )
            };
            if !(*guarded && existing.is_some()) {
              variable_bindings[target_scope].insert(name.clone(), symbol.clone());
            }
            resolved[*occurrence] = Some(symbol);
          }
        }
        BindingEventKind::Callable {
          name,
          occurrence,
          kind,
        } => {
          let symbol = make_resolved_symbol(
            &mut next_symbol_id,
            *kind,
            name.clone(),
            &occurrences[*occurrence],
          );
          match kind {
            ResolvedSymbolKind::Mixin => {
              mixin_bindings.insert(name.clone(), symbol.clone());
            }
            ResolvedSymbolKind::Function => {
              function_bindings.insert(name.clone(), symbol.clone());
            }
            ResolvedSymbolKind::Variable => {}
          }
          resolved[*occurrence] = Some(symbol);
        }
      }
    } else {
      let occurrence = &occurrences[index];
      let scope = scope_at(&scopes, offsets[index]);
      let symbol = match occurrence.kind {
        IdentifierKind::Variable => {
          nearest_variable_binding(&scopes, &variable_bindings, scope, &occurrence.name, true)
            .map(|(_, symbol)| symbol)
        }
        IdentifierKind::Callable => {
          if is_mixin_call(normalized, occurrence) {
            mixin_bindings.get(&occurrence.name).cloned()
          } else {
            function_bindings.get(&occurrence.name).cloned()
          }
        }
      };
      resolved[index] = symbol;
    }
  }

  occurrences
    .into_iter()
    .enumerate()
    .map(|(index, occurrence)| ResolvedOccurrence {
      is_declaration: occurrence.is_declaration || reserved.contains(&index),
      occurrence,
      symbol: resolved[index].clone(),
    })
    .collect()
}

/// Collect semantic tokens for both braced VCSS and indented VASS syntax.
///
/// Token positions and lengths use UTF-16 code units as required by LSP.
pub fn semantic_tokens(source: &str) -> Vec<SemanticToken> {
  let symbols = analyze(source).symbols;
  let mut tokens = Vec::new();
  let mut in_block_comment = false;

  for (line_number, raw_line) in source.split('\n').enumerate() {
    let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
    let line = if line_number == 0 {
      line.strip_prefix('\u{feff}').unwrap_or(line)
    } else {
      line
    };
    let characters: Vec<(usize, char)> = line.char_indices().collect();
    let mut index = 0usize;
    let mut url_parenthesis_depth = 0usize;
    let mut pending_url_function = false;

    let mut push_token =
      |start_byte: usize, end_byte: usize, token_type: SemanticTokenKind, modifiers: u32| {
        if end_byte <= start_byte {
          return;
        }
        let start = line[..start_byte].encode_utf16().count() as u32;
        let end = line[..end_byte].encode_utf16().count() as u32;
        tokens.push(SemanticToken {
          line: line_number as u32,
          start,
          length: end.saturating_sub(start),
          token_type,
          modifiers,
        });
      };

    while index < characters.len() {
      let (start_byte, scalar) = characters[index];
      if scalar.is_whitespace() {
        index += 1;
        continue;
      }

      if in_block_comment {
        let mut end_index = index;
        let mut closed = false;
        while end_index < characters.len() {
          if characters[end_index].1 == '*'
            && characters.get(end_index + 1).map(|entry| entry.1) == Some('/')
          {
            end_index += 2;
            closed = true;
            break;
          }
          end_index += 1;
        }
        let end_byte = if end_index < characters.len() {
          characters[end_index].0
        } else {
          line.len()
        };
        push_token(start_byte, end_byte, SemanticTokenKind::Comment, 0);
        index = end_index;
        if closed {
          in_block_comment = false;
        }
        continue;
      }

      if scalar == '/'
        && characters.get(index + 1).map(|entry| entry.1) == Some('/')
        && url_parenthesis_depth == 0
      {
        push_token(start_byte, line.len(), SemanticTokenKind::Comment, 0);
        break;
      }

      if scalar == '/' && characters.get(index + 1).map(|entry| entry.1) == Some('*') {
        let mut end_index = index + 2;
        let mut closed = false;
        while end_index < characters.len() {
          if characters[end_index].1 == '*'
            && characters.get(end_index + 1).map(|entry| entry.1) == Some('/')
          {
            end_index += 2;
            closed = true;
            break;
          }
          end_index += 1;
        }
        let end_byte = if end_index < characters.len() {
          characters[end_index].0
        } else {
          line.len()
        };
        push_token(start_byte, end_byte, SemanticTokenKind::Comment, 0);
        index = end_index;
        in_block_comment = !closed;
        continue;
      }

      if scalar == '"' || scalar == '\'' {
        let delimiter = scalar;
        let mut end_index = index + 1;
        let mut escaped = false;
        while end_index < characters.len() {
          let current = characters[end_index].1;
          if escaped {
            escaped = false;
          } else if current == '\\' {
            escaped = true;
          } else if current == delimiter {
            end_index += 1;
            break;
          }
          end_index += 1;
        }
        let end_byte = if end_index < characters.len() {
          characters[end_index].0
        } else {
          line.len()
        };
        push_token(start_byte, end_byte, SemanticTokenKind::String, 0);
        index = end_index;
        continue;
      }

      if scalar == '$' {
        let mut end_index = index + 1;
        while end_index < characters.len() {
          let current = characters[end_index].1;
          if current.is_alphanumeric() || current == '_' || current == '-' {
            end_index += 1;
          } else {
            break;
          }
        }
        if end_index > index + 1 {
          let end_byte = if end_index < characters.len() {
            characters[end_index].0
          } else {
            line.len()
          };
          let start_column = line[..start_byte].encode_utf16().count() as u32;
          let is_declaration = symbols.iter().any(|symbol| {
            symbol.kind == SymbolKind::Variable
              && symbol.name == line[start_byte + 1..end_byte]
              && symbol.line == line_number as u32
              && symbol.col.saturating_sub(1) == start_column
          });
          let modifiers = if is_declaration {
            SEMANTIC_MODIFIER_DECLARATION | SEMANTIC_MODIFIER_DEFINITION
          } else {
            0
          };
          push_token(start_byte, end_byte, SemanticTokenKind::Variable, modifiers);
          index = end_index;
          continue;
        }
      }

      if scalar == '@' {
        let mut end_index = index + 1;
        while end_index < characters.len() {
          let current = characters[end_index].1;
          if current.is_alphanumeric() || current == '_' || current == '-' {
            end_index += 1;
          } else {
            break;
          }
        }
        if end_index > index + 1 {
          let end_byte = if end_index < characters.len() {
            characters[end_index].0
          } else {
            line.len()
          };
          push_token(start_byte, end_byte, SemanticTokenKind::Keyword, 0);
          index = end_index;
          continue;
        }
      }

      let is_numeric_start = scalar.is_ascii_digit()
        || (scalar == '.'
          && characters
            .get(index + 1)
            .is_some_and(|entry| entry.1.is_ascii_digit()));
      if is_numeric_start {
        let mut end_index = index + 1;
        while end_index < characters.len() {
          let current = characters[end_index].1;
          let previous = characters[end_index - 1].1;
          let numeric = current.is_ascii_digit()
            || current == '.'
            || current.is_ascii_alphabetic()
            || current == '%'
            || (matches!(current, '+' | '-') && matches!(previous, 'e' | 'E'));
          if numeric {
            end_index += 1;
          } else {
            break;
          }
        }
        let end_byte = if end_index < characters.len() {
          characters[end_index].0
        } else {
          line.len()
        };
        push_token(start_byte, end_byte, SemanticTokenKind::Number, 0);
        index = end_index;
        continue;
      }

      if matches!(scalar, '.' | '#' | '%') {
        let next_is_identifier = characters
          .get(index + 1)
          .is_some_and(|entry| entry.1.is_alphanumeric() || entry.1 == '_' || entry.1 == '-');
        let previous_is_identifier = index > 0
          && (characters[index - 1].1.is_alphanumeric()
            || matches!(characters[index - 1].1, '_' | '-'));
        if next_is_identifier && !previous_is_identifier {
          let mut end_index = index + 2;
          while end_index < characters.len() {
            let current = characters[end_index].1;
            if current.is_alphanumeric() || current == '_' || current == '-' {
              end_index += 1;
            } else {
              break;
            }
          }
          let end_byte = if end_index < characters.len() {
            characters[end_index].0
          } else {
            line.len()
          };
          push_token(start_byte, end_byte, SemanticTokenKind::Class, 0);
          index = end_index;
          continue;
        }
      }

      let starts_negative_number = scalar == '-'
        && characters
          .get(index + 1)
          .is_some_and(|entry| entry.1.is_ascii_digit());
      let is_identifier_start =
        scalar.is_alphabetic() || scalar == '_' || (scalar == '-' && !starts_negative_number);
      if is_identifier_start {
        let mut end_index = index + 1;
        while end_index < characters.len() {
          let current = characters[end_index].1;
          if current.is_alphanumeric() || current == '_' || current == '-' {
            end_index += 1;
          } else {
            break;
          }
        }
        let end_byte = if end_index < characters.len() {
          characters[end_index].0
        } else {
          line.len()
        };

        let before = line[..start_byte].trim_end();
        let after = line[end_byte..].trim_start();
        let start_column = line[..start_byte].encode_utf16().count() as u32;
        let declaration_prefix = before.rsplit(['{', ';', '}']).next().unwrap_or(before);
        let is_property =
          declaration_prefix.chars().all(char::is_whitespace) && after.starts_with(':');
        let is_function = after.starts_with('(');
        let is_url_function = line[start_byte..end_byte].eq_ignore_ascii_case("url") && is_function;
        if is_url_function {
          pending_url_function = true;
        }
        let is_include = before.ends_with("@include");
        let is_declaration = symbols.iter().any(|symbol| {
          symbol.name == line[start_byte..end_byte]
            && symbol.line == line_number as u32
            && symbol.col == start_column
            && matches!(symbol.kind, SymbolKind::Function | SymbolKind::Mixin)
        });
        let is_boolean = matches!(&line[start_byte..end_byte], "true" | "false" | "null");

        let (token_type, modifiers) = if is_property {
          (SemanticTokenKind::Property, 0)
        } else if is_function || is_include || is_declaration {
          let kind = if is_declaration || is_include {
            SemanticTokenKind::Method
          } else {
            SemanticTokenKind::Function
          };
          let modifiers = if is_declaration {
            SEMANTIC_MODIFIER_DECLARATION | SEMANTIC_MODIFIER_DEFINITION
          } else {
            0
          };
          (kind, modifiers)
        } else if is_boolean {
          (SemanticTokenKind::Keyword, 0)
        } else {
          (SemanticTokenKind::Type, 0)
        };
        push_token(start_byte, end_byte, token_type, modifiers);
        index = end_index;
        continue;
      }

      if scalar == '(' {
        if pending_url_function {
          url_parenthesis_depth = 1;
          pending_url_function = false;
        } else if url_parenthesis_depth > 0 {
          url_parenthesis_depth += 1;
        }
      } else if scalar == ')' && url_parenthesis_depth > 0 {
        url_parenthesis_depth -= 1;
      }

      if matches!(
        scalar,
        '&'
          | '{'
          | '}'
          | ':'
          | ';'
          | ','
          | '('
          | ')'
          | '['
          | ']'
          | '+'
          | '-'
          | '*'
          | '/'
          | '%'
          | '>'
          | '<'
          | '='
          | '!'
          | '|'
          | '~'
      ) {
        let end_byte = characters
          .get(index + 1)
          .map(|entry| entry.0)
          .unwrap_or(line.len());
        push_token(start_byte, end_byte, SemanticTokenKind::Operator, 0);
      }

      index += 1;
    }
  }

  tokens.sort_by_key(|token| (token.line, token.start));
  tokens
}

/// Return a document line using LSP's zero-based line index.
///
/// Unlike `str::lines`, this also represents the empty final line after a
/// trailing newline. CRLF terminators are excluded from the returned text.
pub fn line_text_at(source: &str, line: u32) -> Option<&str> {
  let raw_line = source.split('\n').nth(line as usize)?;
  let raw_line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
  if line == 0 {
    Some(raw_line.strip_prefix('\u{feff}').unwrap_or(raw_line))
  } else {
    Some(raw_line)
  }
}

/// Convert an LSP UTF-16 code-unit column into a UTF-8 byte offset.
/// Positions inside a surrogate pair are clamped to the beginning of that scalar.
pub fn utf16_column_to_byte_index(line: &str, character: u32) -> usize {
  let target = character as usize;
  let mut units = 0usize;
  for (byte, scalar) in line.char_indices() {
    if units >= target {
      return byte;
    }
    let next = units + scalar.len_utf16();
    if target < next {
      return byte;
    }
    units = next;
  }
  line.len()
}

/// Convert a UTF-8 byte offset at a character boundary into an LSP UTF-16 column.
pub fn utf16_column_at_byte(line: &str, byte: usize) -> u32 {
  let safe_byte = (0..=byte.min(line.len()))
    .rev()
    .find(|&index| line.is_char_boundary(index))
    .unwrap_or(0);
  line[..safe_byte]
    .encode_utf16()
    .count()
    .min(u32::MAX as usize) as u32
}

/// Find a word at a zero-based LSP position; returned columns use UTF-16 code units.
pub fn word_at(source: &str, line: u32, character: u32) -> Option<(String, u32, u32)> {
  let line_text = line_text_at(source, line)?;
  let cursor = utf16_column_to_byte_index(line_text, character);
  let is_word = |scalar: char| scalar.is_alphanumeric() || scalar == '_' || scalar == '-';
  let mut start = cursor;
  while start > 0 {
    let (byte, scalar) = line_text[..start].char_indices().next_back()?;
    if is_word(scalar) {
      start = byte;
    } else {
      break;
    }
  }
  if start > 0 && line_text.as_bytes()[start - 1] == 36 {
    start -= 1;
  }
  let mut end = cursor;
  for (offset, scalar) in line_text[cursor..].char_indices() {
    if !is_word(scalar) {
      break;
    }
    end = cursor + offset + scalar.len_utf8();
  }
  if start >= end {
    return None;
  }
  Some((
    line_text[start..end].to_string(),
    utf16_column_at_byte(line_text, start),
    utf16_column_at_byte(line_text, end),
  ))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn indexes_vcss_symbols() {
    let src = "// comment $fake: red\n\
                   $accent: #e63946 !default;\n\
                   $big: $accent;\n\
                   \n\
                   @mixin card($pad: 16px) {\n\
                     padding: $pad;\n\
                   }\n\
                   @function double($n) {\n\
                     @return $n * 2;\n\
                   }\n\
                   .card { color: $accent; }\n\
                   @media (min-width: 100px) {\n\
                     .a { color: red; }\n\
                   }\n";
    let idx = analyze(src);
    let vars: Vec<_> = idx
      .symbols
      .iter()
      .filter(|s| s.kind == SymbolKind::Variable)
      .collect();
    assert_eq!(vars.len(), 2, "got {vars:?}");
    assert_eq!(vars[0].name, "accent");
    assert_eq!(vars[0].detail, "$accent: #e63946 !default");
    assert!(
      idx
        .symbols
        .iter()
        .any(|s| s.name == "card" && s.kind == SymbolKind::Mixin)
    );
    assert!(
      idx
        .symbols
        .iter()
        .any(|s| s.name == "double" && s.kind == SymbolKind::Function)
    );
    assert!(idx.doc_symbols.iter().any(|d| d["name"] == "media"));
    assert!(idx.doc_symbols.iter().any(|d| d["name"] == ".card"));
  }

  #[test]
  fn indexes_bass_symbols() {
    let src = "$c: red\n@mixin m($x)\n  color: $x\n.a\n  color: $c\n";
    let idx = analyze(src);
    assert!(
      idx
        .symbols
        .iter()
        .any(|s| s.name == "c" && s.kind == SymbolKind::Variable)
    );
    assert!(
      idx
        .symbols
        .iter()
        .any(|s| s.name == "m" && s.kind == SymbolKind::Mixin)
    );
    assert!(idx.doc_symbols.iter().any(|d| d["name"] == ".a"));
    assert!(idx.doc_symbols.iter().any(|d| d["name"] == "m"));
  }

  #[test]
  fn block_comments_blank_out() {
    let src = "/* $hidden: red */\n$real: blue;\n";
    let idx = analyze(src);
    assert_eq!(idx.symbols.len(), 1);
    assert_eq!(idx.symbols[0].name, "real");
  }

  #[test]
  fn braces_inside_strings_do_not_confuse() {
    let src = "$a: \"{\";\n.x { content: $a; }\n";
    let idx = analyze(src);
    assert_eq!(idx.symbols.len(), 1);
    assert!(idx.doc_symbols.iter().any(|d| d["name"] == ".x"));
  }

  #[test]
  fn nested_doc_symbols_vcss() {
    let src = ".outer {\n  .inner { color: red; }\n}\n";
    let idx = analyze(src);
    assert_eq!(idx.doc_symbols.len(), 1, "roots: {:?}", idx.doc_symbols);
    let kids = idx.doc_symbols[0]["children"].as_array().unwrap();
    assert_eq!(kids.len(), 1);
    assert_eq!(kids[0]["name"], ".inner");
  }

  #[test]
  fn nested_doc_symbols_bass() {
    let src = ".a\n  .b\n    color: red\n  .c\n    color: blue\n";
    let idx = analyze(src);
    assert_eq!(idx.doc_symbols.len(), 1, "roots: {:?}", idx.doc_symbols);
    let kids = idx.doc_symbols[0]["children"].as_array().unwrap();
    assert_eq!(kids.len(), 2);
    assert_eq!(kids[0]["name"], ".b");
    assert_eq!(kids[1]["name"], ".c");
  }

  #[test]
  fn pseudo_class_is_not_decl() {
    let src = ".card:hover { color: red; }\n.card:active {\n  color: blue;\n}\n";
    let idx = analyze(src);
    assert!(idx.doc_symbols.iter().any(|d| d["name"] == ".card:hover"));
    assert!(idx.doc_symbols.iter().any(|d| d["name"] == ".card:active"));
  }

  #[test]
  fn word_at_includes_dollar() {
    let src = "color: $accent;\n";
    let (w, s, e) = word_at(src, 0, 10).unwrap();
    assert_eq!(w, "$accent");
    assert_eq!(s, 7);
    assert_eq!(e, 14);
  }

  #[test]
  fn word_at_uses_utf16_columns_after_non_bmp_characters() {
    let src = "😀 $accent;\n";
    let (word, start, end) = word_at(src, 0, 5).unwrap();
    assert_eq!(word, "$accent");
    assert_eq!(start, 3);
    assert_eq!(end, 10);
  }

  #[test]
  fn utf16_position_conversion_never_slices_inside_a_scalar() {
    let line = "a😀বাংলা";
    assert_eq!(utf16_column_to_byte_index(line, 0), 0);
    assert_eq!(utf16_column_to_byte_index(line, 1), 1);
    assert_eq!(utf16_column_to_byte_index(line, 2), 1);
    assert_eq!(utf16_column_to_byte_index(line, 3), 5);
    assert_eq!(utf16_column_at_byte(line, 5), 3);
  }

  #[test]
  fn code_view_masks_non_bmp_strings_without_shifting_utf16_columns() {
    let source_line = ".card { content: \"😀\"; color: red; }";
    let code = code_view(&format!("{source_line}\n"));
    assert_eq!(
      code[0].encode_utf16().count(),
      source_line.encode_utf16().count()
    );
  }

  #[test]
  fn document_symbol_selector_ranges_use_utf16_columns() {
    let source_line = ".card { content: \"😀\"; color: red; }";
    let idx = analyze(&format!("{source_line}\n"));
    let selector = idx
      .doc_symbols
      .iter()
      .find(|node| node["name"] == ".card")
      .unwrap();
    assert_eq!(selector["selectionRange"]["start"]["character"], 0);
    assert_eq!(selector["selectionRange"]["end"]["character"], 5);
    assert_eq!(
      selector["range"]["end"]["character"],
      source_line.encode_utf16().count() as u64
    );
  }

  #[test]
  fn line_text_at_ignores_a_leading_utf8_bom() {
    assert_eq!(
      line_text_at("\u{feff}😀 $accent;\n", 0),
      Some("😀 $accent;")
    );
  }

  #[test]
  fn line_text_at_preserves_the_empty_line_after_a_trailing_newline() {
    assert_eq!(line_text_at("one\r\ntwo\r\n", 0), Some("one"));
    assert_eq!(line_text_at("one\r\ntwo\r\n", 1), Some("two"));
    assert_eq!(line_text_at("one\r\ntwo\r\n", 2), Some(""));
  }
  #[test]
  fn collect_occurrences_finds_variables_and_callable_references() {
    let source = "$accent: red;\n@mixin card($pad) {\n  padding: $pad;\n}\n@function double($n) {\n  @return $n * 2;\n}\n.a {\n  color: $accent;\n  @include card(4px);\n  width: double(2);\n}\n";
    let occurrences = collect_occurrences(source);

    let accent: Vec<_> = occurrences
      .iter()
      .filter(|occurrence| occurrence.name == "$accent")
      .collect();
    assert_eq!(accent.len(), 2, "{accent:?}");
    assert!(accent.iter().any(|occurrence| occurrence.is_declaration));
    assert!(accent.iter().any(|occurrence| !occurrence.is_declaration));

    let card: Vec<_> = occurrences
      .iter()
      .filter(|occurrence| occurrence.name == "card")
      .collect();
    assert_eq!(card.len(), 2, "{card:?}");
    assert!(card.iter().any(|occurrence| occurrence.is_declaration));
    assert!(card.iter().any(|occurrence| !occurrence.is_declaration));

    let double: Vec<_> = occurrences
      .iter()
      .filter(|occurrence| occurrence.name == "double")
      .collect();
    assert_eq!(double.len(), 2, "{double:?}");
    assert!(double.iter().any(|occurrence| occurrence.is_declaration));
    assert!(double.iter().any(|occurrence| !occurrence.is_declaration));
  }

  #[test]
  fn collect_occurrences_ignores_comments_and_string_contents() {
    let source = "// $hidden: red; ghost(1)\n$visible: \"ghost($hidden)\";\n.a {\n  // $commented\n  content: \"ghost($visible)\";\n  color: $visible;\n}\n";
    let occurrences = collect_occurrences(source);

    assert!(occurrences.iter().any(|item| item.name == "$visible"));
    assert!(!occurrences.iter().any(|item| item.name == "$hidden"));
    assert!(!occurrences.iter().any(|item| item.name == "ghost"));
    assert_eq!(
      occurrences
        .iter()
        .filter(|item| item.name == "$visible")
        .count(),
      2
    );
  }

  #[test]
  fn collect_occurrences_preserves_utf16_columns_after_non_bmp_text() {
    let source = ".a { content: \"😀\"; color: $accent; }\n";
    let occurrences = collect_occurrences(source);
    let accent = occurrences
      .iter()
      .find(|item| item.name == "$accent")
      .unwrap();
    assert_eq!(accent.start, 27);
    assert_eq!(accent.end, 34);
  }

  #[test]
  fn collect_occurrences_supports_indented_vass_and_external_declarations() {
    let source = ".a\n  color: $external\n  @include shared\n";
    let occurrences = collect_occurrences(source);
    let variable = occurrences
      .iter()
      .find(|item| item.name == "$external")
      .unwrap();
    let mixin = occurrences
      .iter()
      .find(|item| item.name == "shared")
      .unwrap();

    assert_eq!(variable.kind, IdentifierKind::Variable);
    assert!(!variable.is_declaration);
    assert_eq!(mixin.kind, IdentifierKind::Callable);
    assert!(!mixin.is_declaration);
  }
  #[test]
  fn semantic_tokens_classify_vcss_variables_properties_functions_and_selectors() {
    let source = "$accent: #fff;\n.button {\n  color: $accent;\n  width: calc(100% - 2px);\n}\n";
    let tokens = semantic_tokens(source);

    assert!(tokens.iter().any(|token| {
      token.token_type == SemanticTokenKind::Variable
        && token.modifiers & SEMANTIC_MODIFIER_DECLARATION != 0
    }));
    assert!(
      tokens
        .iter()
        .any(|token| token.token_type == SemanticTokenKind::Class)
    );
    assert!(
      tokens
        .iter()
        .any(|token| token.token_type == SemanticTokenKind::Property)
    );
    assert!(
      tokens
        .iter()
        .any(|token| token.token_type == SemanticTokenKind::Function)
    );
    assert!(
      tokens
        .iter()
        .any(|token| token.token_type == SemanticTokenKind::Number)
    );
    assert!(
      tokens
        .iter()
        .any(|token| token.token_type == SemanticTokenKind::Operator)
    );
  }

  #[test]
  fn semantic_tokens_preserve_comments_and_strings_without_fake_identifiers() {
    let source = "$real: red;\n.a {\n  // $commented ghost(1)\n  content: \"$stringVar fake()\";\n  color: $real;\n}\n";
    let tokens = semantic_tokens(source);

    assert!(
      tokens
        .iter()
        .any(|token| token.token_type == SemanticTokenKind::Comment)
    );
    assert!(
      tokens
        .iter()
        .any(|token| token.token_type == SemanticTokenKind::String)
    );
    assert_eq!(
      tokens
        .iter()
        .filter(|token| token.token_type == SemanticTokenKind::Variable)
        .count(),
      2
    );
    assert_eq!(
      tokens
        .iter()
        .filter(|token| token.token_type == SemanticTokenKind::Function)
        .count(),
      0
    );
  }

  #[test]
  fn semantic_tokens_support_indented_vass_and_at_rules() {
    let source = "$tone: red\n.card\n  @include surface($tone)\n  color: $tone\n";
    let tokens = semantic_tokens(source);

    assert!(
      tokens
        .iter()
        .any(|token| token.token_type == SemanticTokenKind::Keyword)
    );
    assert!(
      tokens
        .iter()
        .any(|token| token.token_type == SemanticTokenKind::Method)
    );
    assert!(
      tokens
        .iter()
        .any(|token| token.token_type == SemanticTokenKind::Property)
    );
    assert!(
      tokens
        .iter()
        .any(|token| token.token_type == SemanticTokenKind::Variable)
    );
    assert!(
      tokens
        .iter()
        .any(|token| token.token_type == SemanticTokenKind::Class)
    );
  }

  #[test]
  fn semantic_tokens_classify_parenthesis_free_mixin_definitions_and_includes() {
    let source =
      "@mixin surface\n  color: red\n.card\n  @include surface\n  @include surface($tone)\n";
    let tokens = semantic_tokens(source);
    let methods = tokens
      .iter()
      .filter(|token| token.token_type == SemanticTokenKind::Method)
      .collect::<Vec<_>>();

    assert_eq!(methods.len(), 3);
    assert_eq!(methods[0].line, 0);
    assert_eq!(
      methods[0].modifiers,
      SEMANTIC_MODIFIER_DECLARATION | SEMANTIC_MODIFIER_DEFINITION
    );
    assert_eq!(methods[1].line, 3);
    assert_eq!(methods[1].modifiers, 0);
    assert_eq!(methods[2].line, 4);
    assert_eq!(methods[2].modifiers, 0);
  }

  #[test]
  fn semantic_tokens_classify_inline_declarations_and_placeholder_selectors() {
    let source = ".card{background:url(https://example.test/a.png);color:red;width:calc(100% - 2px);}\n%btn{padding:4px;}\n";
    let tokens = semantic_tokens(source);
    let properties = tokens
      .iter()
      .filter(|token| token.token_type == SemanticTokenKind::Property)
      .collect::<Vec<_>>();

    assert_eq!(properties.len(), 4);
    assert_eq!(properties[0].line, 0);
    assert_eq!(properties[1].line, 0);
    assert_eq!(properties[2].line, 0);
    assert_eq!(properties[3].line, 1);
    assert!(
      !tokens
        .iter()
        .any(|token| token.token_type == SemanticTokenKind::Comment)
    );

    let placeholder = tokens
      .iter()
      .find(|token| token.line == 1 && token.start == 0)
      .unwrap();
    assert_eq!(placeholder.token_type, SemanticTokenKind::Class);
    assert_eq!(placeholder.length, 4);
  }

  #[test]
  fn semantic_tokens_use_utf16_positions_after_non_bmp_text() {
    let source = ".a { content: \"😀\"; color: $accent; }\n";
    let tokens = semantic_tokens(source);
    let accent = tokens
      .iter()
      .find(|token| token.token_type == SemanticTokenKind::Variable && token.modifiers == 0)
      .unwrap();
    assert_eq!(accent.start, 27);
    assert_eq!(accent.length, 7);
  }

  #[test]
  fn semantic_tokens_split_negative_css_numbers_from_operators() {
    let tokens = semantic_tokens(".a {\n  margin: -2px 1.5rem;\n}\n");
    assert!(
      tokens
        .iter()
        .any(|token| { token.token_type == SemanticTokenKind::Operator && token.length == 1 })
    );
    assert_eq!(
      tokens
        .iter()
        .filter(|token| token.token_type == SemanticTokenKind::Number)
        .count(),
      2
    );
  }

  #[test]
  fn semantic_tokens_keep_multiline_block_comment_state() {
    let source = ".a {\n  /* comment starts\n     $fake: red;\n  */\n  color: $real;\n}\n";
    let tokens = semantic_tokens(source);
    assert!(
      tokens
        .iter()
        .any(|token| { token.token_type == SemanticTokenKind::Comment && token.line == 2 })
    );
    assert_eq!(
      tokens
        .iter()
        .filter(|token| token.token_type == SemanticTokenKind::Variable)
        .count(),
      1
    );
  }
  #[test]
  fn extracts_module_dependencies_and_namespace_options_from_ast() {
    let source = r#"
@use "tokens" as palette;
@use "helpers" as *;
@forward "base" as core-* show mixin-a, $tone hide $secret;
"#;
    let modules = module_uses(source, Syntax::Braces);
    assert_eq!(modules.len(), 3, "{modules:?}");
    assert_eq!(modules[0].url, "tokens");
    assert_eq!(modules[0].namespace.as_deref(), Some("palette"));
    assert!(!modules[0].is_forward);
    assert_eq!(modules[1].url, "helpers");
    assert_eq!(modules[1].namespace.as_deref(), Some(""));
    assert_eq!(modules[2].url, "base");
    assert!(modules[2].is_forward);
    assert_eq!(modules[2].prefix.as_deref(), Some("core-"));
    assert!(modules[2].show.iter().any(|item| item == "mixin-a"));
    assert!(modules[2].hide.iter().any(|item| item == "$secret"));
  }

  #[test]
  fn module_dependency_parser_handles_indented_vass_syntax() {
    let source = "@use \"tokens\" as palette\n.a\n  color: palette.$tone\n";
    let modules = module_uses(source, Syntax::Indented);
    assert_eq!(modules.len(), 1, "{modules:?}");
    assert_eq!(modules[0].url, "tokens");
    assert_eq!(modules[0].namespace.as_deref(), Some("palette"));
  }

  #[test]
  fn recognizes_prefixed_namespaced_mixin_calls_without_matching_nested_functions() {
    let namespaced = "@include palette.theme-base-button();\n";
    let mixin = collect_occurrences(namespaced)
      .into_iter()
      .find(|occurrence| occurrence.name == "theme-base-button")
      .expect("namespaced mixin target should be an identifier");
    assert!(is_mixin_occurrence(namespaced, &mixin));

    let direct = "@include button();\n";
    let mixin = collect_occurrences(direct)
      .into_iter()
      .find(|occurrence| occurrence.name == "button")
      .expect("direct mixin target should be an identifier");
    assert!(is_mixin_occurrence(direct, &mixin));

    let nested = "@include button($value: calculate(1));\n";
    let function = collect_occurrences(nested)
      .into_iter()
      .find(|occurrence| occurrence.name == "calculate")
      .expect("nested function should be an identifier");
    assert!(!is_mixin_occurrence(nested, &function));
  }

  #[test]
  fn resolves_nested_variable_shadowing_by_binding_identity() {
    let source = "$tone: red;\n.outer {\n  $tone: blue;\n  color: $tone;\n  .inner {\n    $tone: green;\n    color: $tone;\n  }\n  border-color: $tone;\n}\n.other { color: $tone; }\n";
    let occurrences = resolve_occurrences(source, Syntax::Braces);
    let symbol_at = |line: u32| {
      occurrences
        .iter()
        .find(|item| item.occurrence.line == line && item.occurrence.name == "$tone")
        .and_then(|item| item.symbol.clone())
        .unwrap_or_else(|| panic!("unresolved $tone at line {line}: {occurrences:?}"))
    };

    let global = symbol_at(0);
    let outer = symbol_at(2);
    let outer_use = symbol_at(3);
    let inner = symbol_at(5);
    let inner_use = symbol_at(6);
    let outer_after_inner = symbol_at(8);
    let outside = symbol_at(10);

    assert_ne!(global.id, outer.id);
    // Nested style-rule assignment updates the nearest non-global local binding.
    assert_eq!(outer.id, inner.id);
    assert_eq!(outer.id, outer_use.id);
    assert_eq!(outer.id, outer_after_inner.id);
    assert_eq!(inner.id, inner_use.id);
    assert_eq!(global.id, outside.id);
  }

  #[test]
  fn resolves_indented_vass_shadowing_without_cross_scope_collisions() {
    let source = "$tone: red\n.outer\n  $tone: blue\n  color: $tone\n.other\n  color: $tone\n";
    let occurrences = resolve_occurrences(source, Syntax::Indented);
    let symbol_at = |line: u32| {
      occurrences
        .iter()
        .find(|item| item.occurrence.line == line && item.occurrence.name == "$tone")
        .and_then(|item| item.symbol.clone())
        .unwrap_or_else(|| panic!("unresolved $tone at line {line}: {occurrences:?}"))
    };

    let global = symbol_at(0);
    let local = symbol_at(2);
    let local_use = symbol_at(3);
    let outside_use = symbol_at(5);
    assert_ne!(global.id, local.id);
    assert_eq!(local.id, local_use.id);
    assert_eq!(global.id, outside_use.id);
  }

  #[test]
  fn resolves_function_parameters_separately_from_outer_variables() {
    let source = "$x: 1;\n@function scale($x) {\n  @return $x * 2;\n}\n.a { width: scale($x); }\n";
    let occurrences = resolve_occurrences(source, Syntax::Braces);
    let symbol_at = |line: u32, occurrence_index: usize| {
      occurrences
        .iter()
        .filter(|item| item.occurrence.line == line && item.occurrence.name == "$x")
        .nth(occurrence_index)
        .and_then(|item| item.symbol.clone())
        .unwrap_or_else(|| panic!("unresolved $x on line {line}: {occurrences:?}"))
    };

    let global_declaration = symbol_at(0, 0);
    let parameter = symbol_at(1, 0);
    let parameter_use = symbol_at(2, 0);
    let call_argument = symbol_at(4, 0);
    assert_ne!(global_declaration.id, parameter.id);
    assert_eq!(parameter.id, parameter_use.id);
    assert_eq!(global_declaration.id, call_argument.id);
  }
}
)
      })
    })
}

/// Whether a callable occurrence is written as an @include target.
pub fn is_mixin_occurrence(source: &str, occurrence: &IdentifierOccurrence) -> bool {
  occurrence.kind == IdentifierKind::Callable && is_mixin_call(source, occurrence)
}

/// Resolve variable, function and mixin occurrences using the parser's AST
/// statement spans and the evaluator's lexical assignment rules.
///
/// This index resolves symbols within one document. Import-aware cross-file
/// linking is handled by the workspace module index.
pub fn resolve_occurrences(source: &str, syntax: Syntax) -> Vec<ResolvedOccurrence> {
  let occurrences = collect_occurrences(source);
  let normalized = normalized_source(source);
  let offsets: Vec<usize> = occurrences
    .iter()
    .map(|occurrence| occurrence_byte_offset(normalized, occurrence).unwrap_or(usize::MAX))
    .collect();
  let mut resolved = vec![None; occurrences.len()];
  let mut reserved = HashSet::new();
  let mut scopes = vec![LexicalScope {
    parent: None,
    start: 0,
    end: normalized.len(),
    depth: 0,
    local_assign: false,
  }];
  let parsed = match parse_with_spans(normalized, syntax) {
    Ok(parsed) => parsed,
    Err(_) => {
      return occurrences
        .into_iter()
        .map(|occurrence| ResolvedOccurrence {
          is_declaration: occurrence.is_declaration,
          occurrence,
          symbol: None,
        })
        .collect();
    }
  };
  let statement_spans: Vec<_> = parsed
    .node_spans
    .into_iter()
    .filter(|entry| entry.kind == AstNodeKind::Statement)
    .collect();
  let mut events = Vec::new();
  let mut cursor = 0usize;
  {
    let mut context = ResolverContext {
      occurrences: &occurrences,
      offsets: &offsets,
      reserved: &mut reserved,
      events: &mut events,
      scopes: &mut scopes,
    };
    walk_statement_tree(
      &parsed.stylesheet.body,
      0,
      &statement_spans,
      &mut cursor,
      &mut context,
    );
  }

  // Binding events at an offset run before references beginning at that offset.
  let mut actions: Vec<(usize, u8, usize)> = Vec::new();
  for (event_index, event) in events.iter().enumerate() {
    actions.push((event.offset, 0, event_index));
  }
  for (occurrence_index, offset) in offsets.iter().enumerate() {
    if !reserved.contains(&occurrence_index) && *offset != usize::MAX {
      actions.push((*offset, 1, occurrence_index));
    }
  }
  actions.sort_by_key(|action| (action.0, action.1));

  let mut variable_bindings: Vec<HashMap<String, ResolvedSymbol>> =
    (0..scopes.len()).map(|_| HashMap::new()).collect();
  let mut mixin_bindings: HashMap<String, ResolvedSymbol> = HashMap::new();
  let mut function_bindings: HashMap<String, ResolvedSymbol> = HashMap::new();
  let mut next_symbol_id = 1u32;

  for (_, action_kind, index) in actions {
    if action_kind == 0 {
      let event = &events[index];
      match &event.kind {
        BindingEventKind::Variable {
          name,
          occurrence,
          global,
          guarded,
          force_local,
        } => {
          let existing =
            nearest_variable_binding(&scopes, &variable_bindings, event.scope, name, true);
          let target = if *force_local {
            Some((
              event.scope,
              variable_bindings[event.scope].get(name).cloned(),
            ))
          } else if *guarded && existing.is_some() {
            existing
              .as_ref()
              .map(|(scope, symbol)| (*scope, Some(symbol.clone())))
          } else if *global {
            Some((0, variable_bindings[0].get(name).cloned()))
          } else if scopes[event.scope].local_assign {
            nearest_variable_binding(&scopes, &variable_bindings, event.scope, name, false)
              .map(|(scope, symbol)| (scope, Some(symbol)))
              .or_else(|| {
                Some((
                  event.scope,
                  variable_bindings[event.scope].get(name).cloned(),
                ))
              })
          } else {
            existing
              .clone()
              .map(|(scope, symbol)| (scope, Some(symbol)))
              .or_else(|| {
                Some((
                  event.scope,
                  variable_bindings[event.scope].get(name).cloned(),
                ))
              })
          };

          if let Some((target_scope, previous)) = target {
            let symbol = if *guarded && existing.is_some() {
              previous.expect("guarded binding must retain the visible definition")
            } else if let Some(previous) = previous {
              previous
            } else {
              make_resolved_symbol(
                &mut next_symbol_id,
                ResolvedSymbolKind::Variable,
                name.clone(),
                &occurrences[*occurrence],
              )
            };
            if !(*guarded && existing.is_some()) {
              variable_bindings[target_scope].insert(name.clone(), symbol.clone());
            }
            resolved[*occurrence] = Some(symbol);
          }
        }
        BindingEventKind::Callable {
          name,
          occurrence,
          kind,
        } => {
          let symbol = make_resolved_symbol(
            &mut next_symbol_id,
            *kind,
            name.clone(),
            &occurrences[*occurrence],
          );
          match kind {
            ResolvedSymbolKind::Mixin => {
              mixin_bindings.insert(name.clone(), symbol.clone());
            }
            ResolvedSymbolKind::Function => {
              function_bindings.insert(name.clone(), symbol.clone());
            }
            ResolvedSymbolKind::Variable => {}
          }
          resolved[*occurrence] = Some(symbol);
        }
      }
    } else {
      let occurrence = &occurrences[index];
      let scope = scope_at(&scopes, offsets[index]);
      let symbol = match occurrence.kind {
        IdentifierKind::Variable => {
          nearest_variable_binding(&scopes, &variable_bindings, scope, &occurrence.name, true)
            .map(|(_, symbol)| symbol)
        }
        IdentifierKind::Callable => {
          if is_mixin_call(normalized, occurrence) {
            mixin_bindings.get(&occurrence.name).cloned()
          } else {
            function_bindings.get(&occurrence.name).cloned()
          }
        }
      };
      resolved[index] = symbol;
    }
  }

  occurrences
    .into_iter()
    .enumerate()
    .map(|(index, occurrence)| ResolvedOccurrence {
      is_declaration: occurrence.is_declaration || reserved.contains(&index),
      occurrence,
      symbol: resolved[index].clone(),
    })
    .collect()
}

/// Collect semantic tokens for both braced VCSS and indented VASS syntax.
///
/// Token positions and lengths use UTF-16 code units as required by LSP.
pub fn semantic_tokens(source: &str) -> Vec<SemanticToken> {
  let symbols = analyze(source).symbols;
  let mut tokens = Vec::new();
  let mut in_block_comment = false;

  for (line_number, raw_line) in source.split('\n').enumerate() {
    let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
    let line = if line_number == 0 {
      line.strip_prefix('\u{feff}').unwrap_or(line)
    } else {
      line
    };
    let characters: Vec<(usize, char)> = line.char_indices().collect();
    let mut index = 0usize;
    let mut url_parenthesis_depth = 0usize;
    let mut pending_url_function = false;

    let mut push_token =
      |start_byte: usize, end_byte: usize, token_type: SemanticTokenKind, modifiers: u32| {
        if end_byte <= start_byte {
          return;
        }
        let start = line[..start_byte].encode_utf16().count() as u32;
        let end = line[..end_byte].encode_utf16().count() as u32;
        tokens.push(SemanticToken {
          line: line_number as u32,
          start,
          length: end.saturating_sub(start),
          token_type,
          modifiers,
        });
      };

    while index < characters.len() {
      let (start_byte, scalar) = characters[index];
      if scalar.is_whitespace() {
        index += 1;
        continue;
      }

      if in_block_comment {
        let mut end_index = index;
        let mut closed = false;
        while end_index < characters.len() {
          if characters[end_index].1 == '*'
            && characters.get(end_index + 1).map(|entry| entry.1) == Some('/')
          {
            end_index += 2;
            closed = true;
            break;
          }
          end_index += 1;
        }
        let end_byte = if end_index < characters.len() {
          characters[end_index].0
        } else {
          line.len()
        };
        push_token(start_byte, end_byte, SemanticTokenKind::Comment, 0);
        index = end_index;
        if closed {
          in_block_comment = false;
        }
        continue;
      }

      if scalar == '/'
        && characters.get(index + 1).map(|entry| entry.1) == Some('/')
        && url_parenthesis_depth == 0
      {
        push_token(start_byte, line.len(), SemanticTokenKind::Comment, 0);
        break;
      }

      if scalar == '/' && characters.get(index + 1).map(|entry| entry.1) == Some('*') {
        let mut end_index = index + 2;
        let mut closed = false;
        while end_index < characters.len() {
          if characters[end_index].1 == '*'
            && characters.get(end_index + 1).map(|entry| entry.1) == Some('/')
          {
            end_index += 2;
            closed = true;
            break;
          }
          end_index += 1;
        }
        let end_byte = if end_index < characters.len() {
          characters[end_index].0
        } else {
          line.len()
        };
        push_token(start_byte, end_byte, SemanticTokenKind::Comment, 0);
        index = end_index;
        in_block_comment = !closed;
        continue;
      }

      if scalar == '"' || scalar == '\'' {
        let delimiter = scalar;
        let mut end_index = index + 1;
        let mut escaped = false;
        while end_index < characters.len() {
          let current = characters[end_index].1;
          if escaped {
            escaped = false;
          } else if current == '\\' {
            escaped = true;
          } else if current == delimiter {
            end_index += 1;
            break;
          }
          end_index += 1;
        }
        let end_byte = if end_index < characters.len() {
          characters[end_index].0
        } else {
          line.len()
        };
        push_token(start_byte, end_byte, SemanticTokenKind::String, 0);
        index = end_index;
        continue;
      }

      if scalar == '$' {
        let mut end_index = index + 1;
        while end_index < characters.len() {
          let current = characters[end_index].1;
          if current.is_alphanumeric() || current == '_' || current == '-' {
            end_index += 1;
          } else {
            break;
          }
        }
        if end_index > index + 1 {
          let end_byte = if end_index < characters.len() {
            characters[end_index].0
          } else {
            line.len()
          };
          let start_column = line[..start_byte].encode_utf16().count() as u32;
          let is_declaration = symbols.iter().any(|symbol| {
            symbol.kind == SymbolKind::Variable
              && symbol.name == line[start_byte + 1..end_byte]
              && symbol.line == line_number as u32
              && symbol.col.saturating_sub(1) == start_column
          });
          let modifiers = if is_declaration {
            SEMANTIC_MODIFIER_DECLARATION | SEMANTIC_MODIFIER_DEFINITION
          } else {
            0
          };
          push_token(start_byte, end_byte, SemanticTokenKind::Variable, modifiers);
          index = end_index;
          continue;
        }
      }

      if scalar == '@' {
        let mut end_index = index + 1;
        while end_index < characters.len() {
          let current = characters[end_index].1;
          if current.is_alphanumeric() || current == '_' || current == '-' {
            end_index += 1;
          } else {
            break;
          }
        }
        if end_index > index + 1 {
          let end_byte = if end_index < characters.len() {
            characters[end_index].0
          } else {
            line.len()
          };
          push_token(start_byte, end_byte, SemanticTokenKind::Keyword, 0);
          index = end_index;
          continue;
        }
      }

      let is_numeric_start = scalar.is_ascii_digit()
        || (scalar == '.'
          && characters
            .get(index + 1)
            .is_some_and(|entry| entry.1.is_ascii_digit()));
      if is_numeric_start {
        let mut end_index = index + 1;
        while end_index < characters.len() {
          let current = characters[end_index].1;
          let previous = characters[end_index - 1].1;
          let numeric = current.is_ascii_digit()
            || current == '.'
            || current.is_ascii_alphabetic()
            || current == '%'
            || (matches!(current, '+' | '-') && matches!(previous, 'e' | 'E'));
          if numeric {
            end_index += 1;
          } else {
            break;
          }
        }
        let end_byte = if end_index < characters.len() {
          characters[end_index].0
        } else {
          line.len()
        };
        push_token(start_byte, end_byte, SemanticTokenKind::Number, 0);
        index = end_index;
        continue;
      }

      if matches!(scalar, '.' | '#' | '%') {
        let next_is_identifier = characters
          .get(index + 1)
          .is_some_and(|entry| entry.1.is_alphanumeric() || entry.1 == '_' || entry.1 == '-');
        let previous_is_identifier = index > 0
          && (characters[index - 1].1.is_alphanumeric()
            || matches!(characters[index - 1].1, '_' | '-'));
        if next_is_identifier && !previous_is_identifier {
          let mut end_index = index + 2;
          while end_index < characters.len() {
            let current = characters[end_index].1;
            if current.is_alphanumeric() || current == '_' || current == '-' {
              end_index += 1;
            } else {
              break;
            }
          }
          let end_byte = if end_index < characters.len() {
            characters[end_index].0
          } else {
            line.len()
          };
          push_token(start_byte, end_byte, SemanticTokenKind::Class, 0);
          index = end_index;
          continue;
        }
      }

      let starts_negative_number = scalar == '-'
        && characters
          .get(index + 1)
          .is_some_and(|entry| entry.1.is_ascii_digit());
      let is_identifier_start =
        scalar.is_alphabetic() || scalar == '_' || (scalar == '-' && !starts_negative_number);
      if is_identifier_start {
        let mut end_index = index + 1;
        while end_index < characters.len() {
          let current = characters[end_index].1;
          if current.is_alphanumeric() || current == '_' || current == '-' {
            end_index += 1;
          } else {
            break;
          }
        }
        let end_byte = if end_index < characters.len() {
          characters[end_index].0
        } else {
          line.len()
        };

        let before = line[..start_byte].trim_end();
        let after = line[end_byte..].trim_start();
        let start_column = line[..start_byte].encode_utf16().count() as u32;
        let declaration_prefix = before.rsplit(['{', ';', '}']).next().unwrap_or(before);
        let is_property =
          declaration_prefix.chars().all(char::is_whitespace) && after.starts_with(':');
        let is_function = after.starts_with('(');
        let is_url_function = line[start_byte..end_byte].eq_ignore_ascii_case("url") && is_function;
        if is_url_function {
          pending_url_function = true;
        }
        let is_include = before.ends_with("@include");
        let is_declaration = symbols.iter().any(|symbol| {
          symbol.name == line[start_byte..end_byte]
            && symbol.line == line_number as u32
            && symbol.col == start_column
            && matches!(symbol.kind, SymbolKind::Function | SymbolKind::Mixin)
        });
        let is_boolean = matches!(&line[start_byte..end_byte], "true" | "false" | "null");

        let (token_type, modifiers) = if is_property {
          (SemanticTokenKind::Property, 0)
        } else if is_function || is_include || is_declaration {
          let kind = if is_declaration || is_include {
            SemanticTokenKind::Method
          } else {
            SemanticTokenKind::Function
          };
          let modifiers = if is_declaration {
            SEMANTIC_MODIFIER_DECLARATION | SEMANTIC_MODIFIER_DEFINITION
          } else {
            0
          };
          (kind, modifiers)
        } else if is_boolean {
          (SemanticTokenKind::Keyword, 0)
        } else {
          (SemanticTokenKind::Type, 0)
        };
        push_token(start_byte, end_byte, token_type, modifiers);
        index = end_index;
        continue;
      }

      if scalar == '(' {
        if pending_url_function {
          url_parenthesis_depth = 1;
          pending_url_function = false;
        } else if url_parenthesis_depth > 0 {
          url_parenthesis_depth += 1;
        }
      } else if scalar == ')' && url_parenthesis_depth > 0 {
        url_parenthesis_depth -= 1;
      }

      if matches!(
        scalar,
        '&'
          | '{'
          | '}'
          | ':'
          | ';'
          | ','
          | '('
          | ')'
          | '['
          | ']'
          | '+'
          | '-'
          | '*'
          | '/'
          | '%'
          | '>'
          | '<'
          | '='
          | '!'
          | '|'
          | '~'
      ) {
        let end_byte = characters
          .get(index + 1)
          .map(|entry| entry.0)
          .unwrap_or(line.len());
        push_token(start_byte, end_byte, SemanticTokenKind::Operator, 0);
      }

      index += 1;
    }
  }

  tokens.sort_by_key(|token| (token.line, token.start));
  tokens
}

/// Return a document line using LSP's zero-based line index.
///
/// Unlike `str::lines`, this also represents the empty final line after a
/// trailing newline. CRLF terminators are excluded from the returned text.
pub fn line_text_at(source: &str, line: u32) -> Option<&str> {
  let raw_line = source.split('\n').nth(line as usize)?;
  let raw_line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
  if line == 0 {
    Some(raw_line.strip_prefix('\u{feff}').unwrap_or(raw_line))
  } else {
    Some(raw_line)
  }
}

/// Convert an LSP UTF-16 code-unit column into a UTF-8 byte offset.
/// Positions inside a surrogate pair are clamped to the beginning of that scalar.
pub fn utf16_column_to_byte_index(line: &str, character: u32) -> usize {
  let target = character as usize;
  let mut units = 0usize;
  for (byte, scalar) in line.char_indices() {
    if units >= target {
      return byte;
    }
    let next = units + scalar.len_utf16();
    if target < next {
      return byte;
    }
    units = next;
  }
  line.len()
}

/// Convert a UTF-8 byte offset at a character boundary into an LSP UTF-16 column.
pub fn utf16_column_at_byte(line: &str, byte: usize) -> u32 {
  let safe_byte = (0..=byte.min(line.len()))
    .rev()
    .find(|&index| line.is_char_boundary(index))
    .unwrap_or(0);
  line[..safe_byte]
    .encode_utf16()
    .count()
    .min(u32::MAX as usize) as u32
}

/// Find a word at a zero-based LSP position; returned columns use UTF-16 code units.
pub fn word_at(source: &str, line: u32, character: u32) -> Option<(String, u32, u32)> {
  let line_text = line_text_at(source, line)?;
  let cursor = utf16_column_to_byte_index(line_text, character);
  let is_word = |scalar: char| scalar.is_alphanumeric() || scalar == '_' || scalar == '-';
  let mut start = cursor;
  while start > 0 {
    let (byte, scalar) = line_text[..start].char_indices().next_back()?;
    if is_word(scalar) {
      start = byte;
    } else {
      break;
    }
  }
  if start > 0 && line_text.as_bytes()[start - 1] == 36 {
    start -= 1;
  }
  let mut end = cursor;
  for (offset, scalar) in line_text[cursor..].char_indices() {
    if !is_word(scalar) {
      break;
    }
    end = cursor + offset + scalar.len_utf8();
  }
  if start >= end {
    return None;
  }
  Some((
    line_text[start..end].to_string(),
    utf16_column_at_byte(line_text, start),
    utf16_column_at_byte(line_text, end),
  ))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn indexes_vcss_symbols() {
    let src = "// comment $fake: red\n\
                   $accent: #e63946 !default;\n\
                   $big: $accent;\n\
                   \n\
                   @mixin card($pad: 16px) {\n\
                     padding: $pad;\n\
                   }\n\
                   @function double($n) {\n\
                     @return $n * 2;\n\
                   }\n\
                   .card { color: $accent; }\n\
                   @media (min-width: 100px) {\n\
                     .a { color: red; }\n\
                   }\n";
    let idx = analyze(src);
    let vars: Vec<_> = idx
      .symbols
      .iter()
      .filter(|s| s.kind == SymbolKind::Variable)
      .collect();
    assert_eq!(vars.len(), 2, "got {vars:?}");
    assert_eq!(vars[0].name, "accent");
    assert_eq!(vars[0].detail, "$accent: #e63946 !default");
    assert!(
      idx
        .symbols
        .iter()
        .any(|s| s.name == "card" && s.kind == SymbolKind::Mixin)
    );
    assert!(
      idx
        .symbols
        .iter()
        .any(|s| s.name == "double" && s.kind == SymbolKind::Function)
    );
    assert!(idx.doc_symbols.iter().any(|d| d["name"] == "media"));
    assert!(idx.doc_symbols.iter().any(|d| d["name"] == ".card"));
  }

  #[test]
  fn indexes_bass_symbols() {
    let src = "$c: red\n@mixin m($x)\n  color: $x\n.a\n  color: $c\n";
    let idx = analyze(src);
    assert!(
      idx
        .symbols
        .iter()
        .any(|s| s.name == "c" && s.kind == SymbolKind::Variable)
    );
    assert!(
      idx
        .symbols
        .iter()
        .any(|s| s.name == "m" && s.kind == SymbolKind::Mixin)
    );
    assert!(idx.doc_symbols.iter().any(|d| d["name"] == ".a"));
    assert!(idx.doc_symbols.iter().any(|d| d["name"] == "m"));
  }

  #[test]
  fn block_comments_blank_out() {
    let src = "/* $hidden: red */\n$real: blue;\n";
    let idx = analyze(src);
    assert_eq!(idx.symbols.len(), 1);
    assert_eq!(idx.symbols[0].name, "real");
  }

  #[test]
  fn braces_inside_strings_do_not_confuse() {
    let src = "$a: \"{\";\n.x { content: $a; }\n";
    let idx = analyze(src);
    assert_eq!(idx.symbols.len(), 1);
    assert!(idx.doc_symbols.iter().any(|d| d["name"] == ".x"));
  }

  #[test]
  fn nested_doc_symbols_vcss() {
    let src = ".outer {\n  .inner { color: red; }\n}\n";
    let idx = analyze(src);
    assert_eq!(idx.doc_symbols.len(), 1, "roots: {:?}", idx.doc_symbols);
    let kids = idx.doc_symbols[0]["children"].as_array().unwrap();
    assert_eq!(kids.len(), 1);
    assert_eq!(kids[0]["name"], ".inner");
  }

  #[test]
  fn nested_doc_symbols_bass() {
    let src = ".a\n  .b\n    color: red\n  .c\n    color: blue\n";
    let idx = analyze(src);
    assert_eq!(idx.doc_symbols.len(), 1, "roots: {:?}", idx.doc_symbols);
    let kids = idx.doc_symbols[0]["children"].as_array().unwrap();
    assert_eq!(kids.len(), 2);
    assert_eq!(kids[0]["name"], ".b");
    assert_eq!(kids[1]["name"], ".c");
  }

  #[test]
  fn pseudo_class_is_not_decl() {
    let src = ".card:hover { color: red; }\n.card:active {\n  color: blue;\n}\n";
    let idx = analyze(src);
    assert!(idx.doc_symbols.iter().any(|d| d["name"] == ".card:hover"));
    assert!(idx.doc_symbols.iter().any(|d| d["name"] == ".card:active"));
  }

  #[test]
  fn word_at_includes_dollar() {
    let src = "color: $accent;\n";
    let (w, s, e) = word_at(src, 0, 10).unwrap();
    assert_eq!(w, "$accent");
    assert_eq!(s, 7);
    assert_eq!(e, 14);
  }

  #[test]
  fn word_at_uses_utf16_columns_after_non_bmp_characters() {
    let src = "😀 $accent;\n";
    let (word, start, end) = word_at(src, 0, 5).unwrap();
    assert_eq!(word, "$accent");
    assert_eq!(start, 3);
    assert_eq!(end, 10);
  }

  #[test]
  fn utf16_position_conversion_never_slices_inside_a_scalar() {
    let line = "a😀বাংলা";
    assert_eq!(utf16_column_to_byte_index(line, 0), 0);
    assert_eq!(utf16_column_to_byte_index(line, 1), 1);
    assert_eq!(utf16_column_to_byte_index(line, 2), 1);
    assert_eq!(utf16_column_to_byte_index(line, 3), 5);
    assert_eq!(utf16_column_at_byte(line, 5), 3);
  }

  #[test]
  fn code_view_masks_non_bmp_strings_without_shifting_utf16_columns() {
    let source_line = ".card { content: \"😀\"; color: red; }";
    let code = code_view(&format!("{source_line}\n"));
    assert_eq!(
      code[0].encode_utf16().count(),
      source_line.encode_utf16().count()
    );
  }

  #[test]
  fn document_symbol_selector_ranges_use_utf16_columns() {
    let source_line = ".card { content: \"😀\"; color: red; }";
    let idx = analyze(&format!("{source_line}\n"));
    let selector = idx
      .doc_symbols
      .iter()
      .find(|node| node["name"] == ".card")
      .unwrap();
    assert_eq!(selector["selectionRange"]["start"]["character"], 0);
    assert_eq!(selector["selectionRange"]["end"]["character"], 5);
    assert_eq!(
      selector["range"]["end"]["character"],
      source_line.encode_utf16().count() as u64
    );
  }

  #[test]
  fn line_text_at_ignores_a_leading_utf8_bom() {
    assert_eq!(
      line_text_at("\u{feff}😀 $accent;\n", 0),
      Some("😀 $accent;")
    );
  }

  #[test]
  fn line_text_at_preserves_the_empty_line_after_a_trailing_newline() {
    assert_eq!(line_text_at("one\r\ntwo\r\n", 0), Some("one"));
    assert_eq!(line_text_at("one\r\ntwo\r\n", 1), Some("two"));
    assert_eq!(line_text_at("one\r\ntwo\r\n", 2), Some(""));
  }
  #[test]
  fn collect_occurrences_finds_variables_and_callable_references() {
    let source = "$accent: red;\n@mixin card($pad) {\n  padding: $pad;\n}\n@function double($n) {\n  @return $n * 2;\n}\n.a {\n  color: $accent;\n  @include card(4px);\n  width: double(2);\n}\n";
    let occurrences = collect_occurrences(source);

    let accent: Vec<_> = occurrences
      .iter()
      .filter(|occurrence| occurrence.name == "$accent")
      .collect();
    assert_eq!(accent.len(), 2, "{accent:?}");
    assert!(accent.iter().any(|occurrence| occurrence.is_declaration));
    assert!(accent.iter().any(|occurrence| !occurrence.is_declaration));

    let card: Vec<_> = occurrences
      .iter()
      .filter(|occurrence| occurrence.name == "card")
      .collect();
    assert_eq!(card.len(), 2, "{card:?}");
    assert!(card.iter().any(|occurrence| occurrence.is_declaration));
    assert!(card.iter().any(|occurrence| !occurrence.is_declaration));

    let double: Vec<_> = occurrences
      .iter()
      .filter(|occurrence| occurrence.name == "double")
      .collect();
    assert_eq!(double.len(), 2, "{double:?}");
    assert!(double.iter().any(|occurrence| occurrence.is_declaration));
    assert!(double.iter().any(|occurrence| !occurrence.is_declaration));
  }

  #[test]
  fn collect_occurrences_ignores_comments_and_string_contents() {
    let source = "// $hidden: red; ghost(1)\n$visible: \"ghost($hidden)\";\n.a {\n  // $commented\n  content: \"ghost($visible)\";\n  color: $visible;\n}\n";
    let occurrences = collect_occurrences(source);

    assert!(occurrences.iter().any(|item| item.name == "$visible"));
    assert!(!occurrences.iter().any(|item| item.name == "$hidden"));
    assert!(!occurrences.iter().any(|item| item.name == "ghost"));
    assert_eq!(
      occurrences
        .iter()
        .filter(|item| item.name == "$visible")
        .count(),
      2
    );
  }

  #[test]
  fn collect_occurrences_preserves_utf16_columns_after_non_bmp_text() {
    let source = ".a { content: \"😀\"; color: $accent; }\n";
    let occurrences = collect_occurrences(source);
    let accent = occurrences
      .iter()
      .find(|item| item.name == "$accent")
      .unwrap();
    assert_eq!(accent.start, 27);
    assert_eq!(accent.end, 34);
  }

  #[test]
  fn collect_occurrences_supports_indented_vass_and_external_declarations() {
    let source = ".a\n  color: $external\n  @include shared\n";
    let occurrences = collect_occurrences(source);
    let variable = occurrences
      .iter()
      .find(|item| item.name == "$external")
      .unwrap();
    let mixin = occurrences
      .iter()
      .find(|item| item.name == "shared")
      .unwrap();

    assert_eq!(variable.kind, IdentifierKind::Variable);
    assert!(!variable.is_declaration);
    assert_eq!(mixin.kind, IdentifierKind::Callable);
    assert!(!mixin.is_declaration);
  }
  #[test]
  fn semantic_tokens_classify_vcss_variables_properties_functions_and_selectors() {
    let source = "$accent: #fff;\n.button {\n  color: $accent;\n  width: calc(100% - 2px);\n}\n";
    let tokens = semantic_tokens(source);

    assert!(tokens.iter().any(|token| {
      token.token_type == SemanticTokenKind::Variable
        && token.modifiers & SEMANTIC_MODIFIER_DECLARATION != 0
    }));
    assert!(
      tokens
        .iter()
        .any(|token| token.token_type == SemanticTokenKind::Class)
    );
    assert!(
      tokens
        .iter()
        .any(|token| token.token_type == SemanticTokenKind::Property)
    );
    assert!(
      tokens
        .iter()
        .any(|token| token.token_type == SemanticTokenKind::Function)
    );
    assert!(
      tokens
        .iter()
        .any(|token| token.token_type == SemanticTokenKind::Number)
    );
    assert!(
      tokens
        .iter()
        .any(|token| token.token_type == SemanticTokenKind::Operator)
    );
  }

  #[test]
  fn semantic_tokens_preserve_comments_and_strings_without_fake_identifiers() {
    let source = "$real: red;\n.a {\n  // $commented ghost(1)\n  content: \"$stringVar fake()\";\n  color: $real;\n}\n";
    let tokens = semantic_tokens(source);

    assert!(
      tokens
        .iter()
        .any(|token| token.token_type == SemanticTokenKind::Comment)
    );
    assert!(
      tokens
        .iter()
        .any(|token| token.token_type == SemanticTokenKind::String)
    );
    assert_eq!(
      tokens
        .iter()
        .filter(|token| token.token_type == SemanticTokenKind::Variable)
        .count(),
      2
    );
    assert_eq!(
      tokens
        .iter()
        .filter(|token| token.token_type == SemanticTokenKind::Function)
        .count(),
      0
    );
  }

  #[test]
  fn semantic_tokens_support_indented_vass_and_at_rules() {
    let source = "$tone: red\n.card\n  @include surface($tone)\n  color: $tone\n";
    let tokens = semantic_tokens(source);

    assert!(
      tokens
        .iter()
        .any(|token| token.token_type == SemanticTokenKind::Keyword)
    );
    assert!(
      tokens
        .iter()
        .any(|token| token.token_type == SemanticTokenKind::Method)
    );
    assert!(
      tokens
        .iter()
        .any(|token| token.token_type == SemanticTokenKind::Property)
    );
    assert!(
      tokens
        .iter()
        .any(|token| token.token_type == SemanticTokenKind::Variable)
    );
    assert!(
      tokens
        .iter()
        .any(|token| token.token_type == SemanticTokenKind::Class)
    );
  }

  #[test]
  fn semantic_tokens_classify_parenthesis_free_mixin_definitions_and_includes() {
    let source =
      "@mixin surface\n  color: red\n.card\n  @include surface\n  @include surface($tone)\n";
    let tokens = semantic_tokens(source);
    let methods = tokens
      .iter()
      .filter(|token| token.token_type == SemanticTokenKind::Method)
      .collect::<Vec<_>>();

    assert_eq!(methods.len(), 3);
    assert_eq!(methods[0].line, 0);
    assert_eq!(
      methods[0].modifiers,
      SEMANTIC_MODIFIER_DECLARATION | SEMANTIC_MODIFIER_DEFINITION
    );
    assert_eq!(methods[1].line, 3);
    assert_eq!(methods[1].modifiers, 0);
    assert_eq!(methods[2].line, 4);
    assert_eq!(methods[2].modifiers, 0);
  }

  #[test]
  fn semantic_tokens_classify_inline_declarations_and_placeholder_selectors() {
    let source = ".card{background:url(https://example.test/a.png);color:red;width:calc(100% - 2px);}\n%btn{padding:4px;}\n";
    let tokens = semantic_tokens(source);
    let properties = tokens
      .iter()
      .filter(|token| token.token_type == SemanticTokenKind::Property)
      .collect::<Vec<_>>();

    assert_eq!(properties.len(), 4);
    assert_eq!(properties[0].line, 0);
    assert_eq!(properties[1].line, 0);
    assert_eq!(properties[2].line, 0);
    assert_eq!(properties[3].line, 1);
    assert!(
      !tokens
        .iter()
        .any(|token| token.token_type == SemanticTokenKind::Comment)
    );

    let placeholder = tokens
      .iter()
      .find(|token| token.line == 1 && token.start == 0)
      .unwrap();
    assert_eq!(placeholder.token_type, SemanticTokenKind::Class);
    assert_eq!(placeholder.length, 4);
  }

  #[test]
  fn semantic_tokens_use_utf16_positions_after_non_bmp_text() {
    let source = ".a { content: \"😀\"; color: $accent; }\n";
    let tokens = semantic_tokens(source);
    let accent = tokens
      .iter()
      .find(|token| token.token_type == SemanticTokenKind::Variable && token.modifiers == 0)
      .unwrap();
    assert_eq!(accent.start, 27);
    assert_eq!(accent.length, 7);
  }

  #[test]
  fn semantic_tokens_split_negative_css_numbers_from_operators() {
    let tokens = semantic_tokens(".a {\n  margin: -2px 1.5rem;\n}\n");
    assert!(
      tokens
        .iter()
        .any(|token| { token.token_type == SemanticTokenKind::Operator && token.length == 1 })
    );
    assert_eq!(
      tokens
        .iter()
        .filter(|token| token.token_type == SemanticTokenKind::Number)
        .count(),
      2
    );
  }

  #[test]
  fn semantic_tokens_keep_multiline_block_comment_state() {
    let source = ".a {\n  /* comment starts\n     $fake: red;\n  */\n  color: $real;\n}\n";
    let tokens = semantic_tokens(source);
    assert!(
      tokens
        .iter()
        .any(|token| { token.token_type == SemanticTokenKind::Comment && token.line == 2 })
    );
    assert_eq!(
      tokens
        .iter()
        .filter(|token| token.token_type == SemanticTokenKind::Variable)
        .count(),
      1
    );
  }
  #[test]
  fn extracts_module_dependencies_and_namespace_options_from_ast() {
    let source = r#"
@use "tokens" as palette;
@use "helpers" as *;
@forward "base" as core-* show mixin-a, $tone hide $secret;
"#;
    let modules = module_uses(source, Syntax::Braces);
    assert_eq!(modules.len(), 3, "{modules:?}");
    assert_eq!(modules[0].url, "tokens");
    assert_eq!(modules[0].namespace.as_deref(), Some("palette"));
    assert!(!modules[0].is_forward);
    assert_eq!(modules[1].url, "helpers");
    assert_eq!(modules[1].namespace.as_deref(), Some(""));
    assert_eq!(modules[2].url, "base");
    assert!(modules[2].is_forward);
    assert_eq!(modules[2].prefix.as_deref(), Some("core-"));
    assert!(modules[2].show.iter().any(|item| item == "mixin-a"));
    assert!(modules[2].hide.iter().any(|item| item == "$secret"));
  }

  #[test]
  fn module_dependency_parser_handles_indented_vass_syntax() {
    let source = "@use \"tokens\" as palette\n.a\n  color: palette.$tone\n";
    let modules = module_uses(source, Syntax::Indented);
    assert_eq!(modules.len(), 1, "{modules:?}");
    assert_eq!(modules[0].url, "tokens");
    assert_eq!(modules[0].namespace.as_deref(), Some("palette"));
  }

  #[test]
  fn resolves_nested_variable_shadowing_by_binding_identity() {
    let source = "$tone: red;\n.outer {\n  $tone: blue;\n  color: $tone;\n  .inner {\n    $tone: green;\n    color: $tone;\n  }\n  border-color: $tone;\n}\n.other { color: $tone; }\n";
    let occurrences = resolve_occurrences(source, Syntax::Braces);
    let symbol_at = |line: u32| {
      occurrences
        .iter()
        .find(|item| item.occurrence.line == line && item.occurrence.name == "$tone")
        .and_then(|item| item.symbol.clone())
        .unwrap_or_else(|| panic!("unresolved $tone at line {line}: {occurrences:?}"))
    };

    let global = symbol_at(0);
    let outer = symbol_at(2);
    let outer_use = symbol_at(3);
    let inner = symbol_at(5);
    let inner_use = symbol_at(6);
    let outer_after_inner = symbol_at(8);
    let outside = symbol_at(10);

    assert_ne!(global.id, outer.id);
    // Nested style-rule assignment updates the nearest non-global local binding.
    assert_eq!(outer.id, inner.id);
    assert_eq!(outer.id, outer_use.id);
    assert_eq!(outer.id, outer_after_inner.id);
    assert_eq!(inner.id, inner_use.id);
    assert_eq!(global.id, outside.id);
  }

  #[test]
  fn resolves_indented_vass_shadowing_without_cross_scope_collisions() {
    let source = "$tone: red\n.outer\n  $tone: blue\n  color: $tone\n.other\n  color: $tone\n";
    let occurrences = resolve_occurrences(source, Syntax::Indented);
    let symbol_at = |line: u32| {
      occurrences
        .iter()
        .find(|item| item.occurrence.line == line && item.occurrence.name == "$tone")
        .and_then(|item| item.symbol.clone())
        .unwrap_or_else(|| panic!("unresolved $tone at line {line}: {occurrences:?}"))
    };

    let global = symbol_at(0);
    let local = symbol_at(2);
    let local_use = symbol_at(3);
    let outside_use = symbol_at(5);
    assert_ne!(global.id, local.id);
    assert_eq!(local.id, local_use.id);
    assert_eq!(global.id, outside_use.id);
  }

  #[test]
  fn resolves_function_parameters_separately_from_outer_variables() {
    let source = "$x: 1;\n@function scale($x) {\n  @return $x * 2;\n}\n.a { width: scale($x); }\n";
    let occurrences = resolve_occurrences(source, Syntax::Braces);
    let symbol_at = |line: u32, occurrence_index: usize| {
      occurrences
        .iter()
        .filter(|item| item.occurrence.line == line && item.occurrence.name == "$x")
        .nth(occurrence_index)
        .and_then(|item| item.symbol.clone())
        .unwrap_or_else(|| panic!("unresolved $x on line {line}: {occurrences:?}"))
    };

    let global_declaration = symbol_at(0, 0);
    let parameter = symbol_at(1, 0);
    let parameter_use = symbol_at(2, 0);
    let call_argument = symbol_at(4, 0);
    assert_ne!(global_declaration.id, parameter.id);
    assert_eq!(parameter.id, parameter_use.id);
    assert_eq!(global_declaration.id, call_argument.id);
  }
}
