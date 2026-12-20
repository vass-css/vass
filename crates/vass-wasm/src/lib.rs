//! # VASS WASM
//!
//! WASM bindings for the VASS CSS preprocessor.
//!
//! ## Features
//!
//! - Browser-based compilation
//! - JavaScript interop
//! - Playground support
//! - Explicit `.vass`/`.vcss` syntax selection for ambiguous source text

#![warn(missing_docs)]
#![allow(dead_code)]

use vass_core::error::Error;
use vass_parser::{Syntax, parse};
use vass_transpiler::{OutputStyle, render};
use wasm_bindgen::prelude::*;

/// Internal compile function: select syntax from the source form, parse,
/// evaluate, and render with the given output style.
fn compile_inner_with_syntax(
  source: &str,
  syntax: Syntax,
  output_style: OutputStyle,
) -> Result<String, Error> {
  let sheet = parse(source, syntax)?;
  let css = vass_evaluator::evaluate_stylesheet(&sheet)?;
  Ok(render(&css, output_style))
}

/// Compile using the legacy source-content syntax heuristic.
fn compile_inner(source: &str, output_style: OutputStyle) -> Result<String, Error> {
  // This heuristic preserves the original API. Call compile_with_syntax from
  // JavaScript when the source may contain braces inside strings/comments.
  let syntax = if source.contains('{') || source.contains('}') {
    Syntax::Braces
  } else {
    Syntax::Indented
  };
  compile_inner_with_syntax(source, syntax, output_style)
}

fn parse_syntax(syntax: &str) -> Result<Syntax, &'static str> {
  match syntax {
    "indented" | "vass" => Ok(Syntax::Indented),
    "braces" | "vcss" => Ok(Syntax::Braces),
    _ => Err("invalid syntax: expected 'indented'/'vass' or 'braces'/'vcss'"),
  }
}

fn parse_output_style(style: &str) -> Result<OutputStyle, &'static str> {
  match style {
    "expanded" => Ok(OutputStyle::Expanded),
    "compressed" => Ok(OutputStyle::Compressed),
    _ => Err("invalid style: expected 'expanded' or 'compressed'"),
  }
}

/// Compile VASS source to CSS using expanded output style.
///
/// The syntax is auto-detected: brace syntax (`.vcss`) is selected when the
/// source contains braces; otherwise indented syntax (`.vass`) is selected.
#[wasm_bindgen]
pub fn compile(source: &str) -> Result<String, JsValue> {
  compile_inner(source, OutputStyle::Expanded).map_err(|e| JsValue::from_str(&e.to_string()))
}

/// Compile VASS source to CSS with a specific output style.
///
/// `style` must be `"expanded"` or `"compressed"`.
/// The syntax is auto-detected from the source's brace delimiters.
#[wasm_bindgen]
pub fn compile_with_style(source: &str, style: &str) -> Result<String, JsValue> {
  let output_style = parse_output_style(style).map_err(JsValue::from_str)?;
  compile_inner(source, output_style).map_err(|e| JsValue::from_str(&e.to_string()))
}

/// Compile VASS source with an explicitly selected syntax and expanded output.
///
/// `syntax` accepts `"indented"` or `"vass"` for indented syntax, and
/// `"braces"` or `"vcss"` for braced syntax. Explicit selection avoids
/// ambiguous source-content detection (for example braces inside strings).
#[wasm_bindgen]
pub fn compile_with_syntax(source: &str, syntax: &str) -> Result<String, JsValue> {
  let syntax = parse_syntax(syntax).map_err(JsValue::from_str)?;
  compile_inner_with_syntax(source, syntax, OutputStyle::Expanded)
    .map_err(|error| JsValue::from_str(&error.to_string()))
}

/// Compile VASS source with explicit syntax and output style.
///
/// `style` accepts `"expanded"` or `"compressed"`.
#[wasm_bindgen]
pub fn compile_with_syntax_and_style(
  source: &str,
  syntax: &str,
  style: &str,
) -> Result<String, JsValue> {
  let syntax = parse_syntax(syntax)?;
  let style = parse_output_style(style).map_err(JsValue::from_str)?;
  compile_inner_with_syntax(source, syntax, style)
    .map_err(|error| JsValue::from_str(&error.to_string()))
}

/// Initialize the WASM module.
///
/// Sets up a panic hook so Rust panics are surfaced as JavaScript exceptions.
#[wasm_bindgen(start)]
pub fn init() {
  #[cfg(feature = "console_error_panic_hook")]
  console_error_panic_hook::set_once();
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn compile_basic_braces() {
    let result = compile_inner(".a { color: red; }", OutputStyle::Expanded).unwrap();
    assert_eq!(result, ".a {\n  color: red;\n}\n");
  }

  #[test]
  fn compile_basic_indented() {
    let result =
      compile_inner(".a\n  color: red\n  padding: 1px\n", OutputStyle::Expanded).unwrap();
    assert_eq!(result, ".a {\n  color: red;\n  padding: 1px;\n}\n");
  }

  #[test]
  fn compile_with_variables() {
    let result =
      compile_inner("$color: red;\n.a { color: $color; }", OutputStyle::Expanded).unwrap();
    assert!(result.contains("color: red"));
  }

  #[test]
  fn compile_with_nesting() {
    let result = compile_inner(".a { .b { color: red; } }", OutputStyle::Expanded).unwrap();
    assert!(result.contains(".a .b"));
  }

  #[test]
  fn compile_compressed_style() {
    let result = compile_inner(".a { color: red; }", OutputStyle::Compressed).unwrap();
    assert_eq!(result, ".a{color:red}\n");
  }

  #[test]
  fn compile_variables_and_math() {
    let result = compile_inner(
      "$base: 10px;\n.a { width: $base * 2; }",
      OutputStyle::Expanded,
    )
    .unwrap();
    assert!(result.contains("width: 20px"));
  }

  #[test]
  fn compile_empty_source() {
    let result = compile_inner("", OutputStyle::Expanded).unwrap();
    assert_eq!(result, "");
  }

  #[test]
  fn compile_comments() {
    let result = compile_inner("/* comment */\n.a { color: red; }", OutputStyle::Expanded).unwrap();
    assert!(result.contains(".a"));
    assert!(result.contains("comment"));
  }

  #[test]
  fn compile_syntax_error() {
    let result = compile_inner(".a { color: ; }", OutputStyle::Expanded);
    assert!(result.is_err());
  }

  #[test]
  fn compile_wasm_wrapper_braces() {
    let result = compile(".a { color: red; }").unwrap();
    assert_eq!(result, ".a {\n  color: red;\n}\n");
  }

  #[test]
  fn explicit_indented_syntax_handles_braces_inside_strings() {
    let result = compile_inner_with_syntax(
      ".a\n  content: \"{}\"\n",
      Syntax::Indented,
      OutputStyle::Expanded,
    )
    .unwrap();
    assert!(result.contains("content: \"{}\";"), "{result}");
  }

  #[test]
  fn explicit_syntax_rejects_unknown_names() {
    assert_eq!(
      parse_syntax("guess"),
      Err("invalid syntax: expected 'indented'/'vass' or 'braces'/'vcss'")
    );
  }

  #[test]
  fn explicit_output_style_rejects_unknown_names() {
    assert_eq!(
      parse_output_style("pretty"),
      Err("invalid style: expected 'expanded' or 'compressed'")
    );
  }

  #[test]
  fn explicit_syntax_and_style_support_compressed_output() {
    let result = compile_with_syntax_and_style(".a { color: red; }", "vcss", "compressed").unwrap();
    assert_eq!(result, ".a{color:red}\n");
  }
}

#[cfg(all(test, target_arch = "wasm32"))]
mod browser_runtime_tests {
  use super::*;
  use wasm_bindgen_test::*;

  wasm_bindgen_test_configure!(run_in_browser);

  #[wasm_bindgen_test]
  fn browser_compiles_braced_stylesheets() {
    let css = compile(".card { color: red; }").unwrap();
    assert_eq!(css, ".card {\n  color: red;\n}\n");
  }

  #[wasm_bindgen_test]
  fn browser_compiles_indented_stylesheets() {
    let css = compile(".card\n  color: red\n").unwrap();
    assert_eq!(css, ".card {\n  color: red;\n}\n");
  }

  #[wasm_bindgen_test]
  fn browser_supports_compressed_output() {
    let css = compile_with_style(".card { color: red; }", "compressed").unwrap();
    assert_eq!(css, ".card{color:red}\n");
  }

  #[wasm_bindgen_test]
  fn browser_returns_a_javascript_error_for_invalid_style() {
    let error = compile_with_style(".card { color: red; }", "pretty").unwrap_err();
    assert_eq!(
      error.as_string().as_deref(),
      Some("invalid style: expected 'expanded' or 'compressed'")
    );
  }

  #[wasm_bindgen_test]
  fn browser_propagates_invalid_stylesheet_errors() {
    assert!(compile(".card { color: ; }").is_err());
  }

  #[wasm_bindgen_test]
  fn browser_returns_a_javascript_error_for_invalid_syntax() {
    let error = compile_with_syntax(".card { color: red; }", "guess").unwrap_err();
    assert_eq!(
      error.as_string().as_deref(),
      Some("invalid syntax: expected 'indented'/'vass' or 'braces'/'vcss'")
    );
  }

  #[wasm_bindgen_test]
  fn browser_supports_explicit_syntax_selection() {
    let css = compile_with_syntax(".card\n  content: \"{}\"\n", "indented").unwrap();
    assert!(css.contains("content: \"{}\";"));
  }
}
