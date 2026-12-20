//! The LSP server: state, dispatch loop and all request/notification
//! handlers. Transport-agnostic — I/O is passed in as reader/writer.

use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufWriter, Write};
use std::path::PathBuf;

use serde_json::{Value, json};

use crate::analysis::{self, Index};
use crate::completion;
use crate::diag;
use crate::format;
use crate::rpc;


/// Build a JSON-RPC LSP range using zero-based UTF-16 positions.
fn lsp_range(start_line: u32, start_character: u32, end_line: u32, end_character: u32) -> Value {
  json!({
    "start": { "line": start_line, "character": start_character },
    "end": { "line": end_line, "character": end_character }
  })
}

/// Find every exact occurrence of a VASS identifier in a document.
fn identifier_ranges(source: &str, identifier: &str) -> Vec<Value> {
  let mut ranges = Vec::new();
  let mut seen = HashSet::new();
  let line_count = source.split('\n').count();

  for line in 0..line_count {
    let mut character = 0u32;
    let line_text = analysis::line_text_at(source, line as u32).unwrap_or("");
    for scalar in line_text.chars() {
      if let Some((word, start, end)) =
        analysis::word_at(source, line as u32, character)
        && word == identifier
        && seen.insert((line as u32, start, end))
      {
        ranges.push(lsp_range(line as u32, start, line as u32, end));
      }
      character += scalar.len_utf16() as u32;
    }
  }

  ranges.sort_by_key(|range| {
    (
      range["start"]["line"].as_u64().unwrap_or(0),
      range["start"]["character"].as_u64().unwrap_or(0),
    )
  });
  ranges
}

/// Return the local declaration position for a supported VASS symbol.
fn declaration_position(source: &str, identifier: &str) -> Option<(u32, u32)> {
  let index = analysis::analyze(source);
  if let Some(name) = identifier.strip_prefix('
/// Handles LF, CRLF, lone CR, and non-BMP characters.
fn document_end_position(text: &str) -> (u32, u32) {
  let bytes = text.as_bytes();
  let mut line = 0usize;
  let mut line_start = 0usize;
  let mut index = 0usize;
  while index < bytes.len() {
    match bytes[index] {
      b'\r' => {
        line += 1;
        if bytes.get(index + 1) == Some(&b'\n') {
          index += 1;
        }
        line_start = index + 1;
      }
      b'\n' => {
        line += 1;
        line_start = index + 1;
      }
      _ => {}
    }
    index += 1;
  }
  let last_line = &text[line_start..];
  (
    line.min(u32::MAX as usize) as u32,
    last_line.encode_utf16().count().min(u32::MAX as usize) as u32,
  )
}
/// Convert a file URI into a native filesystem path.
pub fn uri_to_path(uri: &str) -> Option<PathBuf> {
  let rest = uri.strip_prefix("file://")?;
  let (authority, uri_path) = if rest.starts_with('/') {
    ("", rest)
  } else {
    let separator = rest.find('/')?;
    let (authority, _) = rest.split_at(separator);
    (authority, &rest[separator..])
  };
  let decoded = percent_decode(uri_path);

  if !authority.is_empty() && !authority.eq_ignore_ascii_case("localhost") {
    #[cfg(windows)]
    {
      let share = decoded.trim_start_matches('/').replace('/', "\\");
      return Some(PathBuf::from(format!("\\\\{authority}\\{share}")));
    }
    #[cfg(not(windows))]
    {
      let share = decoded.trim_start_matches('/');
      return Some(PathBuf::from(format!("//{authority}/{share}")));
    }
  }

  #[cfg(windows)]
  let decoded = {
    let bytes = decoded.as_bytes();
    if bytes.len() >= 3 && bytes[0] == b'/' && bytes[1].is_ascii_alphabetic() && bytes[2] == b':' {
      decoded[1..].to_string()
    } else {
      decoded
    }
  };

  Some(PathBuf::from(decoded))
}

/// Percent-decode a URI path component (UTF-8, lossy on bad escapes)
fn percent_decode(s: &str) -> String {
  let b = s.as_bytes();
  let mut out = Vec::with_capacity(b.len());
  let mut i = 0;
  while i < b.len() {
    if b[i] == b'%' && i + 2 < b.len() {
      let hex = std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or("");
      if let Ok(v) = u8::from_str_radix(hex, 16) {
        out.push(v);
        i += 3;
        continue;
      }
    }
    out.push(b[i]);
    i += 1;
  }
  String::from_utf8_lossy(&out).into_owned()
}

struct Document {
  text: String,
  _version: Option<i64>,
}

/// The VASS language server.
pub struct Server {
  documents: HashMap<String, Document>,
  initialized: bool,
  shutdown_requested: bool,
}

impl Default for Server {
  fn default() -> Self {
    Self::new()
  }
}

impl Server {
  /// Create a new server instance
  pub fn new() -> Self {
    Self {
      documents: HashMap::new(),
      initialized: false,
      shutdown_requested: false,
    }
  }

  /// Run the request loop until `exit`. Returns the process exit code:
  /// 0 after a proper `shutdown` + `exit`, 1 otherwise.
  pub fn run(&mut self, input: &mut dyn BufRead, output: &mut dyn Write) -> i32 {
    loop {
      let raw = match rpc::read_message(input) {
        Ok(Some(m)) => m,
        Ok(None) => return if self.shutdown_requested { 0 } else { 1 },
        Err(e) => {
          tracing::error!("read error: {e}");
          return 1;
        }
      };
      let msg: Value = match serde_json::from_str(&raw) {
        Ok(v) => v,
        Err(e) => {
          tracing::error!("malformed message: {e}");
          continue;
        }
      };
      match self.handle(&msg, output) {
        Ok(Flow::Continue) => {}
        Ok(Flow::Exit(code)) => return code,
        Err(e) => {
          tracing::error!("handler error: {e}");
        }
      }
    }
  }

  /// Handle one incoming message; public for tests.
  pub fn handle(&mut self, msg: &Value, output: &mut dyn Write) -> std::io::Result<Flow> {
    let method = msg["method"].as_str().unwrap_or("");
    let has_id = msg.get("id").is_some_and(|v| !v.is_null());

    if has_id {
      let id = msg["id"].clone();
      if !self.initialized && method != "initialize" {
        let resp = rpc::response_err(
          id,
          rpc::codes::SERVER_NOT_INITIALIZED,
          "server not initialized",
        );
        return rpc::write_message(output, &resp).map(|_| Flow::Continue);
      }
      let result = self.handle_request(method, &msg["params"]);
      let resp = match result {
        Ok(v) => rpc::response_ok(id, v),
        Err((code, message)) => rpc::response_err(id, code, &message),
      };
      rpc::write_message(output, &resp)?;
      if method == "shutdown" {
        self.shutdown_requested = true;
      }
      return Ok(Flow::Continue);
    }

    // notifications
    match method {
      "initialize" => {} // not allowed as notification; ignore
      "initialized" => self.initialized = true,
      "exit" => {
        return Ok(Flow::Exit(if self.shutdown_requested { 0 } else { 1 }));
      }
      "textDocument/didOpen" => self.did_open(&msg["params"], output)?,
      "textDocument/didChange" => self.did_change(&msg["params"], output)?,
      "textDocument/didClose" => self.did_close(&msg["params"], output)?,
      "textDocument/didSave" => {}
      m if m.starts_with("$/") => {}
      _ => {}
    }
    Ok(Flow::Continue)
  }

  fn handle_request(&mut self, method: &str, params: &Value) -> Result<Value, (i64, String)> {
    match method {
      "initialize" => Ok(self.initialize()),
      "shutdown" => Ok(Value::Null),
      "textDocument/completion" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        let line = params["position"]["line"].as_u64().unwrap_or(0) as u32;
        let character = params["position"]["character"].as_u64().unwrap_or(0) as u32;
        let Some(doc) = self.documents.get(uri) else {
          return Ok(Value::Null);
        };
        let index = analysis::analyze(&doc.text);
        let items = completion::completions(&index, &doc.text, line, character);
        Ok(json!({ "isIncomplete": false, "items": items }))
      }
      "textDocument/hover" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        let line = params["position"]["line"].as_u64().unwrap_or(0) as u32;
        let character = params["position"]["character"].as_u64().unwrap_or(0) as u32;
        let Some(doc) = self.documents.get(uri) else {
          return Ok(Value::Null);
        };
        let index = analysis::analyze(&doc.text);
        Ok(completion::hover(&index, &doc.text, line, character).unwrap_or(Value::Null))
      }
      "textDocument/definition" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        let line = params["position"]["line"].as_u64().unwrap_or(0) as u32;
        let character = params["position"]["character"].as_u64().unwrap_or(0) as u32;
        Ok(self.definition(uri, line, character))
      }
      "textDocument/references" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        let line = params["position"]["line"].as_u64().unwrap_or(0) as u32;
        let character = params["position"]["character"].as_u64().unwrap_or(0) as u32;
        let Some(document) = self.documents.get(uri) else {
          return Ok(Value::Null);
        };
        let Some((identifier, _, _)) = analysis::word_at(&document.text, line, character) else {
          return Ok(Value::Array(Vec::new()));
        };
        if !self.documents.values().any(|open| declares_identifier(&open.text, &identifier)) {
          return Ok(Value::Array(Vec::new()));
        }
        let include_declaration = params["context"]["includeDeclaration"]
          .as_bool()
          .unwrap_or(false);
        let mut locations = Vec::new();
        for (document_uri, open) in &self.documents {
          let declaration = declaration_position(&open.text, &identifier);
          for range in identifier_ranges(&open.text, &identifier) {
            let start = (
              range["start"]["line"].as_u64().unwrap_or(0) as u32,
              range["start"]["character"].as_u64().unwrap_or(0) as u32,
            );
            if !include_declaration && declaration == Some(start) {
              continue;
            }
            locations.push(json!({ "uri": document_uri, "range": range }));
          }
        }
        Ok(Value::Array(locations))
      }
      "textDocument/documentHighlight" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        let line = params["position"]["line"].as_u64().unwrap_or(0) as u32;
        let character = params["position"]["character"].as_u64().unwrap_or(0) as u32;
        let Some(document) = self.documents.get(uri) else {
          return Ok(Value::Null);
        };
        let Some((identifier, _, _)) = analysis::word_at(&document.text, line, character) else {
          return Ok(Value::Array(Vec::new()));
        };
        let declaration = declaration_position(&document.text, &identifier);
        let highlights: Vec<Value> = identifier_ranges(&document.text, &identifier)
          .into_iter()
          .map(|range| {
            let start = (
              range["start"]["line"].as_u64().unwrap_or(0) as u32,
              range["start"]["character"].as_u64().unwrap_or(0) as u32,
            );
            json!({
              "range": range,
              "kind": if declaration == Some(start) { 3 } else { 2 }
            })
          })
          .collect();
        Ok(Value::Array(highlights))
      }
      "textDocument/prepareRename" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        let line = params["position"]["line"].as_u64().unwrap_or(0) as u32;
        let character = params["position"]["character"].as_u64().unwrap_or(0) as u32;
        let Some(document) = self.documents.get(uri) else {
          return Ok(Value::Null);
        };
        let Some((identifier, start, end)) = analysis::word_at(&document.text, line, character) else {
          return Ok(Value::Null);
        };
        if !self.documents.values().any(|open| declares_identifier(&open.text, &identifier)) {
          return Ok(Value::Null);
        }
        Ok(json!({
          "range": lsp_range(line, start, line, end),
          "placeholder": identifier
        }))
      }
      "textDocument/rename" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        let line = params["position"]["line"].as_u64().unwrap_or(0) as u32;
        let character = params["position"]["character"].as_u64().unwrap_or(0) as u32;
        let requested_name = params["newName"].as_str().unwrap_or("");
        let Some(document) = self.documents.get(uri) else {
          return Ok(Value::Null);
        };
        let Some((identifier, _, _)) = analysis::word_at(&document.text, line, character) else {
          return Ok(Value::Null);
        };
        if requested_name.trim().is_empty()
          || !self.documents.values().any(|open| declares_identifier(&open.text, &identifier))
          || !requested_name.chars().all(|scalar| {
            scalar.is_alphanumeric() || scalar == '-' || scalar == '_'
          })
        {
          return Ok(Value::Null);
        }
        let replacement = if identifier.starts_with('
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        let Some(doc) = self.documents.get(uri) else {
          return Ok(Value::Null);
        };
        let index = analysis::analyze(&doc.text);
        Ok(serde_json::to_value(index.doc_symbols).unwrap_or(Value::Null))
      }
      "textDocument/formatting" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        let Some(doc) = self.documents.get(uri) else {
          return Ok(Value::Null);
        };
        let braces = !uri.ends_with(".vass");
        let formatted = format::format_source(&doc.text, braces);
        if formatted == doc.text {
          return Ok(Value::Null);
        }
        let (last_line, last_character) = document_end_position(&doc.text);
        Ok(json!([{
            "range": {
                "start": { "line": 0, "character": 0 },
                "end": { "line": last_line, "character": last_character },
            },
            "newText": formatted,
        }]))
      }
      "textDocument/codeAction" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        Ok(self.code_actions(uri, &params["context"]))
      }
      _ => Err((
        rpc::codes::METHOD_NOT_FOUND,
        format!("method not found: {method}"),
      )),
    }
  }

  /// Turn vass diagnostics carrying `data.fix` into LSP quick fixes
  /// (editor lightbulb actions). The fix shape comes from `diag.rs`:
  /// `{ title, replace }` replaces the diagnostic's range, or
  /// `{ title, insert: { line, character, text } }` inserts at a spot.
  fn code_actions(&self, uri: &str, context: &Value) -> Value {
    let Some(diags) = context["diagnostics"].as_array() else {
      return Value::Array(Vec::new());
    };
    let actions: Vec<Value> = diags
      .iter()
      .filter(|d| d["source"].as_str() == Some("vass"))
      .filter_map(|d| {
        let fix = &d["data"]["fix"];
        if fix.is_null() {
          return None;
        }
        let title = fix["title"].as_str()?;
        let (range, new_text) = if let Some(text) = fix["replace"].as_str() {
          (d["range"].clone(), json!(text))
        } else {
          let ins = fix.get("insert")?;
          let line = ins["line"].as_u64().unwrap_or(0) as u32;
          let ch = ins["character"].as_u64().unwrap_or(0) as u32;
          let text = ins["text"].as_str()?;
          (
            json!({
                "start": { "line": line, "character": ch },
                "end": { "line": line, "character": ch },
            }),
            json!(text),
          )
        };
        Some(json!({
            "title": title,
            "kind": "quickfix",
            "diagnostics": [d],
            "edit": { "changes": { uri: [{ "range": range, "newText": new_text }] } },
        }))
      })
      .collect();
    Value::Array(actions)
  }

  fn initialize(&mut self) -> Value {
    self.initialized = true;
    json!({
        "capabilities": {
            "positionEncoding": "utf-16",
            "textDocumentSync": {
                "openClose": true,
                "change": 1, // Full
            },
            "completionProvider": {
                "triggerCharacters": ["$", ".", "@", "-"],
                "resolveProvider": false,
            },
            "hoverProvider": true,
            "definitionProvider": true,
            "documentSymbolProvider": true,
            "documentFormattingProvider": true,
            "codeActionProvider": true,
            "referencesProvider": true,
            "documentHighlightProvider": true,
            "renameProvider": { "prepareProvider": true },
            "signatureHelpProvider": { "triggerCharacters": ["(", ","] },
            "foldingRangeProvider": true,
            "selectionRangeProvider": true,
            "workspaceSymbolProvider": true,
        },
        "serverInfo": {
            "name": "vass-lsp-server",
            "version": env!("CARGO_PKG_VERSION"),
        }
    })
  }

  fn doc_syntax_is_indented(uri: &str) -> bool {
    uri.ends_with(".vass")
  }

  fn compute_diagnostics(&self, uri: &str) -> Vec<Value> {
    let Some(doc) = self.documents.get(uri) else {
      return Vec::new();
    };
    let path = uri_to_path(uri);
    diag::compute(&doc.text, path.as_deref())
  }

  fn publish_diagnostics(&self, uri: &str, output: &mut dyn Write) -> std::io::Result<()> {
    let diagnostics = self.compute_diagnostics(uri);
    let msg = rpc::notification(
      "textDocument/publishDiagnostics",
      json!({ "uri": uri, "diagnostics": diagnostics }),
    );
    rpc::write_message(output, &msg)
  }

  fn did_open(&mut self, params: &Value, output: &mut dyn Write) -> std::io::Result<()> {
    let td = &params["textDocument"];
    let uri = td["uri"].as_str().unwrap_or("").to_string();
    let text = td["text"].as_str().unwrap_or("").to_string();
    let version = td["version"].as_i64();
    self.documents.insert(
      uri.clone(),
      Document {
        text,
        _version: version,
      },
    );
    self.publish_diagnostics(&uri, output)
  }

  fn did_change(&mut self, params: &Value, output: &mut dyn Write) -> std::io::Result<()> {
    let uri = params["textDocument"]["uri"]
      .as_str()
      .unwrap_or("")
      .to_string();
    let version = params["textDocument"]["version"].as_i64();
    // full sync: take the last content change's text
    let Some(changes) = params["contentChanges"].as_array() else {
      return Ok(());
    };
    let Some(last) = changes.last() else {
      return Ok(());
    };
    let Some(text) = last["text"].as_str() else {
      return Ok(());
    };
    if let Some(doc) = self.documents.get_mut(&uri) {
      // LSP document versions must move forward. Ignore delayed or duplicate
      // notifications so stale editor state cannot replace newer content.
      if let (Some(incoming), Some(current)) = (version, doc._version)
        && incoming <= current
      {
        return Ok(());
      }
      doc.text = text.to_string();
      doc._version = version;
    } else {
      return Ok(());
    }
    self.publish_diagnostics(&uri, output)
  }

  fn did_close(&mut self, params: &Value, output: &mut dyn Write) -> std::io::Result<()> {
    let uri = params["textDocument"]["uri"]
      .as_str()
      .unwrap_or("")
      .to_string();
    self.documents.remove(&uri);
    let msg = rpc::notification(
      "textDocument/publishDiagnostics",
      json!({ "uri": uri, "diagnostics": [] }),
    );
    rpc::write_message(output, &msg)
  }

  fn definition(&self, uri: &str, line: u32, character: u32) -> Value {
    let Some(doc) = self.documents.get(uri) else {
      return Value::Null;
    };
    let index: Index = analysis::analyze(&doc.text);
    let Some((word, _start, _end)) = analysis::word_at(&doc.text, line, character) else {
      return Value::Null;
    };
    let target = if let Some(name) = word.strip_prefix('$') {
      index
        .symbols
        .iter()
        .find(|s| s.kind == analysis::SymbolKind::Variable && s.name == name)
    } else {
      index.symbols.iter().find(|s| {
        s.name == word
          && (s.kind == analysis::SymbolKind::Mixin || s.kind == analysis::SymbolKind::Function)
      })
    };
    match target {
      Some(s) => {
        let name_len = s.name.encode_utf16().count() as u32;
        json!({
            "uri": uri,
            "range": {
                "start": { "line": s.line, "character": s.col },
                "end": { "line": s.line, "character": s.col + name_len },
            },
        })
      }
      None => Value::Null,
    }
  }
}

/// Outcome of handling one message
pub enum Flow {
  /// Keep serving
  Continue,
  /// Stop with the given exit code
  Exit(i32),
}

/// Run the LSP server over stdio with buffered output.
///
/// Creates a `BufWriter` around stdout so each `Content-Length` frame is
/// written efficiently, then runs the server request loop. The writer is
/// dropped (and thus flushed) before this function returns, so no buffered
/// LSP output is lost on exit.
///
/// Returns the process exit code: `0` after a proper `shutdown` + `exit`,
/// `1` otherwise.
pub fn run_stdio() -> i32 {
  let stdin = std::io::stdin();
  let stdout = std::io::stdout();
  let mut reader = stdin.lock();
  let mut writer = BufWriter::new(stdout.lock());
  let mut server = Server::new();
  let code = server.run(&mut reader, &mut writer);
  // `writer` is dropped here, flushing any buffered output before returning.
  code
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::io::BufReader;

  fn exchange(server: &mut Server, input: &str) -> (Vec<Value>, i32) {
    let mut out: Vec<u8> = Vec::new();
    let code = server.run(&mut BufReader::new(input.as_bytes()), &mut out);
    let text = String::from_utf8(out).unwrap();
    let msgs: Vec<Value> = text
      .split("Content-Length:")
      .skip(1)
      .filter_map(|part| {
        let body = part.split("\r\n\r\n").nth(1)?;
        serde_json::from_str(body).ok()
      })
      .collect();
    (msgs, code)
  }

  fn request(id: u64, method: &str, params: Value) -> String {
    rpc::write_message(
      &mut Vec::new(),
      &json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }),
    )
    .unwrap();
    // rebuild framing manually for the raw string test helper
    let msg = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
    let body = serde_json::to_string(&msg).unwrap();
    format!("Content-Length: {}\r\n\r\n{}", body.len(), body)
  }

  fn notification(method: &str, params: Value) -> String {
    let msg = json!({ "jsonrpc": "2.0", "method": method, "params": params });
    let body = serde_json::to_string(&msg).unwrap();
    format!("Content-Length: {}\r\n\r\n{}", body.len(), body)
  }

  #[test]
  fn full_session_vcss() {
    let mut server = Server::new();
    let uri = "file:///tmp/lsp_test.vcss";
    let mut input = String::new();
    input.push_str(&request(1, "initialize", json!({ "capabilities": {} })));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
          "uri": uri, "languageId": "vass", "version": 1,
          "text": "$accent: #e63946;\n.a { color: $accent; }\n"
      }}),
    ));
    input.push_str(&request(
      2,
      "textDocument/completion",
      json!({
          "textDocument": { "uri": uri },
          "position": { "line": 1, "character": 18 }
      }),
    ));
    input.push_str(&request(
      3,
      "textDocument/hover",
      json!({
          "textDocument": { "uri": uri },
          "position": { "line": 1, "character": 17 }
      }),
    ));
    input.push_str(&request(
      4,
      "textDocument/definition",
      json!({
          "textDocument": { "uri": uri },
          "position": { "line": 1, "character": 17 }
      }),
    ));
    input.push_str(&request(
      5,
      "textDocument/documentSymbol",
      json!({
          "textDocument": { "uri": uri }
      }),
    ));
    input.push_str(&request(
      6,
      "textDocument/formatting",
      json!({
          "textDocument": { "uri": uri },
          "options": { "tabSize": 2, "insertSpaces": true }
      }),
    ));
    input.push_str(&request(7, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));

    let (msgs, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);

    let by_id = |id: u64| msgs.iter().find(|m| m["id"] == id).cloned().unwrap();

    assert_eq!(by_id(1)["result"]["capabilities"]["hoverProvider"], true);
    // didOpen → publishDiagnostics with no errors
    let diags = msgs
      .iter()
      .find(|m| m["method"] == "textDocument/publishDiagnostics")
      .unwrap();
    assert_eq!(diags["params"]["diagnostics"].as_array().unwrap().len(), 0);
    // completion includes local variable
    let resp2 = by_id(2);
    let items = resp2["result"]["items"].as_array().unwrap();
    let labels: Vec<&str> = items.iter().filter_map(|i| i["label"].as_str()).collect();
    assert!(labels.contains(&"$accent"), "{labels:?}");
    // hover on $accent
    let hover = by_id(3)["result"].clone();
    assert!(
      hover["contents"]["value"]
        .as_str()
        .unwrap()
        .contains("$accent: #e63946")
    );
    // definition points at line 0
    let def = by_id(4)["result"].clone();
    assert_eq!(def["range"]["start"]["line"], 0);
    // document symbols contain .a
    let resp5 = by_id(5);
    let syms = resp5["result"].as_array().unwrap();
    assert!(syms.iter().any(|s| s["name"] == ".a"));
    // formatting produces text edit
    let resp6 = by_id(6);
    let edits = resp6["result"].as_array().unwrap();
    assert!(edits[0]["newText"].as_str().unwrap().contains(".a {"));
  }

  #[test]
  fn diagnostics_flow_and_didchange() {
    let mut server = Server::new();
    let uri = "file:///tmp/diag.vcss";
    let mut input = String::new();
    input.push_str(&request(1, "initialize", json!({})));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
          "uri": uri, "languageId": "vass", "version": 1,
          "text": ".a { color: $missing; }\n"
      }}),
    ));
    input.push_str(&notification(
      "textDocument/didChange",
      json!({ "textDocument": { "uri": uri, "version": 2 },
                    "contentChanges": [ { "text": ".a { color: red; }\n" } ] }),
    ));
    input.push_str(&notification(
      "textDocument/didClose",
      json!({ "textDocument": { "uri": uri } }),
    ));
    input.push_str(&request(2, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));

    let (msgs, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);
    let pubs: Vec<&Value> = msgs
      .iter()
      .filter(|m| m["method"] == "textDocument/publishDiagnostics")
      .collect();
    assert_eq!(pubs.len(), 3);
    assert_eq!(
      pubs[0]["params"]["diagnostics"].as_array().unwrap().len(),
      1,
      "error expected"
    );
    assert_eq!(
      pubs[1]["params"]["diagnostics"].as_array().unwrap().len(),
      0,
      "fixed after change"
    );
    assert_eq!(
      pubs[2]["params"]["diagnostics"].as_array().unwrap().len(),
      0,
      "cleared on close"
    );
  }

  #[test]
  fn request_before_initialize_rejected() {
    let mut server = Server::new();
    let mut input = request(
      1,
      "textDocument/hover",
      json!({
          "textDocument": { "uri": "file:///x.vcss" },
          "position": { "line": 0, "character": 0 }
      }),
    );
    input.push_str(&notification("exit", json!(null)));
    let (msgs, code) = exchange(&mut server, &input);
    assert_eq!(code, 1, "exit without shutdown must exit 1");
    assert_eq!(msgs[0]["error"]["code"], -32002);
  }

  #[test]
  fn unknown_request_returns_method_not_found() {
    let mut server = Server::new();
    let mut input = request(1, "initialize", json!({}));
    input.push_str(&request(2, "textDocument/fakeMethod", json!({})));
    input.push_str(&notification("exit", json!(null)));
    let (msgs, _) = exchange(&mut server, &input);
    assert_eq!(msgs[1]["error"]["code"], -32601);
  }

  #[test]
  fn indented_document_end_to_end() {
    let mut server = Server::new();
    let uri = "file:///tmp/indent.vass";
    let mut input = String::new();
    input.push_str(&request(1, "initialize", json!({})));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
          "uri": uri, "languageId": "vass", "version": 1,
          "text": "$c: red\n.a\n\tcolor: $c\n"
      }}),
    ));
    input.push_str(&request(
      2,
      "textDocument/hover",
      json!({
          "textDocument": { "uri": uri },
          "position": { "line": 2, "character": 12 }
      }),
    ));
    input.push_str(&request(
      3,
      "textDocument/definition",
      json!({
          "textDocument": { "uri": uri },
          "position": { "line": 2, "character": 12 }
      }),
    ));
    input.push_str(&request(
      4,
      "textDocument/formatting",
      json!({
          "textDocument": { "uri": uri }
      }),
    ));
    input.push_str(&request(5, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));

    let (msgs, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);
    let by_id = |id: u64| msgs.iter().find(|m| m["id"] == id).cloned().unwrap();
    assert!(
      by_id(2)["result"]["contents"]["value"]
        .as_str()
        .unwrap()
        .contains("$c: red")
    );
    assert_eq!(by_id(3)["result"]["range"]["start"]["line"], 0);
    // tab-indented `  color: $c` stays as-is (already 2-space here)
    let resp4 = by_id(4);
    let edits = resp4["result"].as_array().unwrap();
    assert!(edits[0]["newText"].as_str().unwrap().contains("color: $c"));
  }

  #[test]
  fn code_action_quick_fix_for_missing_use() {
    // E0011 (no @use) publishes a diagnostic with data.fix; echoing it
    // back through textDocument/codeAction yields an insert edit.
    let mut server = Server::new();
    let uri = "file:///tmp/ns.vcss";
    let mut input = String::new();
    input.push_str(&request(1, "initialize", json!({})));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
          "uri": uri, "languageId": "vass", "version": 1,
          "text": ".a { x: base.$v; }\n"
      }}),
    ));
    input.push_str(&request(2, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));

    let (msgs, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);
    let pub_msg = msgs
      .iter()
      .find(|m| m["method"] == "textDocument/publishDiagnostics")
      .expect("diagnostics published");
    let diag = pub_msg["params"]["diagnostics"].as_array().unwrap()[0].clone();
    assert_eq!(diag["code"], "E0011");
    assert_eq!(diag["data"]["fix"]["title"], "Add @use 'base';");

    // codeAction round-trip with the published diagnostic
    let mut server2 = Server::new();
    let mut input2 = String::new();
    input2.push_str(&request(1, "initialize", json!({})));
    input2.push_str(&notification("initialized", json!({})));
    input2.push_str(&request(
      2,
      "textDocument/codeAction",
      json!({
          "textDocument": { "uri": uri },
          "context": { "diagnostics": [diag] },
      }),
    ));
    input2.push_str(&request(3, "shutdown", json!(null)));
    input2.push_str(&notification("exit", json!(null)));
    let (msgs2, _) = exchange(&mut server2, &input2);
    let actions = msgs2
      .iter()
      .find(|m| m["id"] == 2)
      .expect("codeAction response")["result"]
      .as_array()
      .expect("actions array");
    assert_eq!(actions.len(), 1, "{actions:?}");
    assert_eq!(actions[0]["kind"], "quickfix");
    assert_eq!(actions[0]["title"], "Add @use 'base';");
    let edit = &actions[0]["edit"]["changes"][uri][0];
    assert_eq!(edit["newText"], "@use 'base';\n");
    assert_eq!(edit["range"]["start"]["line"], 0);
  }

  #[test]
  fn formatting_end_position_handles_newlines_and_utf16() {
    assert_eq!(document_end_position(""), (0, 0));
    assert_eq!(document_end_position("hello"), (0, 5));
    assert_eq!(document_end_position("hello\n"), (1, 0));
    assert_eq!(document_end_position("hello\r\n😀"), (1, 2));
    assert_eq!(document_end_position("বাংলা\rশেষ"), (1, 3));
  }

  #[test]
  fn formatting_request_uses_the_full_document_utf16_range() {
    let mut server = Server::new();
    let uri = "file:///tmp/unicode.vcss";
    let mut input = request(1, "initialize", json!({}));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
        "uri": uri,
        "languageId": "vcss",
        "version": 1,
        "text": ".a { content: \"😀\"; }",
      }}),
    ));
    input.push_str(&request(
      2,
      "textDocument/formatting",
      json!({
        "textDocument": { "uri": uri },
        "options": { "tabSize": 2, "insertSpaces": true }
      }),
    ));
    input.push_str(&request(3, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));
    let (messages, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);
    let edit = messages.iter().find(|m| m["id"] == 2).unwrap()["result"][0].clone();
    assert_eq!(edit["range"]["end"]["line"], 0);
    assert_eq!(edit["range"]["end"]["character"], 21);
  }

  #[test]
  fn uri_to_path_accepts_localhost_authority() {
    assert_eq!(
      uri_to_path("file://localhost/tmp/my%20dir/a.vcss"),
      Some(PathBuf::from("/tmp/my dir/a.vcss"))
    );
  }

  #[cfg(windows)]
  #[test]
  fn uri_to_path_normalizes_windows_drive_and_unc_paths() {
    assert_eq!(
      uri_to_path("file:///C:/Users/test/my%20dir/a.vcss"),
      Some(PathBuf::from("C:/Users/test/my dir/a.vcss"))
    );
    assert_eq!(
      uri_to_path("file://server/share/a.vcss"),
      Some(PathBuf::from(r"\\server\share\a.vcss"))
    );
  }

  #[test]
  fn stale_did_change_notifications_are_ignored() {
    let mut server = Server::new();
    let uri = "file:///tmp/versioned.vcss";
    let mut input = String::new();
    input.push_str(&request(1, "initialize", json!({})));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
        "uri": uri,
        "languageId": "vcss",
        "version": 2,
        "text": ".a { color: $missing; }",
      }}),
    ));
    input.push_str(&notification(
      "textDocument/didChange",
      json!({
        "textDocument": { "uri": uri, "version": 1 },
        "contentChanges": [{ "text": ".a { color: red; }" }]
      }),
    ));
    input.push_str(&request(2, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));
    let (messages, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);
    let diagnostics: Vec<_> = messages
      .iter()
      .filter(|message| message["method"] == "textDocument/publishDiagnostics")
      .collect();
    assert_eq!(
      diagnostics.len(),
      1,
      "stale change must not publish new diagnostics"
    );
    assert_eq!(
      diagnostics[0]["params"]["diagnostics"]
        .as_array()
        .unwrap()
        .len(),
      1
    );
  }

  #[test]
  fn uri_to_path_decodes() {
    assert_eq!(
      uri_to_path("file:///home/user/my%20dir/a.vcss"),
      Some(PathBuf::from("/home/user/my dir/a.vcss"))
    );
    assert_eq!(uri_to_path("untitled:Untitled-1"), None);
  }
}
) {
    return index
      .symbols
      .iter()
      .find(|symbol| symbol.kind == analysis::SymbolKind::Variable && symbol.name == name)
      .map(|symbol| (symbol.line, symbol.col.saturating_sub(1)));
  }

  index
    .symbols
    .iter()
    .find(|symbol| {
      symbol.name == identifier
        && matches!(
          symbol.kind,
          analysis::SymbolKind::Mixin | analysis::SymbolKind::Function
        )
    })
    .map(|symbol| (symbol.line, symbol.col))
}

/// Determine whether a document declares an identifier tracked by VASS.
fn declares_identifier(source: &str, identifier: &str) -> bool {
  declaration_position(source, identifier).is_some()
}

/// Parse a function or mixin signature into LSP parameter objects.
fn signature_parameters(signature: &str) -> Vec<Value> {
  let Some(open) = signature.find('(') else {
    return Vec::new();
  };
  let Some(close) = signature.rfind(')') else {
    return Vec::new();
  };
  if close <= open + 1 {
    return Vec::new();
  }

  signature[open + 1..close]
    .split(',')
    .map(str::trim)
    .filter(|parameter| !parameter.is_empty())
    .map(|parameter| json!({ "label": parameter }))
    .collect()
}

/// Count commas at the current call depth to identify the active parameter.
fn active_parameter_count(text: &str) -> u32 {
  let mut depth = 0i32;
  let mut quote: Option<char> = None;
  let mut escaped = false;
  let mut commas = 0u32;

  for scalar in text.chars() {
    if let Some(delimiter) = quote {
      if escaped {
        escaped = false;
      } else if scalar == '\\' {
        escaped = true;
      } else if scalar == delimiter {
        quote = None;
      }
      continue;
    }
    match scalar {
      '"' | '\'' => quote = Some(scalar),
      '(' | '[' => depth += 1,
      ')' | ']' => depth -= 1,
      ',' if depth == 0 => commas = commas.saturating_add(1),
      _ => {}
    }
  }
  commas
}

/// Convert a source line into an LSP range covering all of its UTF-16 text.
fn line_range(source: &str, line: u32) -> Value {
  let text = analysis::line_text_at(source, line).unwrap_or("");
  lsp_range(line, 0, line, text.encode_utf16().count() as u32)
}

/// Return line-based folding ranges for braced and indented source.
fn compute_folding_ranges(source: &str) -> Vec<Value> {
  let lines: Vec<&str> = source.split('\n').collect();
  let has_braces = lines.iter().any(|line| line.contains('{'));
  let mut ranges = Vec::new();

  if has_braces {
    let mut stack: Vec<u32> = Vec::new();
    let mut quote: Option<char> = None;
    let mut block_comment = false;

    for (line_number, line) in lines.iter().enumerate() {
      let mut chars = line.chars().peekable();
      while let Some(scalar) = chars.next() {
        if block_comment {
          if scalar == '*' && chars.peek() == Some(&'/') {
            chars.next();
            block_comment = false;
          }
          continue;
        }
        if let Some(delimiter) = quote {
          if scalar == '\\' {
            chars.next();
          } else if scalar == delimiter {
            quote = None;
          }
          continue;
        }
        match scalar {
          '"' | '\'' => quote = Some(scalar),
          '/' if chars.peek() == Some(&'/') => break,
          '/' if chars.peek() == Some(&'*') => {
            chars.next();
            block_comment = true;
          }
          '{' if chars.peek() == Some(&'#') => {
            chars.next();
          }
          '{' => stack.push(line_number as u32),
          '}' => {
            if let Some(start) = stack.pop()
              && line_number as u32 > start
            {
              ranges.push(json!({
                "startLine": start,
                "endLine": line_number as u32,
                "kind": "region"
              }));
            }
          }
          _ => {}
        }
      }
    }
  } else {
    let mut stack: Vec<(u32, usize)> = Vec::new();
    for (line_number, line) in lines.iter().enumerate() {
      let trimmed = line.trim();
      if trimmed.is_empty() || trimmed.starts_with("//") || trimmed.starts_with("/*") {
        continue;
      }
      let indent = line
        .chars()
        .take_while(|scalar| *scalar == ' ' || *scalar == '\t')
        .map(|scalar| if scalar == '\t' { 2usize } else { 1usize })
        .sum::<usize>();

      while let Some((start, parent_indent)) = stack.last().copied() {
        if indent <= parent_indent {
          stack.pop();
          if line_number as u32 > start {
            ranges.push(json!({
              "startLine": start,
              "endLine": line_number as u32 - 1,
              "kind": "region"
            }));
          }
        } else {
          break;
        }
      }
      stack.push((line_number as u32, indent));
    }

    let final_line = lines.len().saturating_sub(1) as u32;
    while let Some((start, _)) = stack.pop() {
      if final_line > start {
        ranges.push(json!({
          "startLine": start,
          "endLine": final_line,
          "kind": "region"
        }));
      }
    }
  }

  ranges.sort_by_key(|range| {
    (
      range["startLine"].as_u64().unwrap_or(0),
      range["endLine"].as_u64().unwrap_or(0)
    )
  });
  ranges
}

/// Create a nested SelectionRange chain from a word, line and document.
fn selection_range_for_position(source: &str, line: u32, character: u32) -> Value {
  let full_end = document_end_position(source);
  let document_range = lsp_range(0, 0, full_end.0, full_end.1);
  let line_selection = json!({
    "range": line_range(source, line),
    "parent": { "range": document_range }
  });

  if let Some((_word, start, end)) = analysis::word_at(source, line, character) {
    json!({
      "range": lsp_range(line, start, line, end),
      "parent": line_selection
    })
  } else {
    line_selection
  }
}

/// Return the UTF-16 LSP position immediately after the final document character.
/// Handles LF, CRLF, lone CR, and non-BMP characters.
fn document_end_position(text: &str) -> (u32, u32) {
  let bytes = text.as_bytes();
  let mut line = 0usize;
  let mut line_start = 0usize;
  let mut index = 0usize;
  while index < bytes.len() {
    match bytes[index] {
      b'\r' => {
        line += 1;
        if bytes.get(index + 1) == Some(&b'\n') {
          index += 1;
        }
        line_start = index + 1;
      }
      b'\n' => {
        line += 1;
        line_start = index + 1;
      }
      _ => {}
    }
    index += 1;
  }
  let last_line = &text[line_start..];
  (
    line.min(u32::MAX as usize) as u32,
    last_line.encode_utf16().count().min(u32::MAX as usize) as u32,
  )
}
/// Convert a file URI into a native filesystem path.
pub fn uri_to_path(uri: &str) -> Option<PathBuf> {
  let rest = uri.strip_prefix("file://")?;
  let (authority, uri_path) = if rest.starts_with('/') {
    ("", rest)
  } else {
    let separator = rest.find('/')?;
    let (authority, _) = rest.split_at(separator);
    (authority, &rest[separator..])
  };
  let decoded = percent_decode(uri_path);

  if !authority.is_empty() && !authority.eq_ignore_ascii_case("localhost") {
    #[cfg(windows)]
    {
      let share = decoded.trim_start_matches('/').replace('/', "\\");
      return Some(PathBuf::from(format!("\\\\{authority}\\{share}")));
    }
    #[cfg(not(windows))]
    {
      let share = decoded.trim_start_matches('/');
      return Some(PathBuf::from(format!("//{authority}/{share}")));
    }
  }

  #[cfg(windows)]
  let decoded = {
    let bytes = decoded.as_bytes();
    if bytes.len() >= 3 && bytes[0] == b'/' && bytes[1].is_ascii_alphabetic() && bytes[2] == b':' {
      decoded[1..].to_string()
    } else {
      decoded
    }
  };

  Some(PathBuf::from(decoded))
}

/// Percent-decode a URI path component (UTF-8, lossy on bad escapes)
fn percent_decode(s: &str) -> String {
  let b = s.as_bytes();
  let mut out = Vec::with_capacity(b.len());
  let mut i = 0;
  while i < b.len() {
    if b[i] == b'%' && i + 2 < b.len() {
      let hex = std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or("");
      if let Ok(v) = u8::from_str_radix(hex, 16) {
        out.push(v);
        i += 3;
        continue;
      }
    }
    out.push(b[i]);
    i += 1;
  }
  String::from_utf8_lossy(&out).into_owned()
}

struct Document {
  text: String,
  _version: Option<i64>,
}

/// The VASS language server.
pub struct Server {
  documents: HashMap<String, Document>,
  initialized: bool,
  shutdown_requested: bool,
}

impl Default for Server {
  fn default() -> Self {
    Self::new()
  }
}

impl Server {
  /// Create a new server instance
  pub fn new() -> Self {
    Self {
      documents: HashMap::new(),
      initialized: false,
      shutdown_requested: false,
    }
  }

  /// Run the request loop until `exit`. Returns the process exit code:
  /// 0 after a proper `shutdown` + `exit`, 1 otherwise.
  pub fn run(&mut self, input: &mut dyn BufRead, output: &mut dyn Write) -> i32 {
    loop {
      let raw = match rpc::read_message(input) {
        Ok(Some(m)) => m,
        Ok(None) => return if self.shutdown_requested { 0 } else { 1 },
        Err(e) => {
          tracing::error!("read error: {e}");
          return 1;
        }
      };
      let msg: Value = match serde_json::from_str(&raw) {
        Ok(v) => v,
        Err(e) => {
          tracing::error!("malformed message: {e}");
          continue;
        }
      };
      match self.handle(&msg, output) {
        Ok(Flow::Continue) => {}
        Ok(Flow::Exit(code)) => return code,
        Err(e) => {
          tracing::error!("handler error: {e}");
        }
      }
    }
  }

  /// Handle one incoming message; public for tests.
  pub fn handle(&mut self, msg: &Value, output: &mut dyn Write) -> std::io::Result<Flow> {
    let method = msg["method"].as_str().unwrap_or("");
    let has_id = msg.get("id").is_some_and(|v| !v.is_null());

    if has_id {
      let id = msg["id"].clone();
      if !self.initialized && method != "initialize" {
        let resp = rpc::response_err(
          id,
          rpc::codes::SERVER_NOT_INITIALIZED,
          "server not initialized",
        );
        return rpc::write_message(output, &resp).map(|_| Flow::Continue);
      }
      let result = self.handle_request(method, &msg["params"]);
      let resp = match result {
        Ok(v) => rpc::response_ok(id, v),
        Err((code, message)) => rpc::response_err(id, code, &message),
      };
      rpc::write_message(output, &resp)?;
      if method == "shutdown" {
        self.shutdown_requested = true;
      }
      return Ok(Flow::Continue);
    }

    // notifications
    match method {
      "initialize" => {} // not allowed as notification; ignore
      "initialized" => self.initialized = true,
      "exit" => {
        return Ok(Flow::Exit(if self.shutdown_requested { 0 } else { 1 }));
      }
      "textDocument/didOpen" => self.did_open(&msg["params"], output)?,
      "textDocument/didChange" => self.did_change(&msg["params"], output)?,
      "textDocument/didClose" => self.did_close(&msg["params"], output)?,
      "textDocument/didSave" => {}
      m if m.starts_with("$/") => {}
      _ => {}
    }
    Ok(Flow::Continue)
  }

  fn handle_request(&mut self, method: &str, params: &Value) -> Result<Value, (i64, String)> {
    match method {
      "initialize" => Ok(self.initialize()),
      "shutdown" => Ok(Value::Null),
      "textDocument/completion" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        let line = params["position"]["line"].as_u64().unwrap_or(0) as u32;
        let character = params["position"]["character"].as_u64().unwrap_or(0) as u32;
        let Some(doc) = self.documents.get(uri) else {
          return Ok(Value::Null);
        };
        let index = analysis::analyze(&doc.text);
        let items = completion::completions(&index, &doc.text, line, character);
        Ok(json!({ "isIncomplete": false, "items": items }))
      }
      "textDocument/hover" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        let line = params["position"]["line"].as_u64().unwrap_or(0) as u32;
        let character = params["position"]["character"].as_u64().unwrap_or(0) as u32;
        let Some(doc) = self.documents.get(uri) else {
          return Ok(Value::Null);
        };
        let index = analysis::analyze(&doc.text);
        Ok(completion::hover(&index, &doc.text, line, character).unwrap_or(Value::Null))
      }
      "textDocument/definition" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        let line = params["position"]["line"].as_u64().unwrap_or(0) as u32;
        let character = params["position"]["character"].as_u64().unwrap_or(0) as u32;
        Ok(self.definition(uri, line, character))
      }
      "textDocument/documentSymbol" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        let Some(doc) = self.documents.get(uri) else {
          return Ok(Value::Null);
        };
        let index = analysis::analyze(&doc.text);
        Ok(serde_json::to_value(index.doc_symbols).unwrap_or(Value::Null))
      }
      "textDocument/formatting" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        let Some(doc) = self.documents.get(uri) else {
          return Ok(Value::Null);
        };
        let braces = !uri.ends_with(".vass");
        let formatted = format::format_source(&doc.text, braces);
        if formatted == doc.text {
          return Ok(Value::Null);
        }
        let (last_line, last_character) = document_end_position(&doc.text);
        Ok(json!([{
            "range": {
                "start": { "line": 0, "character": 0 },
                "end": { "line": last_line, "character": last_character },
            },
            "newText": formatted,
        }]))
      }
      "textDocument/codeAction" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        Ok(self.code_actions(uri, &params["context"]))
      }
      _ => Err((
        rpc::codes::METHOD_NOT_FOUND,
        format!("method not found: {method}"),
      )),
    }
  }

  /// Turn vass diagnostics carrying `data.fix` into LSP quick fixes
  /// (editor lightbulb actions). The fix shape comes from `diag.rs`:
  /// `{ title, replace }` replaces the diagnostic's range, or
  /// `{ title, insert: { line, character, text } }` inserts at a spot.
  fn code_actions(&self, uri: &str, context: &Value) -> Value {
    let Some(diags) = context["diagnostics"].as_array() else {
      return Value::Array(Vec::new());
    };
    let actions: Vec<Value> = diags
      .iter()
      .filter(|d| d["source"].as_str() == Some("vass"))
      .filter_map(|d| {
        let fix = &d["data"]["fix"];
        if fix.is_null() {
          return None;
        }
        let title = fix["title"].as_str()?;
        let (range, new_text) = if let Some(text) = fix["replace"].as_str() {
          (d["range"].clone(), json!(text))
        } else {
          let ins = fix.get("insert")?;
          let line = ins["line"].as_u64().unwrap_or(0) as u32;
          let ch = ins["character"].as_u64().unwrap_or(0) as u32;
          let text = ins["text"].as_str()?;
          (
            json!({
                "start": { "line": line, "character": ch },
                "end": { "line": line, "character": ch },
            }),
            json!(text),
          )
        };
        Some(json!({
            "title": title,
            "kind": "quickfix",
            "diagnostics": [d],
            "edit": { "changes": { uri: [{ "range": range, "newText": new_text }] } },
        }))
      })
      .collect();
    Value::Array(actions)
  }

  fn initialize(&mut self) -> Value {
    self.initialized = true;
    json!({
        "capabilities": {
            "positionEncoding": "utf-16",
            "textDocumentSync": {
                "openClose": true,
                "change": 1, // Full
            },
            "completionProvider": {
                "triggerCharacters": ["$", ".", "@", "-"],
                "resolveProvider": false,
            },
            "hoverProvider": true,
            "definitionProvider": true,
            "documentSymbolProvider": true,
            "documentFormattingProvider": true,
            "codeActionProvider": true,
        },
        "serverInfo": {
            "name": "vass-lsp-server",
            "version": env!("CARGO_PKG_VERSION"),
        }
    })
  }

  fn doc_syntax_is_indented(uri: &str) -> bool {
    uri.ends_with(".vass")
  }

  fn compute_diagnostics(&self, uri: &str) -> Vec<Value> {
    let Some(doc) = self.documents.get(uri) else {
      return Vec::new();
    };
    let path = uri_to_path(uri);
    diag::compute(&doc.text, path.as_deref())
  }

  fn publish_diagnostics(&self, uri: &str, output: &mut dyn Write) -> std::io::Result<()> {
    let diagnostics = self.compute_diagnostics(uri);
    let msg = rpc::notification(
      "textDocument/publishDiagnostics",
      json!({ "uri": uri, "diagnostics": diagnostics }),
    );
    rpc::write_message(output, &msg)
  }

  fn did_open(&mut self, params: &Value, output: &mut dyn Write) -> std::io::Result<()> {
    let td = &params["textDocument"];
    let uri = td["uri"].as_str().unwrap_or("").to_string();
    let text = td["text"].as_str().unwrap_or("").to_string();
    let version = td["version"].as_i64();
    self.documents.insert(
      uri.clone(),
      Document {
        text,
        _version: version,
      },
    );
    self.publish_diagnostics(&uri, output)
  }

  fn did_change(&mut self, params: &Value, output: &mut dyn Write) -> std::io::Result<()> {
    let uri = params["textDocument"]["uri"]
      .as_str()
      .unwrap_or("")
      .to_string();
    let version = params["textDocument"]["version"].as_i64();
    // full sync: take the last content change's text
    let Some(changes) = params["contentChanges"].as_array() else {
      return Ok(());
    };
    let Some(last) = changes.last() else {
      return Ok(());
    };
    let Some(text) = last["text"].as_str() else {
      return Ok(());
    };
    if let Some(doc) = self.documents.get_mut(&uri) {
      // LSP document versions must move forward. Ignore delayed or duplicate
      // notifications so stale editor state cannot replace newer content.
      if let (Some(incoming), Some(current)) = (version, doc._version)
        && incoming <= current
      {
        return Ok(());
      }
      doc.text = text.to_string();
      doc._version = version;
    } else {
      return Ok(());
    }
    self.publish_diagnostics(&uri, output)
  }

  fn did_close(&mut self, params: &Value, output: &mut dyn Write) -> std::io::Result<()> {
    let uri = params["textDocument"]["uri"]
      .as_str()
      .unwrap_or("")
      .to_string();
    self.documents.remove(&uri);
    let msg = rpc::notification(
      "textDocument/publishDiagnostics",
      json!({ "uri": uri, "diagnostics": [] }),
    );
    rpc::write_message(output, &msg)
  }

  fn definition(&self, uri: &str, line: u32, character: u32) -> Value {
    let Some(doc) = self.documents.get(uri) else {
      return Value::Null;
    };
    let index: Index = analysis::analyze(&doc.text);
    let Some((word, _start, _end)) = analysis::word_at(&doc.text, line, character) else {
      return Value::Null;
    };
    let target = if let Some(name) = word.strip_prefix('$') {
      index
        .symbols
        .iter()
        .find(|s| s.kind == analysis::SymbolKind::Variable && s.name == name)
    } else {
      index.symbols.iter().find(|s| {
        s.name == word
          && (s.kind == analysis::SymbolKind::Mixin || s.kind == analysis::SymbolKind::Function)
      })
    };
    match target {
      Some(s) => {
        let name_len = s.name.encode_utf16().count() as u32;
        json!({
            "uri": uri,
            "range": {
                "start": { "line": s.line, "character": s.col },
                "end": { "line": s.line, "character": s.col + name_len },
            },
        })
      }
      None => Value::Null,
    }
  }
}

/// Outcome of handling one message
pub enum Flow {
  /// Keep serving
  Continue,
  /// Stop with the given exit code
  Exit(i32),
}

/// Run the LSP server over stdio with buffered output.
///
/// Creates a `BufWriter` around stdout so each `Content-Length` frame is
/// written efficiently, then runs the server request loop. The writer is
/// dropped (and thus flushed) before this function returns, so no buffered
/// LSP output is lost on exit.
///
/// Returns the process exit code: `0` after a proper `shutdown` + `exit`,
/// `1` otherwise.
pub fn run_stdio() -> i32 {
  let stdin = std::io::stdin();
  let stdout = std::io::stdout();
  let mut reader = stdin.lock();
  let mut writer = BufWriter::new(stdout.lock());
  let mut server = Server::new();
  let code = server.run(&mut reader, &mut writer);
  // `writer` is dropped here, flushing any buffered output before returning.
  code
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::io::BufReader;

  fn exchange(server: &mut Server, input: &str) -> (Vec<Value>, i32) {
    let mut out: Vec<u8> = Vec::new();
    let code = server.run(&mut BufReader::new(input.as_bytes()), &mut out);
    let text = String::from_utf8(out).unwrap();
    let msgs: Vec<Value> = text
      .split("Content-Length:")
      .skip(1)
      .filter_map(|part| {
        let body = part.split("\r\n\r\n").nth(1)?;
        serde_json::from_str(body).ok()
      })
      .collect();
    (msgs, code)
  }

  fn request(id: u64, method: &str, params: Value) -> String {
    rpc::write_message(
      &mut Vec::new(),
      &json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }),
    )
    .unwrap();
    // rebuild framing manually for the raw string test helper
    let msg = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
    let body = serde_json::to_string(&msg).unwrap();
    format!("Content-Length: {}\r\n\r\n{}", body.len(), body)
  }

  fn notification(method: &str, params: Value) -> String {
    let msg = json!({ "jsonrpc": "2.0", "method": method, "params": params });
    let body = serde_json::to_string(&msg).unwrap();
    format!("Content-Length: {}\r\n\r\n{}", body.len(), body)
  }

  #[test]
  fn full_session_vcss() {
    let mut server = Server::new();
    let uri = "file:///tmp/lsp_test.vcss";
    let mut input = String::new();
    input.push_str(&request(1, "initialize", json!({ "capabilities": {} })));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
          "uri": uri, "languageId": "vass", "version": 1,
          "text": "$accent: #e63946;\n.a { color: $accent; }\n"
      }}),
    ));
    input.push_str(&request(
      2,
      "textDocument/completion",
      json!({
          "textDocument": { "uri": uri },
          "position": { "line": 1, "character": 18 }
      }),
    ));
    input.push_str(&request(
      3,
      "textDocument/hover",
      json!({
          "textDocument": { "uri": uri },
          "position": { "line": 1, "character": 17 }
      }),
    ));
    input.push_str(&request(
      4,
      "textDocument/definition",
      json!({
          "textDocument": { "uri": uri },
          "position": { "line": 1, "character": 17 }
      }),
    ));
    input.push_str(&request(
      5,
      "textDocument/documentSymbol",
      json!({
          "textDocument": { "uri": uri }
      }),
    ));
    input.push_str(&request(
      6,
      "textDocument/formatting",
      json!({
          "textDocument": { "uri": uri },
          "options": { "tabSize": 2, "insertSpaces": true }
      }),
    ));
    input.push_str(&request(7, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));

    let (msgs, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);

    let by_id = |id: u64| msgs.iter().find(|m| m["id"] == id).cloned().unwrap();

    assert_eq!(by_id(1)["result"]["capabilities"]["hoverProvider"], true);
    // didOpen → publishDiagnostics with no errors
    let diags = msgs
      .iter()
      .find(|m| m["method"] == "textDocument/publishDiagnostics")
      .unwrap();
    assert_eq!(diags["params"]["diagnostics"].as_array().unwrap().len(), 0);
    // completion includes local variable
    let resp2 = by_id(2);
    let items = resp2["result"]["items"].as_array().unwrap();
    let labels: Vec<&str> = items.iter().filter_map(|i| i["label"].as_str()).collect();
    assert!(labels.contains(&"$accent"), "{labels:?}");
    // hover on $accent
    let hover = by_id(3)["result"].clone();
    assert!(
      hover["contents"]["value"]
        .as_str()
        .unwrap()
        .contains("$accent: #e63946")
    );
    // definition points at line 0
    let def = by_id(4)["result"].clone();
    assert_eq!(def["range"]["start"]["line"], 0);
    // document symbols contain .a
    let resp5 = by_id(5);
    let syms = resp5["result"].as_array().unwrap();
    assert!(syms.iter().any(|s| s["name"] == ".a"));
    // formatting produces text edit
    let resp6 = by_id(6);
    let edits = resp6["result"].as_array().unwrap();
    assert!(edits[0]["newText"].as_str().unwrap().contains(".a {"));
  }

  #[test]
  fn diagnostics_flow_and_didchange() {
    let mut server = Server::new();
    let uri = "file:///tmp/diag.vcss";
    let mut input = String::new();
    input.push_str(&request(1, "initialize", json!({})));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
          "uri": uri, "languageId": "vass", "version": 1,
          "text": ".a { color: $missing; }\n"
      }}),
    ));
    input.push_str(&notification(
      "textDocument/didChange",
      json!({ "textDocument": { "uri": uri, "version": 2 },
                    "contentChanges": [ { "text": ".a { color: red; }\n" } ] }),
    ));
    input.push_str(&notification(
      "textDocument/didClose",
      json!({ "textDocument": { "uri": uri } }),
    ));
    input.push_str(&request(2, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));

    let (msgs, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);
    let pubs: Vec<&Value> = msgs
      .iter()
      .filter(|m| m["method"] == "textDocument/publishDiagnostics")
      .collect();
    assert_eq!(pubs.len(), 3);
    assert_eq!(
      pubs[0]["params"]["diagnostics"].as_array().unwrap().len(),
      1,
      "error expected"
    );
    assert_eq!(
      pubs[1]["params"]["diagnostics"].as_array().unwrap().len(),
      0,
      "fixed after change"
    );
    assert_eq!(
      pubs[2]["params"]["diagnostics"].as_array().unwrap().len(),
      0,
      "cleared on close"
    );
  }

  #[test]
  fn request_before_initialize_rejected() {
    let mut server = Server::new();
    let mut input = request(
      1,
      "textDocument/hover",
      json!({
          "textDocument": { "uri": "file:///x.vcss" },
          "position": { "line": 0, "character": 0 }
      }),
    );
    input.push_str(&notification("exit", json!(null)));
    let (msgs, code) = exchange(&mut server, &input);
    assert_eq!(code, 1, "exit without shutdown must exit 1");
    assert_eq!(msgs[0]["error"]["code"], -32002);
  }

  #[test]
  fn unknown_request_returns_method_not_found() {
    let mut server = Server::new();
    let mut input = request(1, "initialize", json!({}));
    input.push_str(&request(2, "textDocument/fakeMethod", json!({})));
    input.push_str(&notification("exit", json!(null)));
    let (msgs, _) = exchange(&mut server, &input);
    assert_eq!(msgs[1]["error"]["code"], -32601);
  }

  #[test]
  fn indented_document_end_to_end() {
    let mut server = Server::new();
    let uri = "file:///tmp/indent.vass";
    let mut input = String::new();
    input.push_str(&request(1, "initialize", json!({})));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
          "uri": uri, "languageId": "vass", "version": 1,
          "text": "$c: red\n.a\n\tcolor: $c\n"
      }}),
    ));
    input.push_str(&request(
      2,
      "textDocument/hover",
      json!({
          "textDocument": { "uri": uri },
          "position": { "line": 2, "character": 12 }
      }),
    ));
    input.push_str(&request(
      3,
      "textDocument/definition",
      json!({
          "textDocument": { "uri": uri },
          "position": { "line": 2, "character": 12 }
      }),
    ));
    input.push_str(&request(
      4,
      "textDocument/formatting",
      json!({
          "textDocument": { "uri": uri }
      }),
    ));
    input.push_str(&request(5, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));

    let (msgs, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);
    let by_id = |id: u64| msgs.iter().find(|m| m["id"] == id).cloned().unwrap();
    assert!(
      by_id(2)["result"]["contents"]["value"]
        .as_str()
        .unwrap()
        .contains("$c: red")
    );
    assert_eq!(by_id(3)["result"]["range"]["start"]["line"], 0);
    // tab-indented `  color: $c` stays as-is (already 2-space here)
    let resp4 = by_id(4);
    let edits = resp4["result"].as_array().unwrap();
    assert!(edits[0]["newText"].as_str().unwrap().contains("color: $c"));
  }

  #[test]
  fn code_action_quick_fix_for_missing_use() {
    // E0011 (no @use) publishes a diagnostic with data.fix; echoing it
    // back through textDocument/codeAction yields an insert edit.
    let mut server = Server::new();
    let uri = "file:///tmp/ns.vcss";
    let mut input = String::new();
    input.push_str(&request(1, "initialize", json!({})));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
          "uri": uri, "languageId": "vass", "version": 1,
          "text": ".a { x: base.$v; }\n"
      }}),
    ));
    input.push_str(&request(2, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));

    let (msgs, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);
    let pub_msg = msgs
      .iter()
      .find(|m| m["method"] == "textDocument/publishDiagnostics")
      .expect("diagnostics published");
    let diag = pub_msg["params"]["diagnostics"].as_array().unwrap()[0].clone();
    assert_eq!(diag["code"], "E0011");
    assert_eq!(diag["data"]["fix"]["title"], "Add @use 'base';");

    // codeAction round-trip with the published diagnostic
    let mut server2 = Server::new();
    let mut input2 = String::new();
    input2.push_str(&request(1, "initialize", json!({})));
    input2.push_str(&notification("initialized", json!({})));
    input2.push_str(&request(
      2,
      "textDocument/codeAction",
      json!({
          "textDocument": { "uri": uri },
          "context": { "diagnostics": [diag] },
      }),
    ));
    input2.push_str(&request(3, "shutdown", json!(null)));
    input2.push_str(&notification("exit", json!(null)));
    let (msgs2, _) = exchange(&mut server2, &input2);
    let actions = msgs2
      .iter()
      .find(|m| m["id"] == 2)
      .expect("codeAction response")["result"]
      .as_array()
      .expect("actions array");
    assert_eq!(actions.len(), 1, "{actions:?}");
    assert_eq!(actions[0]["kind"], "quickfix");
    assert_eq!(actions[0]["title"], "Add @use 'base';");
    let edit = &actions[0]["edit"]["changes"][uri][0];
    assert_eq!(edit["newText"], "@use 'base';\n");
    assert_eq!(edit["range"]["start"]["line"], 0);
  }

  #[test]
  fn formatting_end_position_handles_newlines_and_utf16() {
    assert_eq!(document_end_position(""), (0, 0));
    assert_eq!(document_end_position("hello"), (0, 5));
    assert_eq!(document_end_position("hello\n"), (1, 0));
    assert_eq!(document_end_position("hello\r\n😀"), (1, 2));
    assert_eq!(document_end_position("বাংলা\rশেষ"), (1, 3));
  }

  #[test]
  fn formatting_request_uses_the_full_document_utf16_range() {
    let mut server = Server::new();
    let uri = "file:///tmp/unicode.vcss";
    let mut input = request(1, "initialize", json!({}));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
        "uri": uri,
        "languageId": "vcss",
        "version": 1,
        "text": ".a { content: \"😀\"; }",
      }}),
    ));
    input.push_str(&request(
      2,
      "textDocument/formatting",
      json!({
        "textDocument": { "uri": uri },
        "options": { "tabSize": 2, "insertSpaces": true }
      }),
    ));
    input.push_str(&request(3, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));
    let (messages, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);
    let edit = messages.iter().find(|m| m["id"] == 2).unwrap()["result"][0].clone();
    assert_eq!(edit["range"]["end"]["line"], 0);
    assert_eq!(edit["range"]["end"]["character"], 21);
  }

  #[test]
  fn uri_to_path_accepts_localhost_authority() {
    assert_eq!(
      uri_to_path("file://localhost/tmp/my%20dir/a.vcss"),
      Some(PathBuf::from("/tmp/my dir/a.vcss"))
    );
  }

  #[cfg(windows)]
  #[test]
  fn uri_to_path_normalizes_windows_drive_and_unc_paths() {
    assert_eq!(
      uri_to_path("file:///C:/Users/test/my%20dir/a.vcss"),
      Some(PathBuf::from("C:/Users/test/my dir/a.vcss"))
    );
    assert_eq!(
      uri_to_path("file://server/share/a.vcss"),
      Some(PathBuf::from(r"\\server\share\a.vcss"))
    );
  }

  #[test]
  fn stale_did_change_notifications_are_ignored() {
    let mut server = Server::new();
    let uri = "file:///tmp/versioned.vcss";
    let mut input = String::new();
    input.push_str(&request(1, "initialize", json!({})));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
        "uri": uri,
        "languageId": "vcss",
        "version": 2,
        "text": ".a { color: $missing; }",
      }}),
    ));
    input.push_str(&notification(
      "textDocument/didChange",
      json!({
        "textDocument": { "uri": uri, "version": 1 },
        "contentChanges": [{ "text": ".a { color: red; }" }]
      }),
    ));
    input.push_str(&request(2, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));
    let (messages, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);
    let diagnostics: Vec<_> = messages
      .iter()
      .filter(|message| message["method"] == "textDocument/publishDiagnostics")
      .collect();
    assert_eq!(
      diagnostics.len(),
      1,
      "stale change must not publish new diagnostics"
    );
    assert_eq!(
      diagnostics[0]["params"]["diagnostics"]
        .as_array()
        .unwrap()
        .len(),
      1
    );
  }

  #[test]
  fn uri_to_path_decodes() {
    assert_eq!(
      uri_to_path("file:///home/user/my%20dir/a.vcss"),
      Some(PathBuf::from("/home/user/my dir/a.vcss"))
    );
    assert_eq!(uri_to_path("untitled:Untitled-1"), None);
  }
}
) && !requested_name.starts_with('
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        let Some(doc) = self.documents.get(uri) else {
          return Ok(Value::Null);
        };
        let index = analysis::analyze(&doc.text);
        Ok(serde_json::to_value(index.doc_symbols).unwrap_or(Value::Null))
      }
      "textDocument/formatting" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        let Some(doc) = self.documents.get(uri) else {
          return Ok(Value::Null);
        };
        let braces = !uri.ends_with(".vass");
        let formatted = format::format_source(&doc.text, braces);
        if formatted == doc.text {
          return Ok(Value::Null);
        }
        let (last_line, last_character) = document_end_position(&doc.text);
        Ok(json!([{
            "range": {
                "start": { "line": 0, "character": 0 },
                "end": { "line": last_line, "character": last_character },
            },
            "newText": formatted,
        }]))
      }
      "textDocument/codeAction" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        Ok(self.code_actions(uri, &params["context"]))
      }
      _ => Err((
        rpc::codes::METHOD_NOT_FOUND,
        format!("method not found: {method}"),
      )),
    }
  }

  /// Turn vass diagnostics carrying `data.fix` into LSP quick fixes
  /// (editor lightbulb actions). The fix shape comes from `diag.rs`:
  /// `{ title, replace }` replaces the diagnostic's range, or
  /// `{ title, insert: { line, character, text } }` inserts at a spot.
  fn code_actions(&self, uri: &str, context: &Value) -> Value {
    let Some(diags) = context["diagnostics"].as_array() else {
      return Value::Array(Vec::new());
    };
    let actions: Vec<Value> = diags
      .iter()
      .filter(|d| d["source"].as_str() == Some("vass"))
      .filter_map(|d| {
        let fix = &d["data"]["fix"];
        if fix.is_null() {
          return None;
        }
        let title = fix["title"].as_str()?;
        let (range, new_text) = if let Some(text) = fix["replace"].as_str() {
          (d["range"].clone(), json!(text))
        } else {
          let ins = fix.get("insert")?;
          let line = ins["line"].as_u64().unwrap_or(0) as u32;
          let ch = ins["character"].as_u64().unwrap_or(0) as u32;
          let text = ins["text"].as_str()?;
          (
            json!({
                "start": { "line": line, "character": ch },
                "end": { "line": line, "character": ch },
            }),
            json!(text),
          )
        };
        Some(json!({
            "title": title,
            "kind": "quickfix",
            "diagnostics": [d],
            "edit": { "changes": { uri: [{ "range": range, "newText": new_text }] } },
        }))
      })
      .collect();
    Value::Array(actions)
  }

  fn initialize(&mut self) -> Value {
    self.initialized = true;
    json!({
        "capabilities": {
            "positionEncoding": "utf-16",
            "textDocumentSync": {
                "openClose": true,
                "change": 1, // Full
            },
            "completionProvider": {
                "triggerCharacters": ["$", ".", "@", "-"],
                "resolveProvider": false,
            },
            "hoverProvider": true,
            "definitionProvider": true,
            "documentSymbolProvider": true,
            "documentFormattingProvider": true,
            "codeActionProvider": true,
        },
        "serverInfo": {
            "name": "vass-lsp-server",
            "version": env!("CARGO_PKG_VERSION"),
        }
    })
  }

  fn doc_syntax_is_indented(uri: &str) -> bool {
    uri.ends_with(".vass")
  }

  fn compute_diagnostics(&self, uri: &str) -> Vec<Value> {
    let Some(doc) = self.documents.get(uri) else {
      return Vec::new();
    };
    let path = uri_to_path(uri);
    diag::compute(&doc.text, path.as_deref())
  }

  fn publish_diagnostics(&self, uri: &str, output: &mut dyn Write) -> std::io::Result<()> {
    let diagnostics = self.compute_diagnostics(uri);
    let msg = rpc::notification(
      "textDocument/publishDiagnostics",
      json!({ "uri": uri, "diagnostics": diagnostics }),
    );
    rpc::write_message(output, &msg)
  }

  fn did_open(&mut self, params: &Value, output: &mut dyn Write) -> std::io::Result<()> {
    let td = &params["textDocument"];
    let uri = td["uri"].as_str().unwrap_or("").to_string();
    let text = td["text"].as_str().unwrap_or("").to_string();
    let version = td["version"].as_i64();
    self.documents.insert(
      uri.clone(),
      Document {
        text,
        _version: version,
      },
    );
    self.publish_diagnostics(&uri, output)
  }

  fn did_change(&mut self, params: &Value, output: &mut dyn Write) -> std::io::Result<()> {
    let uri = params["textDocument"]["uri"]
      .as_str()
      .unwrap_or("")
      .to_string();
    let version = params["textDocument"]["version"].as_i64();
    // full sync: take the last content change's text
    let Some(changes) = params["contentChanges"].as_array() else {
      return Ok(());
    };
    let Some(last) = changes.last() else {
      return Ok(());
    };
    let Some(text) = last["text"].as_str() else {
      return Ok(());
    };
    if let Some(doc) = self.documents.get_mut(&uri) {
      // LSP document versions must move forward. Ignore delayed or duplicate
      // notifications so stale editor state cannot replace newer content.
      if let (Some(incoming), Some(current)) = (version, doc._version)
        && incoming <= current
      {
        return Ok(());
      }
      doc.text = text.to_string();
      doc._version = version;
    } else {
      return Ok(());
    }
    self.publish_diagnostics(&uri, output)
  }

  fn did_close(&mut self, params: &Value, output: &mut dyn Write) -> std::io::Result<()> {
    let uri = params["textDocument"]["uri"]
      .as_str()
      .unwrap_or("")
      .to_string();
    self.documents.remove(&uri);
    let msg = rpc::notification(
      "textDocument/publishDiagnostics",
      json!({ "uri": uri, "diagnostics": [] }),
    );
    rpc::write_message(output, &msg)
  }

  fn definition(&self, uri: &str, line: u32, character: u32) -> Value {
    let Some(doc) = self.documents.get(uri) else {
      return Value::Null;
    };
    let index: Index = analysis::analyze(&doc.text);
    let Some((word, _start, _end)) = analysis::word_at(&doc.text, line, character) else {
      return Value::Null;
    };
    let target = if let Some(name) = word.strip_prefix('$') {
      index
        .symbols
        .iter()
        .find(|s| s.kind == analysis::SymbolKind::Variable && s.name == name)
    } else {
      index.symbols.iter().find(|s| {
        s.name == word
          && (s.kind == analysis::SymbolKind::Mixin || s.kind == analysis::SymbolKind::Function)
      })
    };
    match target {
      Some(s) => {
        let name_len = s.name.encode_utf16().count() as u32;
        json!({
            "uri": uri,
            "range": {
                "start": { "line": s.line, "character": s.col },
                "end": { "line": s.line, "character": s.col + name_len },
            },
        })
      }
      None => Value::Null,
    }
  }
}

/// Outcome of handling one message
pub enum Flow {
  /// Keep serving
  Continue,
  /// Stop with the given exit code
  Exit(i32),
}

/// Run the LSP server over stdio with buffered output.
///
/// Creates a `BufWriter` around stdout so each `Content-Length` frame is
/// written efficiently, then runs the server request loop. The writer is
/// dropped (and thus flushed) before this function returns, so no buffered
/// LSP output is lost on exit.
///
/// Returns the process exit code: `0` after a proper `shutdown` + `exit`,
/// `1` otherwise.
pub fn run_stdio() -> i32 {
  let stdin = std::io::stdin();
  let stdout = std::io::stdout();
  let mut reader = stdin.lock();
  let mut writer = BufWriter::new(stdout.lock());
  let mut server = Server::new();
  let code = server.run(&mut reader, &mut writer);
  // `writer` is dropped here, flushing any buffered output before returning.
  code
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::io::BufReader;

  fn exchange(server: &mut Server, input: &str) -> (Vec<Value>, i32) {
    let mut out: Vec<u8> = Vec::new();
    let code = server.run(&mut BufReader::new(input.as_bytes()), &mut out);
    let text = String::from_utf8(out).unwrap();
    let msgs: Vec<Value> = text
      .split("Content-Length:")
      .skip(1)
      .filter_map(|part| {
        let body = part.split("\r\n\r\n").nth(1)?;
        serde_json::from_str(body).ok()
      })
      .collect();
    (msgs, code)
  }

  fn request(id: u64, method: &str, params: Value) -> String {
    rpc::write_message(
      &mut Vec::new(),
      &json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }),
    )
    .unwrap();
    // rebuild framing manually for the raw string test helper
    let msg = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
    let body = serde_json::to_string(&msg).unwrap();
    format!("Content-Length: {}\r\n\r\n{}", body.len(), body)
  }

  fn notification(method: &str, params: Value) -> String {
    let msg = json!({ "jsonrpc": "2.0", "method": method, "params": params });
    let body = serde_json::to_string(&msg).unwrap();
    format!("Content-Length: {}\r\n\r\n{}", body.len(), body)
  }

  #[test]
  fn full_session_vcss() {
    let mut server = Server::new();
    let uri = "file:///tmp/lsp_test.vcss";
    let mut input = String::new();
    input.push_str(&request(1, "initialize", json!({ "capabilities": {} })));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
          "uri": uri, "languageId": "vass", "version": 1,
          "text": "$accent: #e63946;\n.a { color: $accent; }\n"
      }}),
    ));
    input.push_str(&request(
      2,
      "textDocument/completion",
      json!({
          "textDocument": { "uri": uri },
          "position": { "line": 1, "character": 18 }
      }),
    ));
    input.push_str(&request(
      3,
      "textDocument/hover",
      json!({
          "textDocument": { "uri": uri },
          "position": { "line": 1, "character": 17 }
      }),
    ));
    input.push_str(&request(
      4,
      "textDocument/definition",
      json!({
          "textDocument": { "uri": uri },
          "position": { "line": 1, "character": 17 }
      }),
    ));
    input.push_str(&request(
      5,
      "textDocument/documentSymbol",
      json!({
          "textDocument": { "uri": uri }
      }),
    ));
    input.push_str(&request(
      6,
      "textDocument/formatting",
      json!({
          "textDocument": { "uri": uri },
          "options": { "tabSize": 2, "insertSpaces": true }
      }),
    ));
    input.push_str(&request(7, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));

    let (msgs, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);

    let by_id = |id: u64| msgs.iter().find(|m| m["id"] == id).cloned().unwrap();

    assert_eq!(by_id(1)["result"]["capabilities"]["hoverProvider"], true);
    // didOpen → publishDiagnostics with no errors
    let diags = msgs
      .iter()
      .find(|m| m["method"] == "textDocument/publishDiagnostics")
      .unwrap();
    assert_eq!(diags["params"]["diagnostics"].as_array().unwrap().len(), 0);
    // completion includes local variable
    let resp2 = by_id(2);
    let items = resp2["result"]["items"].as_array().unwrap();
    let labels: Vec<&str> = items.iter().filter_map(|i| i["label"].as_str()).collect();
    assert!(labels.contains(&"$accent"), "{labels:?}");
    // hover on $accent
    let hover = by_id(3)["result"].clone();
    assert!(
      hover["contents"]["value"]
        .as_str()
        .unwrap()
        .contains("$accent: #e63946")
    );
    // definition points at line 0
    let def = by_id(4)["result"].clone();
    assert_eq!(def["range"]["start"]["line"], 0);
    // document symbols contain .a
    let resp5 = by_id(5);
    let syms = resp5["result"].as_array().unwrap();
    assert!(syms.iter().any(|s| s["name"] == ".a"));
    // formatting produces text edit
    let resp6 = by_id(6);
    let edits = resp6["result"].as_array().unwrap();
    assert!(edits[0]["newText"].as_str().unwrap().contains(".a {"));
  }

  #[test]
  fn diagnostics_flow_and_didchange() {
    let mut server = Server::new();
    let uri = "file:///tmp/diag.vcss";
    let mut input = String::new();
    input.push_str(&request(1, "initialize", json!({})));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
          "uri": uri, "languageId": "vass", "version": 1,
          "text": ".a { color: $missing; }\n"
      }}),
    ));
    input.push_str(&notification(
      "textDocument/didChange",
      json!({ "textDocument": { "uri": uri, "version": 2 },
                    "contentChanges": [ { "text": ".a { color: red; }\n" } ] }),
    ));
    input.push_str(&notification(
      "textDocument/didClose",
      json!({ "textDocument": { "uri": uri } }),
    ));
    input.push_str(&request(2, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));

    let (msgs, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);
    let pubs: Vec<&Value> = msgs
      .iter()
      .filter(|m| m["method"] == "textDocument/publishDiagnostics")
      .collect();
    assert_eq!(pubs.len(), 3);
    assert_eq!(
      pubs[0]["params"]["diagnostics"].as_array().unwrap().len(),
      1,
      "error expected"
    );
    assert_eq!(
      pubs[1]["params"]["diagnostics"].as_array().unwrap().len(),
      0,
      "fixed after change"
    );
    assert_eq!(
      pubs[2]["params"]["diagnostics"].as_array().unwrap().len(),
      0,
      "cleared on close"
    );
  }

  #[test]
  fn request_before_initialize_rejected() {
    let mut server = Server::new();
    let mut input = request(
      1,
      "textDocument/hover",
      json!({
          "textDocument": { "uri": "file:///x.vcss" },
          "position": { "line": 0, "character": 0 }
      }),
    );
    input.push_str(&notification("exit", json!(null)));
    let (msgs, code) = exchange(&mut server, &input);
    assert_eq!(code, 1, "exit without shutdown must exit 1");
    assert_eq!(msgs[0]["error"]["code"], -32002);
  }

  #[test]
  fn unknown_request_returns_method_not_found() {
    let mut server = Server::new();
    let mut input = request(1, "initialize", json!({}));
    input.push_str(&request(2, "textDocument/fakeMethod", json!({})));
    input.push_str(&notification("exit", json!(null)));
    let (msgs, _) = exchange(&mut server, &input);
    assert_eq!(msgs[1]["error"]["code"], -32601);
  }

  #[test]
  fn indented_document_end_to_end() {
    let mut server = Server::new();
    let uri = "file:///tmp/indent.vass";
    let mut input = String::new();
    input.push_str(&request(1, "initialize", json!({})));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
          "uri": uri, "languageId": "vass", "version": 1,
          "text": "$c: red\n.a\n\tcolor: $c\n"
      }}),
    ));
    input.push_str(&request(
      2,
      "textDocument/hover",
      json!({
          "textDocument": { "uri": uri },
          "position": { "line": 2, "character": 12 }
      }),
    ));
    input.push_str(&request(
      3,
      "textDocument/definition",
      json!({
          "textDocument": { "uri": uri },
          "position": { "line": 2, "character": 12 }
      }),
    ));
    input.push_str(&request(
      4,
      "textDocument/formatting",
      json!({
          "textDocument": { "uri": uri }
      }),
    ));
    input.push_str(&request(5, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));

    let (msgs, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);
    let by_id = |id: u64| msgs.iter().find(|m| m["id"] == id).cloned().unwrap();
    assert!(
      by_id(2)["result"]["contents"]["value"]
        .as_str()
        .unwrap()
        .contains("$c: red")
    );
    assert_eq!(by_id(3)["result"]["range"]["start"]["line"], 0);
    // tab-indented `  color: $c` stays as-is (already 2-space here)
    let resp4 = by_id(4);
    let edits = resp4["result"].as_array().unwrap();
    assert!(edits[0]["newText"].as_str().unwrap().contains("color: $c"));
  }

  #[test]
  fn code_action_quick_fix_for_missing_use() {
    // E0011 (no @use) publishes a diagnostic with data.fix; echoing it
    // back through textDocument/codeAction yields an insert edit.
    let mut server = Server::new();
    let uri = "file:///tmp/ns.vcss";
    let mut input = String::new();
    input.push_str(&request(1, "initialize", json!({})));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
          "uri": uri, "languageId": "vass", "version": 1,
          "text": ".a { x: base.$v; }\n"
      }}),
    ));
    input.push_str(&request(2, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));

    let (msgs, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);
    let pub_msg = msgs
      .iter()
      .find(|m| m["method"] == "textDocument/publishDiagnostics")
      .expect("diagnostics published");
    let diag = pub_msg["params"]["diagnostics"].as_array().unwrap()[0].clone();
    assert_eq!(diag["code"], "E0011");
    assert_eq!(diag["data"]["fix"]["title"], "Add @use 'base';");

    // codeAction round-trip with the published diagnostic
    let mut server2 = Server::new();
    let mut input2 = String::new();
    input2.push_str(&request(1, "initialize", json!({})));
    input2.push_str(&notification("initialized", json!({})));
    input2.push_str(&request(
      2,
      "textDocument/codeAction",
      json!({
          "textDocument": { "uri": uri },
          "context": { "diagnostics": [diag] },
      }),
    ));
    input2.push_str(&request(3, "shutdown", json!(null)));
    input2.push_str(&notification("exit", json!(null)));
    let (msgs2, _) = exchange(&mut server2, &input2);
    let actions = msgs2
      .iter()
      .find(|m| m["id"] == 2)
      .expect("codeAction response")["result"]
      .as_array()
      .expect("actions array");
    assert_eq!(actions.len(), 1, "{actions:?}");
    assert_eq!(actions[0]["kind"], "quickfix");
    assert_eq!(actions[0]["title"], "Add @use 'base';");
    let edit = &actions[0]["edit"]["changes"][uri][0];
    assert_eq!(edit["newText"], "@use 'base';\n");
    assert_eq!(edit["range"]["start"]["line"], 0);
  }

  #[test]
  fn formatting_end_position_handles_newlines_and_utf16() {
    assert_eq!(document_end_position(""), (0, 0));
    assert_eq!(document_end_position("hello"), (0, 5));
    assert_eq!(document_end_position("hello\n"), (1, 0));
    assert_eq!(document_end_position("hello\r\n😀"), (1, 2));
    assert_eq!(document_end_position("বাংলা\rশেষ"), (1, 3));
  }

  #[test]
  fn formatting_request_uses_the_full_document_utf16_range() {
    let mut server = Server::new();
    let uri = "file:///tmp/unicode.vcss";
    let mut input = request(1, "initialize", json!({}));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
        "uri": uri,
        "languageId": "vcss",
        "version": 1,
        "text": ".a { content: \"😀\"; }",
      }}),
    ));
    input.push_str(&request(
      2,
      "textDocument/formatting",
      json!({
        "textDocument": { "uri": uri },
        "options": { "tabSize": 2, "insertSpaces": true }
      }),
    ));
    input.push_str(&request(3, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));
    let (messages, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);
    let edit = messages.iter().find(|m| m["id"] == 2).unwrap()["result"][0].clone();
    assert_eq!(edit["range"]["end"]["line"], 0);
    assert_eq!(edit["range"]["end"]["character"], 21);
  }

  #[test]
  fn uri_to_path_accepts_localhost_authority() {
    assert_eq!(
      uri_to_path("file://localhost/tmp/my%20dir/a.vcss"),
      Some(PathBuf::from("/tmp/my dir/a.vcss"))
    );
  }

  #[cfg(windows)]
  #[test]
  fn uri_to_path_normalizes_windows_drive_and_unc_paths() {
    assert_eq!(
      uri_to_path("file:///C:/Users/test/my%20dir/a.vcss"),
      Some(PathBuf::from("C:/Users/test/my dir/a.vcss"))
    );
    assert_eq!(
      uri_to_path("file://server/share/a.vcss"),
      Some(PathBuf::from(r"\\server\share\a.vcss"))
    );
  }

  #[test]
  fn stale_did_change_notifications_are_ignored() {
    let mut server = Server::new();
    let uri = "file:///tmp/versioned.vcss";
    let mut input = String::new();
    input.push_str(&request(1, "initialize", json!({})));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
        "uri": uri,
        "languageId": "vcss",
        "version": 2,
        "text": ".a { color: $missing; }",
      }}),
    ));
    input.push_str(&notification(
      "textDocument/didChange",
      json!({
        "textDocument": { "uri": uri, "version": 1 },
        "contentChanges": [{ "text": ".a { color: red; }" }]
      }),
    ));
    input.push_str(&request(2, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));
    let (messages, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);
    let diagnostics: Vec<_> = messages
      .iter()
      .filter(|message| message["method"] == "textDocument/publishDiagnostics")
      .collect();
    assert_eq!(
      diagnostics.len(),
      1,
      "stale change must not publish new diagnostics"
    );
    assert_eq!(
      diagnostics[0]["params"]["diagnostics"]
        .as_array()
        .unwrap()
        .len(),
      1
    );
  }

  #[test]
  fn uri_to_path_decodes() {
    assert_eq!(
      uri_to_path("file:///home/user/my%20dir/a.vcss"),
      Some(PathBuf::from("/home/user/my dir/a.vcss"))
    );
    assert_eq!(uri_to_path("untitled:Untitled-1"), None);
  }
}
) {
    return index
      .symbols
      .iter()
      .find(|symbol| symbol.kind == analysis::SymbolKind::Variable && symbol.name == name)
      .map(|symbol| (symbol.line, symbol.col.saturating_sub(1)));
  }

  index
    .symbols
    .iter()
    .find(|symbol| {
      symbol.name == identifier
        && matches!(
          symbol.kind,
          analysis::SymbolKind::Mixin | analysis::SymbolKind::Function
        )
    })
    .map(|symbol| (symbol.line, symbol.col))
}

/// Determine whether a document declares an identifier tracked by VASS.
fn declares_identifier(source: &str, identifier: &str) -> bool {
  declaration_position(source, identifier).is_some()
}

/// Parse a function or mixin signature into LSP parameter objects.
fn signature_parameters(signature: &str) -> Vec<Value> {
  let Some(open) = signature.find('(') else {
    return Vec::new();
  };
  let Some(close) = signature.rfind(')') else {
    return Vec::new();
  };
  if close <= open + 1 {
    return Vec::new();
  }

  signature[open + 1..close]
    .split(',')
    .map(str::trim)
    .filter(|parameter| !parameter.is_empty())
    .map(|parameter| json!({ "label": parameter }))
    .collect()
}

/// Count commas at the current call depth to identify the active parameter.
fn active_parameter_count(text: &str) -> u32 {
  let mut depth = 0i32;
  let mut quote: Option<char> = None;
  let mut escaped = false;
  let mut commas = 0u32;

  for scalar in text.chars() {
    if let Some(delimiter) = quote {
      if escaped {
        escaped = false;
      } else if scalar == '\\' {
        escaped = true;
      } else if scalar == delimiter {
        quote = None;
      }
      continue;
    }
    match scalar {
      '"' | '\'' => quote = Some(scalar),
      '(' | '[' => depth += 1,
      ')' | ']' => depth -= 1,
      ',' if depth == 0 => commas = commas.saturating_add(1),
      _ => {}
    }
  }
  commas
}

/// Convert a source line into an LSP range covering all of its UTF-16 text.
fn line_range(source: &str, line: u32) -> Value {
  let text = analysis::line_text_at(source, line).unwrap_or("");
  lsp_range(line, 0, line, text.encode_utf16().count() as u32)
}

/// Return line-based folding ranges for braced and indented source.
fn compute_folding_ranges(source: &str) -> Vec<Value> {
  let lines: Vec<&str> = source.split('\n').collect();
  let has_braces = lines.iter().any(|line| line.contains('{'));
  let mut ranges = Vec::new();

  if has_braces {
    let mut stack: Vec<u32> = Vec::new();
    let mut quote: Option<char> = None;
    let mut block_comment = false;

    for (line_number, line) in lines.iter().enumerate() {
      let mut chars = line.chars().peekable();
      while let Some(scalar) = chars.next() {
        if block_comment {
          if scalar == '*' && chars.peek() == Some(&'/') {
            chars.next();
            block_comment = false;
          }
          continue;
        }
        if let Some(delimiter) = quote {
          if scalar == '\\' {
            chars.next();
          } else if scalar == delimiter {
            quote = None;
          }
          continue;
        }
        match scalar {
          '"' | '\'' => quote = Some(scalar),
          '/' if chars.peek() == Some(&'/') => break,
          '/' if chars.peek() == Some(&'*') => {
            chars.next();
            block_comment = true;
          }
          '{' if chars.peek() == Some(&'#') => {
            chars.next();
          }
          '{' => stack.push(line_number as u32),
          '}' => {
            if let Some(start) = stack.pop()
              && line_number as u32 > start
            {
              ranges.push(json!({
                "startLine": start,
                "endLine": line_number as u32,
                "kind": "region"
              }));
            }
          }
          _ => {}
        }
      }
    }
  } else {
    let mut stack: Vec<(u32, usize)> = Vec::new();
    for (line_number, line) in lines.iter().enumerate() {
      let trimmed = line.trim();
      if trimmed.is_empty() || trimmed.starts_with("//") || trimmed.starts_with("/*") {
        continue;
      }
      let indent = line
        .chars()
        .take_while(|scalar| *scalar == ' ' || *scalar == '\t')
        .map(|scalar| if scalar == '\t' { 2usize } else { 1usize })
        .sum::<usize>();

      while let Some((start, parent_indent)) = stack.last().copied() {
        if indent <= parent_indent {
          stack.pop();
          if line_number as u32 > start {
            ranges.push(json!({
              "startLine": start,
              "endLine": line_number as u32 - 1,
              "kind": "region"
            }));
          }
        } else {
          break;
        }
      }
      stack.push((line_number as u32, indent));
    }

    let final_line = lines.len().saturating_sub(1) as u32;
    while let Some((start, _)) = stack.pop() {
      if final_line > start {
        ranges.push(json!({
          "startLine": start,
          "endLine": final_line,
          "kind": "region"
        }));
      }
    }
  }

  ranges.sort_by_key(|range| {
    (
      range["startLine"].as_u64().unwrap_or(0),
      range["endLine"].as_u64().unwrap_or(0)
    )
  });
  ranges
}

/// Create a nested SelectionRange chain from a word, line and document.
fn selection_range_for_position(source: &str, line: u32, character: u32) -> Value {
  let full_end = document_end_position(source);
  let document_range = lsp_range(0, 0, full_end.0, full_end.1);
  let line_selection = json!({
    "range": line_range(source, line),
    "parent": { "range": document_range }
  });

  if let Some((_word, start, end)) = analysis::word_at(source, line, character) {
    json!({
      "range": lsp_range(line, start, line, end),
      "parent": line_selection
    })
  } else {
    line_selection
  }
}

/// Return the UTF-16 LSP position immediately after the final document character.
/// Handles LF, CRLF, lone CR, and non-BMP characters.
fn document_end_position(text: &str) -> (u32, u32) {
  let bytes = text.as_bytes();
  let mut line = 0usize;
  let mut line_start = 0usize;
  let mut index = 0usize;
  while index < bytes.len() {
    match bytes[index] {
      b'\r' => {
        line += 1;
        if bytes.get(index + 1) == Some(&b'\n') {
          index += 1;
        }
        line_start = index + 1;
      }
      b'\n' => {
        line += 1;
        line_start = index + 1;
      }
      _ => {}
    }
    index += 1;
  }
  let last_line = &text[line_start..];
  (
    line.min(u32::MAX as usize) as u32,
    last_line.encode_utf16().count().min(u32::MAX as usize) as u32,
  )
}
/// Convert a file URI into a native filesystem path.
pub fn uri_to_path(uri: &str) -> Option<PathBuf> {
  let rest = uri.strip_prefix("file://")?;
  let (authority, uri_path) = if rest.starts_with('/') {
    ("", rest)
  } else {
    let separator = rest.find('/')?;
    let (authority, _) = rest.split_at(separator);
    (authority, &rest[separator..])
  };
  let decoded = percent_decode(uri_path);

  if !authority.is_empty() && !authority.eq_ignore_ascii_case("localhost") {
    #[cfg(windows)]
    {
      let share = decoded.trim_start_matches('/').replace('/', "\\");
      return Some(PathBuf::from(format!("\\\\{authority}\\{share}")));
    }
    #[cfg(not(windows))]
    {
      let share = decoded.trim_start_matches('/');
      return Some(PathBuf::from(format!("//{authority}/{share}")));
    }
  }

  #[cfg(windows)]
  let decoded = {
    let bytes = decoded.as_bytes();
    if bytes.len() >= 3 && bytes[0] == b'/' && bytes[1].is_ascii_alphabetic() && bytes[2] == b':' {
      decoded[1..].to_string()
    } else {
      decoded
    }
  };

  Some(PathBuf::from(decoded))
}

/// Percent-decode a URI path component (UTF-8, lossy on bad escapes)
fn percent_decode(s: &str) -> String {
  let b = s.as_bytes();
  let mut out = Vec::with_capacity(b.len());
  let mut i = 0;
  while i < b.len() {
    if b[i] == b'%' && i + 2 < b.len() {
      let hex = std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or("");
      if let Ok(v) = u8::from_str_radix(hex, 16) {
        out.push(v);
        i += 3;
        continue;
      }
    }
    out.push(b[i]);
    i += 1;
  }
  String::from_utf8_lossy(&out).into_owned()
}

struct Document {
  text: String,
  _version: Option<i64>,
}

/// The VASS language server.
pub struct Server {
  documents: HashMap<String, Document>,
  initialized: bool,
  shutdown_requested: bool,
}

impl Default for Server {
  fn default() -> Self {
    Self::new()
  }
}

impl Server {
  /// Create a new server instance
  pub fn new() -> Self {
    Self {
      documents: HashMap::new(),
      initialized: false,
      shutdown_requested: false,
    }
  }

  /// Run the request loop until `exit`. Returns the process exit code:
  /// 0 after a proper `shutdown` + `exit`, 1 otherwise.
  pub fn run(&mut self, input: &mut dyn BufRead, output: &mut dyn Write) -> i32 {
    loop {
      let raw = match rpc::read_message(input) {
        Ok(Some(m)) => m,
        Ok(None) => return if self.shutdown_requested { 0 } else { 1 },
        Err(e) => {
          tracing::error!("read error: {e}");
          return 1;
        }
      };
      let msg: Value = match serde_json::from_str(&raw) {
        Ok(v) => v,
        Err(e) => {
          tracing::error!("malformed message: {e}");
          continue;
        }
      };
      match self.handle(&msg, output) {
        Ok(Flow::Continue) => {}
        Ok(Flow::Exit(code)) => return code,
        Err(e) => {
          tracing::error!("handler error: {e}");
        }
      }
    }
  }

  /// Handle one incoming message; public for tests.
  pub fn handle(&mut self, msg: &Value, output: &mut dyn Write) -> std::io::Result<Flow> {
    let method = msg["method"].as_str().unwrap_or("");
    let has_id = msg.get("id").is_some_and(|v| !v.is_null());

    if has_id {
      let id = msg["id"].clone();
      if !self.initialized && method != "initialize" {
        let resp = rpc::response_err(
          id,
          rpc::codes::SERVER_NOT_INITIALIZED,
          "server not initialized",
        );
        return rpc::write_message(output, &resp).map(|_| Flow::Continue);
      }
      let result = self.handle_request(method, &msg["params"]);
      let resp = match result {
        Ok(v) => rpc::response_ok(id, v),
        Err((code, message)) => rpc::response_err(id, code, &message),
      };
      rpc::write_message(output, &resp)?;
      if method == "shutdown" {
        self.shutdown_requested = true;
      }
      return Ok(Flow::Continue);
    }

    // notifications
    match method {
      "initialize" => {} // not allowed as notification; ignore
      "initialized" => self.initialized = true,
      "exit" => {
        return Ok(Flow::Exit(if self.shutdown_requested { 0 } else { 1 }));
      }
      "textDocument/didOpen" => self.did_open(&msg["params"], output)?,
      "textDocument/didChange" => self.did_change(&msg["params"], output)?,
      "textDocument/didClose" => self.did_close(&msg["params"], output)?,
      "textDocument/didSave" => {}
      m if m.starts_with("$/") => {}
      _ => {}
    }
    Ok(Flow::Continue)
  }

  fn handle_request(&mut self, method: &str, params: &Value) -> Result<Value, (i64, String)> {
    match method {
      "initialize" => Ok(self.initialize()),
      "shutdown" => Ok(Value::Null),
      "textDocument/completion" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        let line = params["position"]["line"].as_u64().unwrap_or(0) as u32;
        let character = params["position"]["character"].as_u64().unwrap_or(0) as u32;
        let Some(doc) = self.documents.get(uri) else {
          return Ok(Value::Null);
        };
        let index = analysis::analyze(&doc.text);
        let items = completion::completions(&index, &doc.text, line, character);
        Ok(json!({ "isIncomplete": false, "items": items }))
      }
      "textDocument/hover" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        let line = params["position"]["line"].as_u64().unwrap_or(0) as u32;
        let character = params["position"]["character"].as_u64().unwrap_or(0) as u32;
        let Some(doc) = self.documents.get(uri) else {
          return Ok(Value::Null);
        };
        let index = analysis::analyze(&doc.text);
        Ok(completion::hover(&index, &doc.text, line, character).unwrap_or(Value::Null))
      }
      "textDocument/definition" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        let line = params["position"]["line"].as_u64().unwrap_or(0) as u32;
        let character = params["position"]["character"].as_u64().unwrap_or(0) as u32;
        Ok(self.definition(uri, line, character))
      }
      "textDocument/documentSymbol" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        let Some(doc) = self.documents.get(uri) else {
          return Ok(Value::Null);
        };
        let index = analysis::analyze(&doc.text);
        Ok(serde_json::to_value(index.doc_symbols).unwrap_or(Value::Null))
      }
      "textDocument/formatting" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        let Some(doc) = self.documents.get(uri) else {
          return Ok(Value::Null);
        };
        let braces = !uri.ends_with(".vass");
        let formatted = format::format_source(&doc.text, braces);
        if formatted == doc.text {
          return Ok(Value::Null);
        }
        let (last_line, last_character) = document_end_position(&doc.text);
        Ok(json!([{
            "range": {
                "start": { "line": 0, "character": 0 },
                "end": { "line": last_line, "character": last_character },
            },
            "newText": formatted,
        }]))
      }
      "textDocument/codeAction" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        Ok(self.code_actions(uri, &params["context"]))
      }
      _ => Err((
        rpc::codes::METHOD_NOT_FOUND,
        format!("method not found: {method}"),
      )),
    }
  }

  /// Turn vass diagnostics carrying `data.fix` into LSP quick fixes
  /// (editor lightbulb actions). The fix shape comes from `diag.rs`:
  /// `{ title, replace }` replaces the diagnostic's range, or
  /// `{ title, insert: { line, character, text } }` inserts at a spot.
  fn code_actions(&self, uri: &str, context: &Value) -> Value {
    let Some(diags) = context["diagnostics"].as_array() else {
      return Value::Array(Vec::new());
    };
    let actions: Vec<Value> = diags
      .iter()
      .filter(|d| d["source"].as_str() == Some("vass"))
      .filter_map(|d| {
        let fix = &d["data"]["fix"];
        if fix.is_null() {
          return None;
        }
        let title = fix["title"].as_str()?;
        let (range, new_text) = if let Some(text) = fix["replace"].as_str() {
          (d["range"].clone(), json!(text))
        } else {
          let ins = fix.get("insert")?;
          let line = ins["line"].as_u64().unwrap_or(0) as u32;
          let ch = ins["character"].as_u64().unwrap_or(0) as u32;
          let text = ins["text"].as_str()?;
          (
            json!({
                "start": { "line": line, "character": ch },
                "end": { "line": line, "character": ch },
            }),
            json!(text),
          )
        };
        Some(json!({
            "title": title,
            "kind": "quickfix",
            "diagnostics": [d],
            "edit": { "changes": { uri: [{ "range": range, "newText": new_text }] } },
        }))
      })
      .collect();
    Value::Array(actions)
  }

  fn initialize(&mut self) -> Value {
    self.initialized = true;
    json!({
        "capabilities": {
            "positionEncoding": "utf-16",
            "textDocumentSync": {
                "openClose": true,
                "change": 1, // Full
            },
            "completionProvider": {
                "triggerCharacters": ["$", ".", "@", "-"],
                "resolveProvider": false,
            },
            "hoverProvider": true,
            "definitionProvider": true,
            "documentSymbolProvider": true,
            "documentFormattingProvider": true,
            "codeActionProvider": true,
        },
        "serverInfo": {
            "name": "vass-lsp-server",
            "version": env!("CARGO_PKG_VERSION"),
        }
    })
  }

  fn doc_syntax_is_indented(uri: &str) -> bool {
    uri.ends_with(".vass")
  }

  fn compute_diagnostics(&self, uri: &str) -> Vec<Value> {
    let Some(doc) = self.documents.get(uri) else {
      return Vec::new();
    };
    let path = uri_to_path(uri);
    diag::compute(&doc.text, path.as_deref())
  }

  fn publish_diagnostics(&self, uri: &str, output: &mut dyn Write) -> std::io::Result<()> {
    let diagnostics = self.compute_diagnostics(uri);
    let msg = rpc::notification(
      "textDocument/publishDiagnostics",
      json!({ "uri": uri, "diagnostics": diagnostics }),
    );
    rpc::write_message(output, &msg)
  }

  fn did_open(&mut self, params: &Value, output: &mut dyn Write) -> std::io::Result<()> {
    let td = &params["textDocument"];
    let uri = td["uri"].as_str().unwrap_or("").to_string();
    let text = td["text"].as_str().unwrap_or("").to_string();
    let version = td["version"].as_i64();
    self.documents.insert(
      uri.clone(),
      Document {
        text,
        _version: version,
      },
    );
    self.publish_diagnostics(&uri, output)
  }

  fn did_change(&mut self, params: &Value, output: &mut dyn Write) -> std::io::Result<()> {
    let uri = params["textDocument"]["uri"]
      .as_str()
      .unwrap_or("")
      .to_string();
    let version = params["textDocument"]["version"].as_i64();
    // full sync: take the last content change's text
    let Some(changes) = params["contentChanges"].as_array() else {
      return Ok(());
    };
    let Some(last) = changes.last() else {
      return Ok(());
    };
    let Some(text) = last["text"].as_str() else {
      return Ok(());
    };
    if let Some(doc) = self.documents.get_mut(&uri) {
      // LSP document versions must move forward. Ignore delayed or duplicate
      // notifications so stale editor state cannot replace newer content.
      if let (Some(incoming), Some(current)) = (version, doc._version)
        && incoming <= current
      {
        return Ok(());
      }
      doc.text = text.to_string();
      doc._version = version;
    } else {
      return Ok(());
    }
    self.publish_diagnostics(&uri, output)
  }

  fn did_close(&mut self, params: &Value, output: &mut dyn Write) -> std::io::Result<()> {
    let uri = params["textDocument"]["uri"]
      .as_str()
      .unwrap_or("")
      .to_string();
    self.documents.remove(&uri);
    let msg = rpc::notification(
      "textDocument/publishDiagnostics",
      json!({ "uri": uri, "diagnostics": [] }),
    );
    rpc::write_message(output, &msg)
  }

  fn definition(&self, uri: &str, line: u32, character: u32) -> Value {
    let Some(doc) = self.documents.get(uri) else {
      return Value::Null;
    };
    let index: Index = analysis::analyze(&doc.text);
    let Some((word, _start, _end)) = analysis::word_at(&doc.text, line, character) else {
      return Value::Null;
    };
    let target = if let Some(name) = word.strip_prefix('$') {
      index
        .symbols
        .iter()
        .find(|s| s.kind == analysis::SymbolKind::Variable && s.name == name)
    } else {
      index.symbols.iter().find(|s| {
        s.name == word
          && (s.kind == analysis::SymbolKind::Mixin || s.kind == analysis::SymbolKind::Function)
      })
    };
    match target {
      Some(s) => {
        let name_len = s.name.encode_utf16().count() as u32;
        json!({
            "uri": uri,
            "range": {
                "start": { "line": s.line, "character": s.col },
                "end": { "line": s.line, "character": s.col + name_len },
            },
        })
      }
      None => Value::Null,
    }
  }
}

/// Outcome of handling one message
pub enum Flow {
  /// Keep serving
  Continue,
  /// Stop with the given exit code
  Exit(i32),
}

/// Run the LSP server over stdio with buffered output.
///
/// Creates a `BufWriter` around stdout so each `Content-Length` frame is
/// written efficiently, then runs the server request loop. The writer is
/// dropped (and thus flushed) before this function returns, so no buffered
/// LSP output is lost on exit.
///
/// Returns the process exit code: `0` after a proper `shutdown` + `exit`,
/// `1` otherwise.
pub fn run_stdio() -> i32 {
  let stdin = std::io::stdin();
  let stdout = std::io::stdout();
  let mut reader = stdin.lock();
  let mut writer = BufWriter::new(stdout.lock());
  let mut server = Server::new();
  let code = server.run(&mut reader, &mut writer);
  // `writer` is dropped here, flushing any buffered output before returning.
  code
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::io::BufReader;

  fn exchange(server: &mut Server, input: &str) -> (Vec<Value>, i32) {
    let mut out: Vec<u8> = Vec::new();
    let code = server.run(&mut BufReader::new(input.as_bytes()), &mut out);
    let text = String::from_utf8(out).unwrap();
    let msgs: Vec<Value> = text
      .split("Content-Length:")
      .skip(1)
      .filter_map(|part| {
        let body = part.split("\r\n\r\n").nth(1)?;
        serde_json::from_str(body).ok()
      })
      .collect();
    (msgs, code)
  }

  fn request(id: u64, method: &str, params: Value) -> String {
    rpc::write_message(
      &mut Vec::new(),
      &json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }),
    )
    .unwrap();
    // rebuild framing manually for the raw string test helper
    let msg = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
    let body = serde_json::to_string(&msg).unwrap();
    format!("Content-Length: {}\r\n\r\n{}", body.len(), body)
  }

  fn notification(method: &str, params: Value) -> String {
    let msg = json!({ "jsonrpc": "2.0", "method": method, "params": params });
    let body = serde_json::to_string(&msg).unwrap();
    format!("Content-Length: {}\r\n\r\n{}", body.len(), body)
  }

  #[test]
  fn full_session_vcss() {
    let mut server = Server::new();
    let uri = "file:///tmp/lsp_test.vcss";
    let mut input = String::new();
    input.push_str(&request(1, "initialize", json!({ "capabilities": {} })));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
          "uri": uri, "languageId": "vass", "version": 1,
          "text": "$accent: #e63946;\n.a { color: $accent; }\n"
      }}),
    ));
    input.push_str(&request(
      2,
      "textDocument/completion",
      json!({
          "textDocument": { "uri": uri },
          "position": { "line": 1, "character": 18 }
      }),
    ));
    input.push_str(&request(
      3,
      "textDocument/hover",
      json!({
          "textDocument": { "uri": uri },
          "position": { "line": 1, "character": 17 }
      }),
    ));
    input.push_str(&request(
      4,
      "textDocument/definition",
      json!({
          "textDocument": { "uri": uri },
          "position": { "line": 1, "character": 17 }
      }),
    ));
    input.push_str(&request(
      5,
      "textDocument/documentSymbol",
      json!({
          "textDocument": { "uri": uri }
      }),
    ));
    input.push_str(&request(
      6,
      "textDocument/formatting",
      json!({
          "textDocument": { "uri": uri },
          "options": { "tabSize": 2, "insertSpaces": true }
      }),
    ));
    input.push_str(&request(7, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));

    let (msgs, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);

    let by_id = |id: u64| msgs.iter().find(|m| m["id"] == id).cloned().unwrap();

    assert_eq!(by_id(1)["result"]["capabilities"]["hoverProvider"], true);
    // didOpen → publishDiagnostics with no errors
    let diags = msgs
      .iter()
      .find(|m| m["method"] == "textDocument/publishDiagnostics")
      .unwrap();
    assert_eq!(diags["params"]["diagnostics"].as_array().unwrap().len(), 0);
    // completion includes local variable
    let resp2 = by_id(2);
    let items = resp2["result"]["items"].as_array().unwrap();
    let labels: Vec<&str> = items.iter().filter_map(|i| i["label"].as_str()).collect();
    assert!(labels.contains(&"$accent"), "{labels:?}");
    // hover on $accent
    let hover = by_id(3)["result"].clone();
    assert!(
      hover["contents"]["value"]
        .as_str()
        .unwrap()
        .contains("$accent: #e63946")
    );
    // definition points at line 0
    let def = by_id(4)["result"].clone();
    assert_eq!(def["range"]["start"]["line"], 0);
    // document symbols contain .a
    let resp5 = by_id(5);
    let syms = resp5["result"].as_array().unwrap();
    assert!(syms.iter().any(|s| s["name"] == ".a"));
    // formatting produces text edit
    let resp6 = by_id(6);
    let edits = resp6["result"].as_array().unwrap();
    assert!(edits[0]["newText"].as_str().unwrap().contains(".a {"));
  }

  #[test]
  fn diagnostics_flow_and_didchange() {
    let mut server = Server::new();
    let uri = "file:///tmp/diag.vcss";
    let mut input = String::new();
    input.push_str(&request(1, "initialize", json!({})));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
          "uri": uri, "languageId": "vass", "version": 1,
          "text": ".a { color: $missing; }\n"
      }}),
    ));
    input.push_str(&notification(
      "textDocument/didChange",
      json!({ "textDocument": { "uri": uri, "version": 2 },
                    "contentChanges": [ { "text": ".a { color: red; }\n" } ] }),
    ));
    input.push_str(&notification(
      "textDocument/didClose",
      json!({ "textDocument": { "uri": uri } }),
    ));
    input.push_str(&request(2, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));

    let (msgs, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);
    let pubs: Vec<&Value> = msgs
      .iter()
      .filter(|m| m["method"] == "textDocument/publishDiagnostics")
      .collect();
    assert_eq!(pubs.len(), 3);
    assert_eq!(
      pubs[0]["params"]["diagnostics"].as_array().unwrap().len(),
      1,
      "error expected"
    );
    assert_eq!(
      pubs[1]["params"]["diagnostics"].as_array().unwrap().len(),
      0,
      "fixed after change"
    );
    assert_eq!(
      pubs[2]["params"]["diagnostics"].as_array().unwrap().len(),
      0,
      "cleared on close"
    );
  }

  #[test]
  fn request_before_initialize_rejected() {
    let mut server = Server::new();
    let mut input = request(
      1,
      "textDocument/hover",
      json!({
          "textDocument": { "uri": "file:///x.vcss" },
          "position": { "line": 0, "character": 0 }
      }),
    );
    input.push_str(&notification("exit", json!(null)));
    let (msgs, code) = exchange(&mut server, &input);
    assert_eq!(code, 1, "exit without shutdown must exit 1");
    assert_eq!(msgs[0]["error"]["code"], -32002);
  }

  #[test]
  fn unknown_request_returns_method_not_found() {
    let mut server = Server::new();
    let mut input = request(1, "initialize", json!({}));
    input.push_str(&request(2, "textDocument/fakeMethod", json!({})));
    input.push_str(&notification("exit", json!(null)));
    let (msgs, _) = exchange(&mut server, &input);
    assert_eq!(msgs[1]["error"]["code"], -32601);
  }

  #[test]
  fn indented_document_end_to_end() {
    let mut server = Server::new();
    let uri = "file:///tmp/indent.vass";
    let mut input = String::new();
    input.push_str(&request(1, "initialize", json!({})));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
          "uri": uri, "languageId": "vass", "version": 1,
          "text": "$c: red\n.a\n\tcolor: $c\n"
      }}),
    ));
    input.push_str(&request(
      2,
      "textDocument/hover",
      json!({
          "textDocument": { "uri": uri },
          "position": { "line": 2, "character": 12 }
      }),
    ));
    input.push_str(&request(
      3,
      "textDocument/definition",
      json!({
          "textDocument": { "uri": uri },
          "position": { "line": 2, "character": 12 }
      }),
    ));
    input.push_str(&request(
      4,
      "textDocument/formatting",
      json!({
          "textDocument": { "uri": uri }
      }),
    ));
    input.push_str(&request(5, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));

    let (msgs, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);
    let by_id = |id: u64| msgs.iter().find(|m| m["id"] == id).cloned().unwrap();
    assert!(
      by_id(2)["result"]["contents"]["value"]
        .as_str()
        .unwrap()
        .contains("$c: red")
    );
    assert_eq!(by_id(3)["result"]["range"]["start"]["line"], 0);
    // tab-indented `  color: $c` stays as-is (already 2-space here)
    let resp4 = by_id(4);
    let edits = resp4["result"].as_array().unwrap();
    assert!(edits[0]["newText"].as_str().unwrap().contains("color: $c"));
  }

  #[test]
  fn code_action_quick_fix_for_missing_use() {
    // E0011 (no @use) publishes a diagnostic with data.fix; echoing it
    // back through textDocument/codeAction yields an insert edit.
    let mut server = Server::new();
    let uri = "file:///tmp/ns.vcss";
    let mut input = String::new();
    input.push_str(&request(1, "initialize", json!({})));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
          "uri": uri, "languageId": "vass", "version": 1,
          "text": ".a { x: base.$v; }\n"
      }}),
    ));
    input.push_str(&request(2, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));

    let (msgs, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);
    let pub_msg = msgs
      .iter()
      .find(|m| m["method"] == "textDocument/publishDiagnostics")
      .expect("diagnostics published");
    let diag = pub_msg["params"]["diagnostics"].as_array().unwrap()[0].clone();
    assert_eq!(diag["code"], "E0011");
    assert_eq!(diag["data"]["fix"]["title"], "Add @use 'base';");

    // codeAction round-trip with the published diagnostic
    let mut server2 = Server::new();
    let mut input2 = String::new();
    input2.push_str(&request(1, "initialize", json!({})));
    input2.push_str(&notification("initialized", json!({})));
    input2.push_str(&request(
      2,
      "textDocument/codeAction",
      json!({
          "textDocument": { "uri": uri },
          "context": { "diagnostics": [diag] },
      }),
    ));
    input2.push_str(&request(3, "shutdown", json!(null)));
    input2.push_str(&notification("exit", json!(null)));
    let (msgs2, _) = exchange(&mut server2, &input2);
    let actions = msgs2
      .iter()
      .find(|m| m["id"] == 2)
      .expect("codeAction response")["result"]
      .as_array()
      .expect("actions array");
    assert_eq!(actions.len(), 1, "{actions:?}");
    assert_eq!(actions[0]["kind"], "quickfix");
    assert_eq!(actions[0]["title"], "Add @use 'base';");
    let edit = &actions[0]["edit"]["changes"][uri][0];
    assert_eq!(edit["newText"], "@use 'base';\n");
    assert_eq!(edit["range"]["start"]["line"], 0);
  }

  #[test]
  fn formatting_end_position_handles_newlines_and_utf16() {
    assert_eq!(document_end_position(""), (0, 0));
    assert_eq!(document_end_position("hello"), (0, 5));
    assert_eq!(document_end_position("hello\n"), (1, 0));
    assert_eq!(document_end_position("hello\r\n😀"), (1, 2));
    assert_eq!(document_end_position("বাংলা\rশেষ"), (1, 3));
  }

  #[test]
  fn formatting_request_uses_the_full_document_utf16_range() {
    let mut server = Server::new();
    let uri = "file:///tmp/unicode.vcss";
    let mut input = request(1, "initialize", json!({}));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
        "uri": uri,
        "languageId": "vcss",
        "version": 1,
        "text": ".a { content: \"😀\"; }",
      }}),
    ));
    input.push_str(&request(
      2,
      "textDocument/formatting",
      json!({
        "textDocument": { "uri": uri },
        "options": { "tabSize": 2, "insertSpaces": true }
      }),
    ));
    input.push_str(&request(3, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));
    let (messages, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);
    let edit = messages.iter().find(|m| m["id"] == 2).unwrap()["result"][0].clone();
    assert_eq!(edit["range"]["end"]["line"], 0);
    assert_eq!(edit["range"]["end"]["character"], 21);
  }

  #[test]
  fn uri_to_path_accepts_localhost_authority() {
    assert_eq!(
      uri_to_path("file://localhost/tmp/my%20dir/a.vcss"),
      Some(PathBuf::from("/tmp/my dir/a.vcss"))
    );
  }

  #[cfg(windows)]
  #[test]
  fn uri_to_path_normalizes_windows_drive_and_unc_paths() {
    assert_eq!(
      uri_to_path("file:///C:/Users/test/my%20dir/a.vcss"),
      Some(PathBuf::from("C:/Users/test/my dir/a.vcss"))
    );
    assert_eq!(
      uri_to_path("file://server/share/a.vcss"),
      Some(PathBuf::from(r"\\server\share\a.vcss"))
    );
  }

  #[test]
  fn stale_did_change_notifications_are_ignored() {
    let mut server = Server::new();
    let uri = "file:///tmp/versioned.vcss";
    let mut input = String::new();
    input.push_str(&request(1, "initialize", json!({})));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
        "uri": uri,
        "languageId": "vcss",
        "version": 2,
        "text": ".a { color: $missing; }",
      }}),
    ));
    input.push_str(&notification(
      "textDocument/didChange",
      json!({
        "textDocument": { "uri": uri, "version": 1 },
        "contentChanges": [{ "text": ".a { color: red; }" }]
      }),
    ));
    input.push_str(&request(2, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));
    let (messages, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);
    let diagnostics: Vec<_> = messages
      .iter()
      .filter(|message| message["method"] == "textDocument/publishDiagnostics")
      .collect();
    assert_eq!(
      diagnostics.len(),
      1,
      "stale change must not publish new diagnostics"
    );
    assert_eq!(
      diagnostics[0]["params"]["diagnostics"]
        .as_array()
        .unwrap()
        .len(),
      1
    );
  }

  #[test]
  fn uri_to_path_decodes() {
    assert_eq!(
      uri_to_path("file:///home/user/my%20dir/a.vcss"),
      Some(PathBuf::from("/home/user/my dir/a.vcss"))
    );
    assert_eq!(uri_to_path("untitled:Untitled-1"), None);
  }
}
) {
          format!("{}{}", "$", requested_name)
        } else {
          requested_name.to_string()
        };
        let mut changes = serde_json::Map::new();
        for (document_uri, open) in &self.documents {
          let ranges = identifier_ranges(&open.text, &identifier);
          if ranges.is_empty() {
            continue;
          }
          let mut edits: Vec<Value> = ranges
            .into_iter()
            .map(|range| json!({ "range": range, "newText": replacement }))
            .collect();
          edits.sort_by_key(|edit| {
            (
              std::cmp::Reverse(edit["range"]["start"]["line"].as_u64().unwrap_or(0)),
              std::cmp::Reverse(edit["range"]["start"]["character"].as_u64().unwrap_or(0))
            )
          });
          changes.insert(document_uri.clone(), Value::Array(edits));
        }
        Ok(json!({ "changes": changes }))
      }
      "textDocument/signatureHelp" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        let line = params["position"]["line"].as_u64().unwrap_or(0) as u32;
        let character = params["position"]["character"].as_u64().unwrap_or(0) as u32;
        let Some(document) = self.documents.get(uri) else {
          return Ok(Value::Null);
        };
        let line_text = analysis::line_text_at(&document.text, line).unwrap_or("");
        let cursor = analysis::utf16_column_to_byte_index(line_text, character);
        let before = &line_text[..cursor];
        let Some(open_paren) = before.rfind('(') else {
          return Ok(Value::Null);
        };
        let name_end = open_paren;
        let name_start = before[..name_end]
          .char_indices()
          .rev()
          .find(|(_, scalar)| {
            !(scalar.is_alphanumeric() || *scalar == '_' || *scalar == '-' || *scalar == '.')
          })
          .map(|(index, scalar)| index + scalar.len_utf8())
          .unwrap_or(0);
        let qualified = before[name_start..name_end].trim();
        let Some(function_name) = qualified.rsplit('.').next() else {
          return Ok(Value::Null);
        };
        let module = qualified.rsplit_once('.').map(|(prefix, _)| {
          prefix.rsplit('.').next().unwrap_or(prefix)
        }).unwrap_or("");
        let builtin = completion::BUILTINS.iter().find(|entry| {
          entry.name == function_name && entry.module == module
        });
        let local = analysis::analyze(&document.text).symbols.into_iter().find(|symbol| {
          symbol.name == function_name
            && matches!(
              symbol.kind,
              analysis::SymbolKind::Function | analysis::SymbolKind::Mixin
            )
        });
        let (label, documentation) = if let Some(entry) = builtin {
          (entry.signature.to_string(), entry.doc.to_string())
        } else if let Some(symbol) = local {
          (
            symbol.detail.trim_start_matches("@function ").trim_start_matches("@mixin ").to_string(),
            "Declared in the current document".to_string()
          )
        } else {
          return Ok(Value::Null);
        };
        let parameters = signature_parameters(&label);
        let active_parameter = active_parameter_count(&before[open_paren + 1..])
          .min(parameters.len().saturating_sub(1) as u32);
        Ok(json!({
          "signatures": [{
            "label": label,
            "documentation": documentation,
            "parameters": parameters
          }],
          "activeSignature": 0,
          "activeParameter": active_parameter
        }))
      }
      "textDocument/foldingRange" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        let Some(document) = self.documents.get(uri) else {
          return Ok(Value::Null);
        };
        Ok(Value::Array(compute_folding_ranges(&document.text)))
      }
      "textDocument/selectionRange" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        let Some(document) = self.documents.get(uri) else {
          return Ok(Value::Null);
        };
        let positions = params["positions"].as_array().cloned().unwrap_or_default();
        let selections: Vec<Value> = positions
          .iter()
          .map(|position| {
            selection_range_for_position(
              &document.text,
              position["line"].as_u64().unwrap_or(0) as u32,
              position["character"].as_u64().unwrap_or(0) as u32
            )
          })
          .collect();
        Ok(Value::Array(selections))
      }
      "workspace/symbol" => {
        let query = params["query"].as_str().unwrap_or("").to_lowercase();
        let mut symbols = Vec::new();
        for (document_uri, document) in &self.documents {
          let index = analysis::analyze(&document.text);
          for symbol in index.symbols {
            if !symbol.name.to_lowercase().contains(&query) {
              continue;
            }
            let name = if symbol.kind == analysis::SymbolKind::Variable {
              format!("{}{}", "$", symbol.name)
            } else {
              symbol.name.clone()
            };
            let kind = match symbol.kind {
              analysis::SymbolKind::Variable => 13,
              analysis::SymbolKind::Mixin => 6,
              analysis::SymbolKind::Function => 12,
              _ => continue,
            };
            let start = if symbol.kind == analysis::SymbolKind::Variable {
              symbol.col.saturating_sub(1)
            } else {
              symbol.col
            };
            let end = start + name.encode_utf16().count() as u32;
            symbols.push(json!({
              "name": name,
              "kind": kind,
              "location": {
                "uri": document_uri,
                "range": lsp_range(symbol.line, start, symbol.line, end)
              }
            }));
          }
        }
        Ok(Value::Array(symbols))
      }
      "textDocument/documentSymbol" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        let Some(doc) = self.documents.get(uri) else {
          return Ok(Value::Null);
        };
        let index = analysis::analyze(&doc.text);
        Ok(serde_json::to_value(index.doc_symbols).unwrap_or(Value::Null))
      }
      "textDocument/formatting" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        let Some(doc) = self.documents.get(uri) else {
          return Ok(Value::Null);
        };
        let braces = !uri.ends_with(".vass");
        let formatted = format::format_source(&doc.text, braces);
        if formatted == doc.text {
          return Ok(Value::Null);
        }
        let (last_line, last_character) = document_end_position(&doc.text);
        Ok(json!([{
            "range": {
                "start": { "line": 0, "character": 0 },
                "end": { "line": last_line, "character": last_character },
            },
            "newText": formatted,
        }]))
      }
      "textDocument/codeAction" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        Ok(self.code_actions(uri, &params["context"]))
      }
      _ => Err((
        rpc::codes::METHOD_NOT_FOUND,
        format!("method not found: {method}"),
      )),
    }
  }

  /// Turn vass diagnostics carrying `data.fix` into LSP quick fixes
  /// (editor lightbulb actions). The fix shape comes from `diag.rs`:
  /// `{ title, replace }` replaces the diagnostic's range, or
  /// `{ title, insert: { line, character, text } }` inserts at a spot.
  fn code_actions(&self, uri: &str, context: &Value) -> Value {
    let Some(diags) = context["diagnostics"].as_array() else {
      return Value::Array(Vec::new());
    };
    let actions: Vec<Value> = diags
      .iter()
      .filter(|d| d["source"].as_str() == Some("vass"))
      .filter_map(|d| {
        let fix = &d["data"]["fix"];
        if fix.is_null() {
          return None;
        }
        let title = fix["title"].as_str()?;
        let (range, new_text) = if let Some(text) = fix["replace"].as_str() {
          (d["range"].clone(), json!(text))
        } else {
          let ins = fix.get("insert")?;
          let line = ins["line"].as_u64().unwrap_or(0) as u32;
          let ch = ins["character"].as_u64().unwrap_or(0) as u32;
          let text = ins["text"].as_str()?;
          (
            json!({
                "start": { "line": line, "character": ch },
                "end": { "line": line, "character": ch },
            }),
            json!(text),
          )
        };
        Some(json!({
            "title": title,
            "kind": "quickfix",
            "diagnostics": [d],
            "edit": { "changes": { uri: [{ "range": range, "newText": new_text }] } },
        }))
      })
      .collect();
    Value::Array(actions)
  }

  fn initialize(&mut self) -> Value {
    self.initialized = true;
    json!({
        "capabilities": {
            "positionEncoding": "utf-16",
            "textDocumentSync": {
                "openClose": true,
                "change": 1, // Full
            },
            "completionProvider": {
                "triggerCharacters": ["$", ".", "@", "-"],
                "resolveProvider": false,
            },
            "hoverProvider": true,
            "definitionProvider": true,
            "documentSymbolProvider": true,
            "documentFormattingProvider": true,
            "codeActionProvider": true,
        },
        "serverInfo": {
            "name": "vass-lsp-server",
            "version": env!("CARGO_PKG_VERSION"),
        }
    })
  }

  fn doc_syntax_is_indented(uri: &str) -> bool {
    uri.ends_with(".vass")
  }

  fn compute_diagnostics(&self, uri: &str) -> Vec<Value> {
    let Some(doc) = self.documents.get(uri) else {
      return Vec::new();
    };
    let path = uri_to_path(uri);
    diag::compute(&doc.text, path.as_deref())
  }

  fn publish_diagnostics(&self, uri: &str, output: &mut dyn Write) -> std::io::Result<()> {
    let diagnostics = self.compute_diagnostics(uri);
    let msg = rpc::notification(
      "textDocument/publishDiagnostics",
      json!({ "uri": uri, "diagnostics": diagnostics }),
    );
    rpc::write_message(output, &msg)
  }

  fn did_open(&mut self, params: &Value, output: &mut dyn Write) -> std::io::Result<()> {
    let td = &params["textDocument"];
    let uri = td["uri"].as_str().unwrap_or("").to_string();
    let text = td["text"].as_str().unwrap_or("").to_string();
    let version = td["version"].as_i64();
    self.documents.insert(
      uri.clone(),
      Document {
        text,
        _version: version,
      },
    );
    self.publish_diagnostics(&uri, output)
  }

  fn did_change(&mut self, params: &Value, output: &mut dyn Write) -> std::io::Result<()> {
    let uri = params["textDocument"]["uri"]
      .as_str()
      .unwrap_or("")
      .to_string();
    let version = params["textDocument"]["version"].as_i64();
    // full sync: take the last content change's text
    let Some(changes) = params["contentChanges"].as_array() else {
      return Ok(());
    };
    let Some(last) = changes.last() else {
      return Ok(());
    };
    let Some(text) = last["text"].as_str() else {
      return Ok(());
    };
    if let Some(doc) = self.documents.get_mut(&uri) {
      // LSP document versions must move forward. Ignore delayed or duplicate
      // notifications so stale editor state cannot replace newer content.
      if let (Some(incoming), Some(current)) = (version, doc._version)
        && incoming <= current
      {
        return Ok(());
      }
      doc.text = text.to_string();
      doc._version = version;
    } else {
      return Ok(());
    }
    self.publish_diagnostics(&uri, output)
  }

  fn did_close(&mut self, params: &Value, output: &mut dyn Write) -> std::io::Result<()> {
    let uri = params["textDocument"]["uri"]
      .as_str()
      .unwrap_or("")
      .to_string();
    self.documents.remove(&uri);
    let msg = rpc::notification(
      "textDocument/publishDiagnostics",
      json!({ "uri": uri, "diagnostics": [] }),
    );
    rpc::write_message(output, &msg)
  }

  fn definition(&self, uri: &str, line: u32, character: u32) -> Value {
    let Some(doc) = self.documents.get(uri) else {
      return Value::Null;
    };
    let index: Index = analysis::analyze(&doc.text);
    let Some((word, _start, _end)) = analysis::word_at(&doc.text, line, character) else {
      return Value::Null;
    };
    let target = if let Some(name) = word.strip_prefix('$') {
      index
        .symbols
        .iter()
        .find(|s| s.kind == analysis::SymbolKind::Variable && s.name == name)
    } else {
      index.symbols.iter().find(|s| {
        s.name == word
          && (s.kind == analysis::SymbolKind::Mixin || s.kind == analysis::SymbolKind::Function)
      })
    };
    match target {
      Some(s) => {
        let name_len = s.name.encode_utf16().count() as u32;
        json!({
            "uri": uri,
            "range": {
                "start": { "line": s.line, "character": s.col },
                "end": { "line": s.line, "character": s.col + name_len },
            },
        })
      }
      None => Value::Null,
    }
  }
}

/// Outcome of handling one message
pub enum Flow {
  /// Keep serving
  Continue,
  /// Stop with the given exit code
  Exit(i32),
}

/// Run the LSP server over stdio with buffered output.
///
/// Creates a `BufWriter` around stdout so each `Content-Length` frame is
/// written efficiently, then runs the server request loop. The writer is
/// dropped (and thus flushed) before this function returns, so no buffered
/// LSP output is lost on exit.
///
/// Returns the process exit code: `0` after a proper `shutdown` + `exit`,
/// `1` otherwise.
pub fn run_stdio() -> i32 {
  let stdin = std::io::stdin();
  let stdout = std::io::stdout();
  let mut reader = stdin.lock();
  let mut writer = BufWriter::new(stdout.lock());
  let mut server = Server::new();
  let code = server.run(&mut reader, &mut writer);
  // `writer` is dropped here, flushing any buffered output before returning.
  code
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::io::BufReader;

  fn exchange(server: &mut Server, input: &str) -> (Vec<Value>, i32) {
    let mut out: Vec<u8> = Vec::new();
    let code = server.run(&mut BufReader::new(input.as_bytes()), &mut out);
    let text = String::from_utf8(out).unwrap();
    let msgs: Vec<Value> = text
      .split("Content-Length:")
      .skip(1)
      .filter_map(|part| {
        let body = part.split("\r\n\r\n").nth(1)?;
        serde_json::from_str(body).ok()
      })
      .collect();
    (msgs, code)
  }

  fn request(id: u64, method: &str, params: Value) -> String {
    rpc::write_message(
      &mut Vec::new(),
      &json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }),
    )
    .unwrap();
    // rebuild framing manually for the raw string test helper
    let msg = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
    let body = serde_json::to_string(&msg).unwrap();
    format!("Content-Length: {}\r\n\r\n{}", body.len(), body)
  }

  fn notification(method: &str, params: Value) -> String {
    let msg = json!({ "jsonrpc": "2.0", "method": method, "params": params });
    let body = serde_json::to_string(&msg).unwrap();
    format!("Content-Length: {}\r\n\r\n{}", body.len(), body)
  }

  #[test]
  fn full_session_vcss() {
    let mut server = Server::new();
    let uri = "file:///tmp/lsp_test.vcss";
    let mut input = String::new();
    input.push_str(&request(1, "initialize", json!({ "capabilities": {} })));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
          "uri": uri, "languageId": "vass", "version": 1,
          "text": "$accent: #e63946;\n.a { color: $accent; }\n"
      }}),
    ));
    input.push_str(&request(
      2,
      "textDocument/completion",
      json!({
          "textDocument": { "uri": uri },
          "position": { "line": 1, "character": 18 }
      }),
    ));
    input.push_str(&request(
      3,
      "textDocument/hover",
      json!({
          "textDocument": { "uri": uri },
          "position": { "line": 1, "character": 17 }
      }),
    ));
    input.push_str(&request(
      4,
      "textDocument/definition",
      json!({
          "textDocument": { "uri": uri },
          "position": { "line": 1, "character": 17 }
      }),
    ));
    input.push_str(&request(
      5,
      "textDocument/documentSymbol",
      json!({
          "textDocument": { "uri": uri }
      }),
    ));
    input.push_str(&request(
      6,
      "textDocument/formatting",
      json!({
          "textDocument": { "uri": uri },
          "options": { "tabSize": 2, "insertSpaces": true }
      }),
    ));
    input.push_str(&request(7, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));

    let (msgs, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);

    let by_id = |id: u64| msgs.iter().find(|m| m["id"] == id).cloned().unwrap();

    assert_eq!(by_id(1)["result"]["capabilities"]["hoverProvider"], true);
    // didOpen → publishDiagnostics with no errors
    let diags = msgs
      .iter()
      .find(|m| m["method"] == "textDocument/publishDiagnostics")
      .unwrap();
    assert_eq!(diags["params"]["diagnostics"].as_array().unwrap().len(), 0);
    // completion includes local variable
    let resp2 = by_id(2);
    let items = resp2["result"]["items"].as_array().unwrap();
    let labels: Vec<&str> = items.iter().filter_map(|i| i["label"].as_str()).collect();
    assert!(labels.contains(&"$accent"), "{labels:?}");
    // hover on $accent
    let hover = by_id(3)["result"].clone();
    assert!(
      hover["contents"]["value"]
        .as_str()
        .unwrap()
        .contains("$accent: #e63946")
    );
    // definition points at line 0
    let def = by_id(4)["result"].clone();
    assert_eq!(def["range"]["start"]["line"], 0);
    // document symbols contain .a
    let resp5 = by_id(5);
    let syms = resp5["result"].as_array().unwrap();
    assert!(syms.iter().any(|s| s["name"] == ".a"));
    // formatting produces text edit
    let resp6 = by_id(6);
    let edits = resp6["result"].as_array().unwrap();
    assert!(edits[0]["newText"].as_str().unwrap().contains(".a {"));
  }

  #[test]
  fn diagnostics_flow_and_didchange() {
    let mut server = Server::new();
    let uri = "file:///tmp/diag.vcss";
    let mut input = String::new();
    input.push_str(&request(1, "initialize", json!({})));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
          "uri": uri, "languageId": "vass", "version": 1,
          "text": ".a { color: $missing; }\n"
      }}),
    ));
    input.push_str(&notification(
      "textDocument/didChange",
      json!({ "textDocument": { "uri": uri, "version": 2 },
                    "contentChanges": [ { "text": ".a { color: red; }\n" } ] }),
    ));
    input.push_str(&notification(
      "textDocument/didClose",
      json!({ "textDocument": { "uri": uri } }),
    ));
    input.push_str(&request(2, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));

    let (msgs, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);
    let pubs: Vec<&Value> = msgs
      .iter()
      .filter(|m| m["method"] == "textDocument/publishDiagnostics")
      .collect();
    assert_eq!(pubs.len(), 3);
    assert_eq!(
      pubs[0]["params"]["diagnostics"].as_array().unwrap().len(),
      1,
      "error expected"
    );
    assert_eq!(
      pubs[1]["params"]["diagnostics"].as_array().unwrap().len(),
      0,
      "fixed after change"
    );
    assert_eq!(
      pubs[2]["params"]["diagnostics"].as_array().unwrap().len(),
      0,
      "cleared on close"
    );
  }

  #[test]
  fn request_before_initialize_rejected() {
    let mut server = Server::new();
    let mut input = request(
      1,
      "textDocument/hover",
      json!({
          "textDocument": { "uri": "file:///x.vcss" },
          "position": { "line": 0, "character": 0 }
      }),
    );
    input.push_str(&notification("exit", json!(null)));
    let (msgs, code) = exchange(&mut server, &input);
    assert_eq!(code, 1, "exit without shutdown must exit 1");
    assert_eq!(msgs[0]["error"]["code"], -32002);
  }

  #[test]
  fn unknown_request_returns_method_not_found() {
    let mut server = Server::new();
    let mut input = request(1, "initialize", json!({}));
    input.push_str(&request(2, "textDocument/fakeMethod", json!({})));
    input.push_str(&notification("exit", json!(null)));
    let (msgs, _) = exchange(&mut server, &input);
    assert_eq!(msgs[1]["error"]["code"], -32601);
  }

  #[test]
  fn indented_document_end_to_end() {
    let mut server = Server::new();
    let uri = "file:///tmp/indent.vass";
    let mut input = String::new();
    input.push_str(&request(1, "initialize", json!({})));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
          "uri": uri, "languageId": "vass", "version": 1,
          "text": "$c: red\n.a\n\tcolor: $c\n"
      }}),
    ));
    input.push_str(&request(
      2,
      "textDocument/hover",
      json!({
          "textDocument": { "uri": uri },
          "position": { "line": 2, "character": 12 }
      }),
    ));
    input.push_str(&request(
      3,
      "textDocument/definition",
      json!({
          "textDocument": { "uri": uri },
          "position": { "line": 2, "character": 12 }
      }),
    ));
    input.push_str(&request(
      4,
      "textDocument/formatting",
      json!({
          "textDocument": { "uri": uri }
      }),
    ));
    input.push_str(&request(5, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));

    let (msgs, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);
    let by_id = |id: u64| msgs.iter().find(|m| m["id"] == id).cloned().unwrap();
    assert!(
      by_id(2)["result"]["contents"]["value"]
        .as_str()
        .unwrap()
        .contains("$c: red")
    );
    assert_eq!(by_id(3)["result"]["range"]["start"]["line"], 0);
    // tab-indented `  color: $c` stays as-is (already 2-space here)
    let resp4 = by_id(4);
    let edits = resp4["result"].as_array().unwrap();
    assert!(edits[0]["newText"].as_str().unwrap().contains("color: $c"));
  }

  #[test]
  fn code_action_quick_fix_for_missing_use() {
    // E0011 (no @use) publishes a diagnostic with data.fix; echoing it
    // back through textDocument/codeAction yields an insert edit.
    let mut server = Server::new();
    let uri = "file:///tmp/ns.vcss";
    let mut input = String::new();
    input.push_str(&request(1, "initialize", json!({})));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
          "uri": uri, "languageId": "vass", "version": 1,
          "text": ".a { x: base.$v; }\n"
      }}),
    ));
    input.push_str(&request(2, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));

    let (msgs, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);
    let pub_msg = msgs
      .iter()
      .find(|m| m["method"] == "textDocument/publishDiagnostics")
      .expect("diagnostics published");
    let diag = pub_msg["params"]["diagnostics"].as_array().unwrap()[0].clone();
    assert_eq!(diag["code"], "E0011");
    assert_eq!(diag["data"]["fix"]["title"], "Add @use 'base';");

    // codeAction round-trip with the published diagnostic
    let mut server2 = Server::new();
    let mut input2 = String::new();
    input2.push_str(&request(1, "initialize", json!({})));
    input2.push_str(&notification("initialized", json!({})));
    input2.push_str(&request(
      2,
      "textDocument/codeAction",
      json!({
          "textDocument": { "uri": uri },
          "context": { "diagnostics": [diag] },
      }),
    ));
    input2.push_str(&request(3, "shutdown", json!(null)));
    input2.push_str(&notification("exit", json!(null)));
    let (msgs2, _) = exchange(&mut server2, &input2);
    let actions = msgs2
      .iter()
      .find(|m| m["id"] == 2)
      .expect("codeAction response")["result"]
      .as_array()
      .expect("actions array");
    assert_eq!(actions.len(), 1, "{actions:?}");
    assert_eq!(actions[0]["kind"], "quickfix");
    assert_eq!(actions[0]["title"], "Add @use 'base';");
    let edit = &actions[0]["edit"]["changes"][uri][0];
    assert_eq!(edit["newText"], "@use 'base';\n");
    assert_eq!(edit["range"]["start"]["line"], 0);
  }

  #[test]
  fn formatting_end_position_handles_newlines_and_utf16() {
    assert_eq!(document_end_position(""), (0, 0));
    assert_eq!(document_end_position("hello"), (0, 5));
    assert_eq!(document_end_position("hello\n"), (1, 0));
    assert_eq!(document_end_position("hello\r\n😀"), (1, 2));
    assert_eq!(document_end_position("বাংলা\rশেষ"), (1, 3));
  }

  #[test]
  fn formatting_request_uses_the_full_document_utf16_range() {
    let mut server = Server::new();
    let uri = "file:///tmp/unicode.vcss";
    let mut input = request(1, "initialize", json!({}));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
        "uri": uri,
        "languageId": "vcss",
        "version": 1,
        "text": ".a { content: \"😀\"; }",
      }}),
    ));
    input.push_str(&request(
      2,
      "textDocument/formatting",
      json!({
        "textDocument": { "uri": uri },
        "options": { "tabSize": 2, "insertSpaces": true }
      }),
    ));
    input.push_str(&request(3, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));
    let (messages, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);
    let edit = messages.iter().find(|m| m["id"] == 2).unwrap()["result"][0].clone();
    assert_eq!(edit["range"]["end"]["line"], 0);
    assert_eq!(edit["range"]["end"]["character"], 21);
  }

  #[test]
  fn uri_to_path_accepts_localhost_authority() {
    assert_eq!(
      uri_to_path("file://localhost/tmp/my%20dir/a.vcss"),
      Some(PathBuf::from("/tmp/my dir/a.vcss"))
    );
  }

  #[cfg(windows)]
  #[test]
  fn uri_to_path_normalizes_windows_drive_and_unc_paths() {
    assert_eq!(
      uri_to_path("file:///C:/Users/test/my%20dir/a.vcss"),
      Some(PathBuf::from("C:/Users/test/my dir/a.vcss"))
    );
    assert_eq!(
      uri_to_path("file://server/share/a.vcss"),
      Some(PathBuf::from(r"\\server\share\a.vcss"))
    );
  }

  #[test]
  fn stale_did_change_notifications_are_ignored() {
    let mut server = Server::new();
    let uri = "file:///tmp/versioned.vcss";
    let mut input = String::new();
    input.push_str(&request(1, "initialize", json!({})));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
        "uri": uri,
        "languageId": "vcss",
        "version": 2,
        "text": ".a { color: $missing; }",
      }}),
    ));
    input.push_str(&notification(
      "textDocument/didChange",
      json!({
        "textDocument": { "uri": uri, "version": 1 },
        "contentChanges": [{ "text": ".a { color: red; }" }]
      }),
    ));
    input.push_str(&request(2, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));
    let (messages, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);
    let diagnostics: Vec<_> = messages
      .iter()
      .filter(|message| message["method"] == "textDocument/publishDiagnostics")
      .collect();
    assert_eq!(
      diagnostics.len(),
      1,
      "stale change must not publish new diagnostics"
    );
    assert_eq!(
      diagnostics[0]["params"]["diagnostics"]
        .as_array()
        .unwrap()
        .len(),
      1
    );
  }

  #[test]
  fn uri_to_path_decodes() {
    assert_eq!(
      uri_to_path("file:///home/user/my%20dir/a.vcss"),
      Some(PathBuf::from("/home/user/my dir/a.vcss"))
    );
    assert_eq!(uri_to_path("untitled:Untitled-1"), None);
  }
}
) {
    return index
      .symbols
      .iter()
      .find(|symbol| symbol.kind == analysis::SymbolKind::Variable && symbol.name == name)
      .map(|symbol| (symbol.line, symbol.col.saturating_sub(1)));
  }

  index
    .symbols
    .iter()
    .find(|symbol| {
      symbol.name == identifier
        && matches!(
          symbol.kind,
          analysis::SymbolKind::Mixin | analysis::SymbolKind::Function
        )
    })
    .map(|symbol| (symbol.line, symbol.col))
}

/// Determine whether a document declares an identifier tracked by VASS.
fn declares_identifier(source: &str, identifier: &str) -> bool {
  declaration_position(source, identifier).is_some()
}

/// Parse a function or mixin signature into LSP parameter objects.
fn signature_parameters(signature: &str) -> Vec<Value> {
  let Some(open) = signature.find('(') else {
    return Vec::new();
  };
  let Some(close) = signature.rfind(')') else {
    return Vec::new();
  };
  if close <= open + 1 {
    return Vec::new();
  }

  signature[open + 1..close]
    .split(',')
    .map(str::trim)
    .filter(|parameter| !parameter.is_empty())
    .map(|parameter| json!({ "label": parameter }))
    .collect()
}

/// Count commas at the current call depth to identify the active parameter.
fn active_parameter_count(text: &str) -> u32 {
  let mut depth = 0i32;
  let mut quote: Option<char> = None;
  let mut escaped = false;
  let mut commas = 0u32;

  for scalar in text.chars() {
    if let Some(delimiter) = quote {
      if escaped {
        escaped = false;
      } else if scalar == '\\' {
        escaped = true;
      } else if scalar == delimiter {
        quote = None;
      }
      continue;
    }
    match scalar {
      '"' | '\'' => quote = Some(scalar),
      '(' | '[' => depth += 1,
      ')' | ']' => depth -= 1,
      ',' if depth == 0 => commas = commas.saturating_add(1),
      _ => {}
    }
  }
  commas
}

/// Convert a source line into an LSP range covering all of its UTF-16 text.
fn line_range(source: &str, line: u32) -> Value {
  let text = analysis::line_text_at(source, line).unwrap_or("");
  lsp_range(line, 0, line, text.encode_utf16().count() as u32)
}

/// Return line-based folding ranges for braced and indented source.
fn compute_folding_ranges(source: &str) -> Vec<Value> {
  let lines: Vec<&str> = source.split('\n').collect();
  let has_braces = lines.iter().any(|line| line.contains('{'));
  let mut ranges = Vec::new();

  if has_braces {
    let mut stack: Vec<u32> = Vec::new();
    let mut quote: Option<char> = None;
    let mut block_comment = false;

    for (line_number, line) in lines.iter().enumerate() {
      let mut chars = line.chars().peekable();
      while let Some(scalar) = chars.next() {
        if block_comment {
          if scalar == '*' && chars.peek() == Some(&'/') {
            chars.next();
            block_comment = false;
          }
          continue;
        }
        if let Some(delimiter) = quote {
          if scalar == '\\' {
            chars.next();
          } else if scalar == delimiter {
            quote = None;
          }
          continue;
        }
        match scalar {
          '"' | '\'' => quote = Some(scalar),
          '/' if chars.peek() == Some(&'/') => break,
          '/' if chars.peek() == Some(&'*') => {
            chars.next();
            block_comment = true;
          }
          '{' if chars.peek() == Some(&'#') => {
            chars.next();
          }
          '{' => stack.push(line_number as u32),
          '}' => {
            if let Some(start) = stack.pop()
              && line_number as u32 > start
            {
              ranges.push(json!({
                "startLine": start,
                "endLine": line_number as u32,
                "kind": "region"
              }));
            }
          }
          _ => {}
        }
      }
    }
  } else {
    let mut stack: Vec<(u32, usize)> = Vec::new();
    for (line_number, line) in lines.iter().enumerate() {
      let trimmed = line.trim();
      if trimmed.is_empty() || trimmed.starts_with("//") || trimmed.starts_with("/*") {
        continue;
      }
      let indent = line
        .chars()
        .take_while(|scalar| *scalar == ' ' || *scalar == '\t')
        .map(|scalar| if scalar == '\t' { 2usize } else { 1usize })
        .sum::<usize>();

      while let Some((start, parent_indent)) = stack.last().copied() {
        if indent <= parent_indent {
          stack.pop();
          if line_number as u32 > start {
            ranges.push(json!({
              "startLine": start,
              "endLine": line_number as u32 - 1,
              "kind": "region"
            }));
          }
        } else {
          break;
        }
      }
      stack.push((line_number as u32, indent));
    }

    let final_line = lines.len().saturating_sub(1) as u32;
    while let Some((start, _)) = stack.pop() {
      if final_line > start {
        ranges.push(json!({
          "startLine": start,
          "endLine": final_line,
          "kind": "region"
        }));
      }
    }
  }

  ranges.sort_by_key(|range| {
    (
      range["startLine"].as_u64().unwrap_or(0),
      range["endLine"].as_u64().unwrap_or(0)
    )
  });
  ranges
}

/// Create a nested SelectionRange chain from a word, line and document.
fn selection_range_for_position(source: &str, line: u32, character: u32) -> Value {
  let full_end = document_end_position(source);
  let document_range = lsp_range(0, 0, full_end.0, full_end.1);
  let line_selection = json!({
    "range": line_range(source, line),
    "parent": { "range": document_range }
  });

  if let Some((_word, start, end)) = analysis::word_at(source, line, character) {
    json!({
      "range": lsp_range(line, start, line, end),
      "parent": line_selection
    })
  } else {
    line_selection
  }
}

/// Return the UTF-16 LSP position immediately after the final document character.
/// Handles LF, CRLF, lone CR, and non-BMP characters.
fn document_end_position(text: &str) -> (u32, u32) {
  let bytes = text.as_bytes();
  let mut line = 0usize;
  let mut line_start = 0usize;
  let mut index = 0usize;
  while index < bytes.len() {
    match bytes[index] {
      b'\r' => {
        line += 1;
        if bytes.get(index + 1) == Some(&b'\n') {
          index += 1;
        }
        line_start = index + 1;
      }
      b'\n' => {
        line += 1;
        line_start = index + 1;
      }
      _ => {}
    }
    index += 1;
  }
  let last_line = &text[line_start..];
  (
    line.min(u32::MAX as usize) as u32,
    last_line.encode_utf16().count().min(u32::MAX as usize) as u32,
  )
}
/// Convert a file URI into a native filesystem path.
pub fn uri_to_path(uri: &str) -> Option<PathBuf> {
  let rest = uri.strip_prefix("file://")?;
  let (authority, uri_path) = if rest.starts_with('/') {
    ("", rest)
  } else {
    let separator = rest.find('/')?;
    let (authority, _) = rest.split_at(separator);
    (authority, &rest[separator..])
  };
  let decoded = percent_decode(uri_path);

  if !authority.is_empty() && !authority.eq_ignore_ascii_case("localhost") {
    #[cfg(windows)]
    {
      let share = decoded.trim_start_matches('/').replace('/', "\\");
      return Some(PathBuf::from(format!("\\\\{authority}\\{share}")));
    }
    #[cfg(not(windows))]
    {
      let share = decoded.trim_start_matches('/');
      return Some(PathBuf::from(format!("//{authority}/{share}")));
    }
  }

  #[cfg(windows)]
  let decoded = {
    let bytes = decoded.as_bytes();
    if bytes.len() >= 3 && bytes[0] == b'/' && bytes[1].is_ascii_alphabetic() && bytes[2] == b':' {
      decoded[1..].to_string()
    } else {
      decoded
    }
  };

  Some(PathBuf::from(decoded))
}

/// Percent-decode a URI path component (UTF-8, lossy on bad escapes)
fn percent_decode(s: &str) -> String {
  let b = s.as_bytes();
  let mut out = Vec::with_capacity(b.len());
  let mut i = 0;
  while i < b.len() {
    if b[i] == b'%' && i + 2 < b.len() {
      let hex = std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or("");
      if let Ok(v) = u8::from_str_radix(hex, 16) {
        out.push(v);
        i += 3;
        continue;
      }
    }
    out.push(b[i]);
    i += 1;
  }
  String::from_utf8_lossy(&out).into_owned()
}

struct Document {
  text: String,
  _version: Option<i64>,
}

/// The VASS language server.
pub struct Server {
  documents: HashMap<String, Document>,
  initialized: bool,
  shutdown_requested: bool,
}

impl Default for Server {
  fn default() -> Self {
    Self::new()
  }
}

impl Server {
  /// Create a new server instance
  pub fn new() -> Self {
    Self {
      documents: HashMap::new(),
      initialized: false,
      shutdown_requested: false,
    }
  }

  /// Run the request loop until `exit`. Returns the process exit code:
  /// 0 after a proper `shutdown` + `exit`, 1 otherwise.
  pub fn run(&mut self, input: &mut dyn BufRead, output: &mut dyn Write) -> i32 {
    loop {
      let raw = match rpc::read_message(input) {
        Ok(Some(m)) => m,
        Ok(None) => return if self.shutdown_requested { 0 } else { 1 },
        Err(e) => {
          tracing::error!("read error: {e}");
          return 1;
        }
      };
      let msg: Value = match serde_json::from_str(&raw) {
        Ok(v) => v,
        Err(e) => {
          tracing::error!("malformed message: {e}");
          continue;
        }
      };
      match self.handle(&msg, output) {
        Ok(Flow::Continue) => {}
        Ok(Flow::Exit(code)) => return code,
        Err(e) => {
          tracing::error!("handler error: {e}");
        }
      }
    }
  }

  /// Handle one incoming message; public for tests.
  pub fn handle(&mut self, msg: &Value, output: &mut dyn Write) -> std::io::Result<Flow> {
    let method = msg["method"].as_str().unwrap_or("");
    let has_id = msg.get("id").is_some_and(|v| !v.is_null());

    if has_id {
      let id = msg["id"].clone();
      if !self.initialized && method != "initialize" {
        let resp = rpc::response_err(
          id,
          rpc::codes::SERVER_NOT_INITIALIZED,
          "server not initialized",
        );
        return rpc::write_message(output, &resp).map(|_| Flow::Continue);
      }
      let result = self.handle_request(method, &msg["params"]);
      let resp = match result {
        Ok(v) => rpc::response_ok(id, v),
        Err((code, message)) => rpc::response_err(id, code, &message),
      };
      rpc::write_message(output, &resp)?;
      if method == "shutdown" {
        self.shutdown_requested = true;
      }
      return Ok(Flow::Continue);
    }

    // notifications
    match method {
      "initialize" => {} // not allowed as notification; ignore
      "initialized" => self.initialized = true,
      "exit" => {
        return Ok(Flow::Exit(if self.shutdown_requested { 0 } else { 1 }));
      }
      "textDocument/didOpen" => self.did_open(&msg["params"], output)?,
      "textDocument/didChange" => self.did_change(&msg["params"], output)?,
      "textDocument/didClose" => self.did_close(&msg["params"], output)?,
      "textDocument/didSave" => {}
      m if m.starts_with("$/") => {}
      _ => {}
    }
    Ok(Flow::Continue)
  }

  fn handle_request(&mut self, method: &str, params: &Value) -> Result<Value, (i64, String)> {
    match method {
      "initialize" => Ok(self.initialize()),
      "shutdown" => Ok(Value::Null),
      "textDocument/completion" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        let line = params["position"]["line"].as_u64().unwrap_or(0) as u32;
        let character = params["position"]["character"].as_u64().unwrap_or(0) as u32;
        let Some(doc) = self.documents.get(uri) else {
          return Ok(Value::Null);
        };
        let index = analysis::analyze(&doc.text);
        let items = completion::completions(&index, &doc.text, line, character);
        Ok(json!({ "isIncomplete": false, "items": items }))
      }
      "textDocument/hover" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        let line = params["position"]["line"].as_u64().unwrap_or(0) as u32;
        let character = params["position"]["character"].as_u64().unwrap_or(0) as u32;
        let Some(doc) = self.documents.get(uri) else {
          return Ok(Value::Null);
        };
        let index = analysis::analyze(&doc.text);
        Ok(completion::hover(&index, &doc.text, line, character).unwrap_or(Value::Null))
      }
      "textDocument/definition" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        let line = params["position"]["line"].as_u64().unwrap_or(0) as u32;
        let character = params["position"]["character"].as_u64().unwrap_or(0) as u32;
        Ok(self.definition(uri, line, character))
      }
      "textDocument/documentSymbol" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        let Some(doc) = self.documents.get(uri) else {
          return Ok(Value::Null);
        };
        let index = analysis::analyze(&doc.text);
        Ok(serde_json::to_value(index.doc_symbols).unwrap_or(Value::Null))
      }
      "textDocument/formatting" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        let Some(doc) = self.documents.get(uri) else {
          return Ok(Value::Null);
        };
        let braces = !uri.ends_with(".vass");
        let formatted = format::format_source(&doc.text, braces);
        if formatted == doc.text {
          return Ok(Value::Null);
        }
        let (last_line, last_character) = document_end_position(&doc.text);
        Ok(json!([{
            "range": {
                "start": { "line": 0, "character": 0 },
                "end": { "line": last_line, "character": last_character },
            },
            "newText": formatted,
        }]))
      }
      "textDocument/codeAction" => {
        let uri = params["textDocument"]["uri"].as_str().unwrap_or("");
        Ok(self.code_actions(uri, &params["context"]))
      }
      _ => Err((
        rpc::codes::METHOD_NOT_FOUND,
        format!("method not found: {method}"),
      )),
    }
  }

  /// Turn vass diagnostics carrying `data.fix` into LSP quick fixes
  /// (editor lightbulb actions). The fix shape comes from `diag.rs`:
  /// `{ title, replace }` replaces the diagnostic's range, or
  /// `{ title, insert: { line, character, text } }` inserts at a spot.
  fn code_actions(&self, uri: &str, context: &Value) -> Value {
    let Some(diags) = context["diagnostics"].as_array() else {
      return Value::Array(Vec::new());
    };
    let actions: Vec<Value> = diags
      .iter()
      .filter(|d| d["source"].as_str() == Some("vass"))
      .filter_map(|d| {
        let fix = &d["data"]["fix"];
        if fix.is_null() {
          return None;
        }
        let title = fix["title"].as_str()?;
        let (range, new_text) = if let Some(text) = fix["replace"].as_str() {
          (d["range"].clone(), json!(text))
        } else {
          let ins = fix.get("insert")?;
          let line = ins["line"].as_u64().unwrap_or(0) as u32;
          let ch = ins["character"].as_u64().unwrap_or(0) as u32;
          let text = ins["text"].as_str()?;
          (
            json!({
                "start": { "line": line, "character": ch },
                "end": { "line": line, "character": ch },
            }),
            json!(text),
          )
        };
        Some(json!({
            "title": title,
            "kind": "quickfix",
            "diagnostics": [d],
            "edit": { "changes": { uri: [{ "range": range, "newText": new_text }] } },
        }))
      })
      .collect();
    Value::Array(actions)
  }

  fn initialize(&mut self) -> Value {
    self.initialized = true;
    json!({
        "capabilities": {
            "positionEncoding": "utf-16",
            "textDocumentSync": {
                "openClose": true,
                "change": 1, // Full
            },
            "completionProvider": {
                "triggerCharacters": ["$", ".", "@", "-"],
                "resolveProvider": false,
            },
            "hoverProvider": true,
            "definitionProvider": true,
            "documentSymbolProvider": true,
            "documentFormattingProvider": true,
            "codeActionProvider": true,
        },
        "serverInfo": {
            "name": "vass-lsp-server",
            "version": env!("CARGO_PKG_VERSION"),
        }
    })
  }

  fn doc_syntax_is_indented(uri: &str) -> bool {
    uri.ends_with(".vass")
  }

  fn compute_diagnostics(&self, uri: &str) -> Vec<Value> {
    let Some(doc) = self.documents.get(uri) else {
      return Vec::new();
    };
    let path = uri_to_path(uri);
    diag::compute(&doc.text, path.as_deref())
  }

  fn publish_diagnostics(&self, uri: &str, output: &mut dyn Write) -> std::io::Result<()> {
    let diagnostics = self.compute_diagnostics(uri);
    let msg = rpc::notification(
      "textDocument/publishDiagnostics",
      json!({ "uri": uri, "diagnostics": diagnostics }),
    );
    rpc::write_message(output, &msg)
  }

  fn did_open(&mut self, params: &Value, output: &mut dyn Write) -> std::io::Result<()> {
    let td = &params["textDocument"];
    let uri = td["uri"].as_str().unwrap_or("").to_string();
    let text = td["text"].as_str().unwrap_or("").to_string();
    let version = td["version"].as_i64();
    self.documents.insert(
      uri.clone(),
      Document {
        text,
        _version: version,
      },
    );
    self.publish_diagnostics(&uri, output)
  }

  fn did_change(&mut self, params: &Value, output: &mut dyn Write) -> std::io::Result<()> {
    let uri = params["textDocument"]["uri"]
      .as_str()
      .unwrap_or("")
      .to_string();
    let version = params["textDocument"]["version"].as_i64();
    // full sync: take the last content change's text
    let Some(changes) = params["contentChanges"].as_array() else {
      return Ok(());
    };
    let Some(last) = changes.last() else {
      return Ok(());
    };
    let Some(text) = last["text"].as_str() else {
      return Ok(());
    };
    if let Some(doc) = self.documents.get_mut(&uri) {
      // LSP document versions must move forward. Ignore delayed or duplicate
      // notifications so stale editor state cannot replace newer content.
      if let (Some(incoming), Some(current)) = (version, doc._version)
        && incoming <= current
      {
        return Ok(());
      }
      doc.text = text.to_string();
      doc._version = version;
    } else {
      return Ok(());
    }
    self.publish_diagnostics(&uri, output)
  }

  fn did_close(&mut self, params: &Value, output: &mut dyn Write) -> std::io::Result<()> {
    let uri = params["textDocument"]["uri"]
      .as_str()
      .unwrap_or("")
      .to_string();
    self.documents.remove(&uri);
    let msg = rpc::notification(
      "textDocument/publishDiagnostics",
      json!({ "uri": uri, "diagnostics": [] }),
    );
    rpc::write_message(output, &msg)
  }

  fn definition(&self, uri: &str, line: u32, character: u32) -> Value {
    let Some(doc) = self.documents.get(uri) else {
      return Value::Null;
    };
    let index: Index = analysis::analyze(&doc.text);
    let Some((word, _start, _end)) = analysis::word_at(&doc.text, line, character) else {
      return Value::Null;
    };
    let target = if let Some(name) = word.strip_prefix('$') {
      index
        .symbols
        .iter()
        .find(|s| s.kind == analysis::SymbolKind::Variable && s.name == name)
    } else {
      index.symbols.iter().find(|s| {
        s.name == word
          && (s.kind == analysis::SymbolKind::Mixin || s.kind == analysis::SymbolKind::Function)
      })
    };
    match target {
      Some(s) => {
        let name_len = s.name.encode_utf16().count() as u32;
        json!({
            "uri": uri,
            "range": {
                "start": { "line": s.line, "character": s.col },
                "end": { "line": s.line, "character": s.col + name_len },
            },
        })
      }
      None => Value::Null,
    }
  }
}

/// Outcome of handling one message
pub enum Flow {
  /// Keep serving
  Continue,
  /// Stop with the given exit code
  Exit(i32),
}

/// Run the LSP server over stdio with buffered output.
///
/// Creates a `BufWriter` around stdout so each `Content-Length` frame is
/// written efficiently, then runs the server request loop. The writer is
/// dropped (and thus flushed) before this function returns, so no buffered
/// LSP output is lost on exit.
///
/// Returns the process exit code: `0` after a proper `shutdown` + `exit`,
/// `1` otherwise.
pub fn run_stdio() -> i32 {
  let stdin = std::io::stdin();
  let stdout = std::io::stdout();
  let mut reader = stdin.lock();
  let mut writer = BufWriter::new(stdout.lock());
  let mut server = Server::new();
  let code = server.run(&mut reader, &mut writer);
  // `writer` is dropped here, flushing any buffered output before returning.
  code
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::io::BufReader;

  fn exchange(server: &mut Server, input: &str) -> (Vec<Value>, i32) {
    let mut out: Vec<u8> = Vec::new();
    let code = server.run(&mut BufReader::new(input.as_bytes()), &mut out);
    let text = String::from_utf8(out).unwrap();
    let msgs: Vec<Value> = text
      .split("Content-Length:")
      .skip(1)
      .filter_map(|part| {
        let body = part.split("\r\n\r\n").nth(1)?;
        serde_json::from_str(body).ok()
      })
      .collect();
    (msgs, code)
  }

  fn request(id: u64, method: &str, params: Value) -> String {
    rpc::write_message(
      &mut Vec::new(),
      &json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }),
    )
    .unwrap();
    // rebuild framing manually for the raw string test helper
    let msg = json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params });
    let body = serde_json::to_string(&msg).unwrap();
    format!("Content-Length: {}\r\n\r\n{}", body.len(), body)
  }

  fn notification(method: &str, params: Value) -> String {
    let msg = json!({ "jsonrpc": "2.0", "method": method, "params": params });
    let body = serde_json::to_string(&msg).unwrap();
    format!("Content-Length: {}\r\n\r\n{}", body.len(), body)
  }

  #[test]
  fn full_session_vcss() {
    let mut server = Server::new();
    let uri = "file:///tmp/lsp_test.vcss";
    let mut input = String::new();
    input.push_str(&request(1, "initialize", json!({ "capabilities": {} })));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
          "uri": uri, "languageId": "vass", "version": 1,
          "text": "$accent: #e63946;\n.a { color: $accent; }\n"
      }}),
    ));
    input.push_str(&request(
      2,
      "textDocument/completion",
      json!({
          "textDocument": { "uri": uri },
          "position": { "line": 1, "character": 18 }
      }),
    ));
    input.push_str(&request(
      3,
      "textDocument/hover",
      json!({
          "textDocument": { "uri": uri },
          "position": { "line": 1, "character": 17 }
      }),
    ));
    input.push_str(&request(
      4,
      "textDocument/definition",
      json!({
          "textDocument": { "uri": uri },
          "position": { "line": 1, "character": 17 }
      }),
    ));
    input.push_str(&request(
      5,
      "textDocument/documentSymbol",
      json!({
          "textDocument": { "uri": uri }
      }),
    ));
    input.push_str(&request(
      6,
      "textDocument/formatting",
      json!({
          "textDocument": { "uri": uri },
          "options": { "tabSize": 2, "insertSpaces": true }
      }),
    ));
    input.push_str(&request(7, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));

    let (msgs, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);

    let by_id = |id: u64| msgs.iter().find(|m| m["id"] == id).cloned().unwrap();

    assert_eq!(by_id(1)["result"]["capabilities"]["hoverProvider"], true);
    // didOpen → publishDiagnostics with no errors
    let diags = msgs
      .iter()
      .find(|m| m["method"] == "textDocument/publishDiagnostics")
      .unwrap();
    assert_eq!(diags["params"]["diagnostics"].as_array().unwrap().len(), 0);
    // completion includes local variable
    let resp2 = by_id(2);
    let items = resp2["result"]["items"].as_array().unwrap();
    let labels: Vec<&str> = items.iter().filter_map(|i| i["label"].as_str()).collect();
    assert!(labels.contains(&"$accent"), "{labels:?}");
    // hover on $accent
    let hover = by_id(3)["result"].clone();
    assert!(
      hover["contents"]["value"]
        .as_str()
        .unwrap()
        .contains("$accent: #e63946")
    );
    // definition points at line 0
    let def = by_id(4)["result"].clone();
    assert_eq!(def["range"]["start"]["line"], 0);
    // document symbols contain .a
    let resp5 = by_id(5);
    let syms = resp5["result"].as_array().unwrap();
    assert!(syms.iter().any(|s| s["name"] == ".a"));
    // formatting produces text edit
    let resp6 = by_id(6);
    let edits = resp6["result"].as_array().unwrap();
    assert!(edits[0]["newText"].as_str().unwrap().contains(".a {"));
  }

  #[test]
  fn diagnostics_flow_and_didchange() {
    let mut server = Server::new();
    let uri = "file:///tmp/diag.vcss";
    let mut input = String::new();
    input.push_str(&request(1, "initialize", json!({})));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
          "uri": uri, "languageId": "vass", "version": 1,
          "text": ".a { color: $missing; }\n"
      }}),
    ));
    input.push_str(&notification(
      "textDocument/didChange",
      json!({ "textDocument": { "uri": uri, "version": 2 },
                    "contentChanges": [ { "text": ".a { color: red; }\n" } ] }),
    ));
    input.push_str(&notification(
      "textDocument/didClose",
      json!({ "textDocument": { "uri": uri } }),
    ));
    input.push_str(&request(2, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));

    let (msgs, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);
    let pubs: Vec<&Value> = msgs
      .iter()
      .filter(|m| m["method"] == "textDocument/publishDiagnostics")
      .collect();
    assert_eq!(pubs.len(), 3);
    assert_eq!(
      pubs[0]["params"]["diagnostics"].as_array().unwrap().len(),
      1,
      "error expected"
    );
    assert_eq!(
      pubs[1]["params"]["diagnostics"].as_array().unwrap().len(),
      0,
      "fixed after change"
    );
    assert_eq!(
      pubs[2]["params"]["diagnostics"].as_array().unwrap().len(),
      0,
      "cleared on close"
    );
  }

  #[test]
  fn request_before_initialize_rejected() {
    let mut server = Server::new();
    let mut input = request(
      1,
      "textDocument/hover",
      json!({
          "textDocument": { "uri": "file:///x.vcss" },
          "position": { "line": 0, "character": 0 }
      }),
    );
    input.push_str(&notification("exit", json!(null)));
    let (msgs, code) = exchange(&mut server, &input);
    assert_eq!(code, 1, "exit without shutdown must exit 1");
    assert_eq!(msgs[0]["error"]["code"], -32002);
  }

  #[test]
  fn unknown_request_returns_method_not_found() {
    let mut server = Server::new();
    let mut input = request(1, "initialize", json!({}));
    input.push_str(&request(2, "textDocument/fakeMethod", json!({})));
    input.push_str(&notification("exit", json!(null)));
    let (msgs, _) = exchange(&mut server, &input);
    assert_eq!(msgs[1]["error"]["code"], -32601);
  }

  #[test]
  fn indented_document_end_to_end() {
    let mut server = Server::new();
    let uri = "file:///tmp/indent.vass";
    let mut input = String::new();
    input.push_str(&request(1, "initialize", json!({})));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
          "uri": uri, "languageId": "vass", "version": 1,
          "text": "$c: red\n.a\n\tcolor: $c\n"
      }}),
    ));
    input.push_str(&request(
      2,
      "textDocument/hover",
      json!({
          "textDocument": { "uri": uri },
          "position": { "line": 2, "character": 12 }
      }),
    ));
    input.push_str(&request(
      3,
      "textDocument/definition",
      json!({
          "textDocument": { "uri": uri },
          "position": { "line": 2, "character": 12 }
      }),
    ));
    input.push_str(&request(
      4,
      "textDocument/formatting",
      json!({
          "textDocument": { "uri": uri }
      }),
    ));
    input.push_str(&request(5, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));

    let (msgs, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);
    let by_id = |id: u64| msgs.iter().find(|m| m["id"] == id).cloned().unwrap();
    assert!(
      by_id(2)["result"]["contents"]["value"]
        .as_str()
        .unwrap()
        .contains("$c: red")
    );
    assert_eq!(by_id(3)["result"]["range"]["start"]["line"], 0);
    // tab-indented `  color: $c` stays as-is (already 2-space here)
    let resp4 = by_id(4);
    let edits = resp4["result"].as_array().unwrap();
    assert!(edits[0]["newText"].as_str().unwrap().contains("color: $c"));
  }

  #[test]
  fn code_action_quick_fix_for_missing_use() {
    // E0011 (no @use) publishes a diagnostic with data.fix; echoing it
    // back through textDocument/codeAction yields an insert edit.
    let mut server = Server::new();
    let uri = "file:///tmp/ns.vcss";
    let mut input = String::new();
    input.push_str(&request(1, "initialize", json!({})));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
          "uri": uri, "languageId": "vass", "version": 1,
          "text": ".a { x: base.$v; }\n"
      }}),
    ));
    input.push_str(&request(2, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));

    let (msgs, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);
    let pub_msg = msgs
      .iter()
      .find(|m| m["method"] == "textDocument/publishDiagnostics")
      .expect("diagnostics published");
    let diag = pub_msg["params"]["diagnostics"].as_array().unwrap()[0].clone();
    assert_eq!(diag["code"], "E0011");
    assert_eq!(diag["data"]["fix"]["title"], "Add @use 'base';");

    // codeAction round-trip with the published diagnostic
    let mut server2 = Server::new();
    let mut input2 = String::new();
    input2.push_str(&request(1, "initialize", json!({})));
    input2.push_str(&notification("initialized", json!({})));
    input2.push_str(&request(
      2,
      "textDocument/codeAction",
      json!({
          "textDocument": { "uri": uri },
          "context": { "diagnostics": [diag] },
      }),
    ));
    input2.push_str(&request(3, "shutdown", json!(null)));
    input2.push_str(&notification("exit", json!(null)));
    let (msgs2, _) = exchange(&mut server2, &input2);
    let actions = msgs2
      .iter()
      .find(|m| m["id"] == 2)
      .expect("codeAction response")["result"]
      .as_array()
      .expect("actions array");
    assert_eq!(actions.len(), 1, "{actions:?}");
    assert_eq!(actions[0]["kind"], "quickfix");
    assert_eq!(actions[0]["title"], "Add @use 'base';");
    let edit = &actions[0]["edit"]["changes"][uri][0];
    assert_eq!(edit["newText"], "@use 'base';\n");
    assert_eq!(edit["range"]["start"]["line"], 0);
  }

  #[test]
  fn formatting_end_position_handles_newlines_and_utf16() {
    assert_eq!(document_end_position(""), (0, 0));
    assert_eq!(document_end_position("hello"), (0, 5));
    assert_eq!(document_end_position("hello\n"), (1, 0));
    assert_eq!(document_end_position("hello\r\n😀"), (1, 2));
    assert_eq!(document_end_position("বাংলা\rশেষ"), (1, 3));
  }

  #[test]
  fn formatting_request_uses_the_full_document_utf16_range() {
    let mut server = Server::new();
    let uri = "file:///tmp/unicode.vcss";
    let mut input = request(1, "initialize", json!({}));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
        "uri": uri,
        "languageId": "vcss",
        "version": 1,
        "text": ".a { content: \"😀\"; }",
      }}),
    ));
    input.push_str(&request(
      2,
      "textDocument/formatting",
      json!({
        "textDocument": { "uri": uri },
        "options": { "tabSize": 2, "insertSpaces": true }
      }),
    ));
    input.push_str(&request(3, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));
    let (messages, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);
    let edit = messages.iter().find(|m| m["id"] == 2).unwrap()["result"][0].clone();
    assert_eq!(edit["range"]["end"]["line"], 0);
    assert_eq!(edit["range"]["end"]["character"], 21);
  }

  #[test]
  fn uri_to_path_accepts_localhost_authority() {
    assert_eq!(
      uri_to_path("file://localhost/tmp/my%20dir/a.vcss"),
      Some(PathBuf::from("/tmp/my dir/a.vcss"))
    );
  }

  #[cfg(windows)]
  #[test]
  fn uri_to_path_normalizes_windows_drive_and_unc_paths() {
    assert_eq!(
      uri_to_path("file:///C:/Users/test/my%20dir/a.vcss"),
      Some(PathBuf::from("C:/Users/test/my dir/a.vcss"))
    );
    assert_eq!(
      uri_to_path("file://server/share/a.vcss"),
      Some(PathBuf::from(r"\\server\share\a.vcss"))
    );
  }

  #[test]
  fn stale_did_change_notifications_are_ignored() {
    let mut server = Server::new();
    let uri = "file:///tmp/versioned.vcss";
    let mut input = String::new();
    input.push_str(&request(1, "initialize", json!({})));
    input.push_str(&notification("initialized", json!({})));
    input.push_str(&notification(
      "textDocument/didOpen",
      json!({ "textDocument": {
        "uri": uri,
        "languageId": "vcss",
        "version": 2,
        "text": ".a { color: $missing; }",
      }}),
    ));
    input.push_str(&notification(
      "textDocument/didChange",
      json!({
        "textDocument": { "uri": uri, "version": 1 },
        "contentChanges": [{ "text": ".a { color: red; }" }]
      }),
    ));
    input.push_str(&request(2, "shutdown", json!(null)));
    input.push_str(&notification("exit", json!(null)));
    let (messages, code) = exchange(&mut server, &input);
    assert_eq!(code, 0);
    let diagnostics: Vec<_> = messages
      .iter()
      .filter(|message| message["method"] == "textDocument/publishDiagnostics")
      .collect();
    assert_eq!(
      diagnostics.len(),
      1,
      "stale change must not publish new diagnostics"
    );
    assert_eq!(
      diagnostics[0]["params"]["diagnostics"]
        .as_array()
        .unwrap()
        .len(),
      1
    );
  }

  #[test]
  fn uri_to_path_decodes() {
    assert_eq!(
      uri_to_path("file:///home/user/my%20dir/a.vcss"),
      Some(PathBuf::from("/home/user/my dir/a.vcss"))
    );
    assert_eq!(uri_to_path("untitled:Untitled-1"), None);
  }
}
