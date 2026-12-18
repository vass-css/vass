//! Source Map v3 generation for compiled CSS.
//!
//! The current CSS AST carries source line information, but not source
//! columns. Generated segments therefore provide valid line-level mappings
//! and embed the original source in sourcesContent.

use serde_json::json;
use vass_core::ast::css::{CssChild, CssNode, CssStylesheet};

/// Generate a Source Map v3 document for a rendered stylesheet.
///
/// Mapping precision is line-level because the current CSS AST does not
/// retain source columns.
pub fn generate(
  sheet: &CssStylesheet,
  source: &str,
  source_name: &str,
  output_name: &str,
  generated_css: &str,
) -> String {
  let mut source_lines = Vec::new();
  collect_source_lines(&sheet.nodes, &mut source_lines);

  let source_line_count = source.lines().count().max(1) as u32;
  let mut mappings = String::new();
  let mut mapped_lines = 0usize;
  let mut previous_original_line = 0i64;
  // render() prepends this declaration when non-ASCII CSS needs an encoding
  // marker. It has no source location and must remain an unmapped generated
  // line instead of shifting every real mapping by one.
  let synthetic_charset =
    generated_css.starts_with("@charset \"UTF-8\";\n") && !contains_charset(&sheet.nodes);

  for (generated_line, css_line) in generated_css.lines().enumerate() {
    if generated_line > 0 {
      mappings.push(';');
    }
    if (synthetic_charset && generated_line == 0) || css_line.trim().is_empty() {
      continue;
    }

    let original_line = source_lines
      .get(mapped_lines)
      .copied()
      .or_else(|| source_lines.last().copied())
      .unwrap_or(1)
      .saturating_sub(1)
      .min(source_line_count.saturating_sub(1)) as i64;

    // One segment per generated line: generated column 0, source index 0,
    // original line (delta encoded), original column 0.
    encode_vlq(0, &mut mappings);
    encode_vlq(0, &mut mappings);
    encode_vlq(original_line - previous_original_line, &mut mappings);
    encode_vlq(0, &mut mappings);

    previous_original_line = original_line;
    mapped_lines += 1;
  }

  json!({
    "version": 3,
    "file": output_name,
    "sourceRoot": "",
    "sources": [source_name],
    "sourcesContent": [source],
    "names": [],
    "mappings": mappings,
  })
  .to_string()
}

fn is_charset_rule(text: &str) -> bool {
  text
    .trim_start()
    .split(|character: char| character.is_whitespace() || character == ';')
    .next()
    .is_some_and(|name| name.eq_ignore_ascii_case("@charset"))
}

pub(crate) fn contains_charset(nodes: &[CssNode]) -> bool {
  nodes.iter().any(|node| match node {
    CssNode::AtRule { header, nodes, .. } => is_charset_rule(header) || contains_charset(nodes),
    CssNode::Raw(text, _) => is_charset_rule(text),
    CssNode::Rule { .. } | CssNode::Comment(_, _) => false,
  })
}

fn collect_source_lines(nodes: &[CssNode], output: &mut Vec<u32>) {
  for node in nodes {
    match node {
      CssNode::Rule {
        children,
        open_line,
        close_line,
        ..
      } => {
        output.push(*open_line);
        collect_child_lines(children, output);
        output.push(*close_line);
      }
      CssNode::AtRule {
        children,
        nodes,
        open_line,
        close_line,
        ..
      } => {
        output.push(*open_line);
        collect_child_lines(children, output);
        collect_source_lines(nodes, output);
        output.push(*close_line);
      }
      CssNode::Comment(text, line) => collect_comment_lines(text, *line, output),
      CssNode::Raw(text, line) => collect_comment_lines(text, *line, output),
    }
  }
}

fn collect_child_lines(children: &[CssChild], output: &mut Vec<u32>) {
  for child in children {
    match child {
      CssChild::Decl(_, line) => output.push(*line),
      CssChild::Comment(text, line) => collect_comment_lines(text, *line, output),
    }
  }
}

fn collect_comment_lines(text: &str, start_line: u32, output: &mut Vec<u32>) {
  // Match generated-text line iteration: a trailing newline terminates the
  // final line; it does not create an additional generated line.
  let line_count = text.lines().count().max(1) as u32;
  for offset in 0..line_count {
    output.push(start_line.saturating_add(offset));
  }
}

fn encode_vlq(value: i64, output: &mut String) {
  const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

  let mut value = if value < 0 {
    (value.unsigned_abs() << 1) | 1
  } else {
    (value as u64) << 1
  };

  loop {
    let mut digit = (value & 0b1_1111) as u8;
    value >>= 5;
    if value > 0 {
      digit |= 0b10_0000;
    }
    output.push(BASE64[digit as usize] as char);
    if value == 0 {
      break;
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use vass_core::ast::css::{CssChild, CssDecl, CssNode};

  #[test]
  fn generates_a_v3_map_with_embedded_source() {
    let source = ".card {\n  color: red;\n}\n";
    let sheet = CssStylesheet {
      nodes: vec![CssNode::Rule {
        selector: ".card".into(),
        children: vec![CssChild::Decl(
          CssDecl {
            prop: "color".into(),
            value: "red".into(),
          },
          2,
        )],
        group: 0,
        open_line: 1,
        close_line: 3,
      }],
    };

    let map = generate(
      &sheet,
      source,
      "input.vcss",
      "output.css",
      ".card {\n  color: red;\n}\n",
    );
    let value: serde_json::Value = serde_json::from_str(&map).unwrap();
    assert_eq!(value["version"], 3);
    assert_eq!(value["file"], "output.css");
    assert_eq!(value["sources"][0], "input.vcss");
    assert_eq!(value["sourcesContent"][0], source);
    assert_eq!(value["mappings"].as_str().unwrap().split(';').count(), 3);
  }

  #[test]
  fn compressed_output_gets_a_single_line_mapping() {
    let sheet = CssStylesheet {
      nodes: vec![CssNode::Raw("@charset \"UTF-8\";".into(), 1)],
    };
    let map = generate(
      &sheet,
      "@charset \"UTF-8\";",
      "input.vass",
      "output.css",
      "@charset \"UTF-8\";\n",
    );
    let value: serde_json::Value = serde_json::from_str(&map).unwrap();
    assert_eq!(value["mappings"], "AAAA");
  }

  #[test]
  fn synthetic_utf8_charset_line_does_not_shift_original_mappings() {
    let sheet = CssStylesheet {
      nodes: vec![CssNode::Rule {
        selector: ".card".into(),
        children: vec![CssChild::Decl(
          CssDecl {
            prop: "color".into(),
            value: "red".into(),
          },
          3,
        )],
        group: 0,
        open_line: 2,
        close_line: 4,
      }],
    };
    let source = "/* Bengali: বাংলা */\n.card {\n  color: red;\n}\n";
    let generated = "@charset \"UTF-8\";\n.card {\n  color: red;\n}\n";
    let map = generate(&sheet, source, "input.vass", "output.css", generated);
    let value: serde_json::Value = serde_json::from_str(&map).unwrap();
    assert_eq!(value["mappings"], ";AACA;AACA;AACA");
  }

  #[test]
  fn explicit_source_charset_is_not_treated_as_synthetic() {
    let sheet = CssStylesheet {
      nodes: vec![CssNode::Raw("@charset \"UTF-8\";".into(), 1)],
    };
    let map = generate(
      &sheet,
      "@charset \"UTF-8\";",
      "input.vass",
      "output.css",
      "@charset \"UTF-8\";\n",
    );
    let value: serde_json::Value = serde_json::from_str(&map).unwrap();
    assert_eq!(value["mappings"], "AAAA");
  }

  #[test]
  fn multiline_raw_nodes_map_each_generated_line_to_its_source_line() {
    let sheet = CssStylesheet {
      nodes: vec![CssNode::Raw(
        "first: one;\nsecond: two;\nthird: three;".into(),
        3,
      )],
    };
    let source = "/* preface */\n\nfirst: one;\nsecond: two;\nthird: three;";
    let generated = "first: one;\nsecond: two;\nthird: three;";
    let map = generate(&sheet, source, "input.vcss", "output.css", generated);
    let value: serde_json::Value = serde_json::from_str(&map).unwrap();
    assert_eq!(value["mappings"], "AAEA;AACA;AACA");
  }

  #[test]
  fn trailing_newline_in_raw_node_does_not_shift_following_mappings() {
    let sheet = CssStylesheet {
      nodes: vec![
        CssNode::Raw("first: one;\n".into(), 1),
        CssNode::Raw("second: two;".into(), 2),
      ],
    };
    let source = "first: one;\nsecond: two;";
    let generated = "first: one;\nsecond: two;";
    let map = generate(&sheet, source, "input.vcss", "output.css", generated);
    let value: serde_json::Value = serde_json::from_str(&map).unwrap();
    assert_eq!(value["mappings"], "AAAA;AACA");
  }

  #[test]
  fn uppercase_charset_at_rule_is_not_mistaken_for_a_synthetic_prefix() {
    let sheet = CssStylesheet {
      nodes: vec![CssNode::Raw("@CHARSET \"UTF-8\";".into(), 1)],
    };
    let map = generate(
      &sheet,
      "@CHARSET \"UTF-8\";",
      "input.vass",
      "output.css",
      "@charset \"UTF-8\";\n",
    );
    let value: serde_json::Value = serde_json::from_str(&map).unwrap();
    assert_eq!(value["mappings"], "AAAA");
  }

  #[test]
  fn blank_generated_lines_remain_unmapped() {
    let sheet = CssStylesheet {
      nodes: vec![CssNode::Raw("a{}".into(), 1), CssNode::Raw("b{}".into(), 3)],
    };
    let map = generate(&sheet, "a\n\nb", "input.vass", "output.css", "a{}\n\nb{}\n");
    let value: serde_json::Value = serde_json::from_str(&map).unwrap();
    assert_eq!(value["mappings"].as_str().unwrap().split(';').count(), 3);
    assert!(value["mappings"].as_str().unwrap().contains(";;"));
  }

  #[test]
  fn vlq_encodes_positive_and_negative_deltas() {
    let mut output = String::new();
    encode_vlq(0, &mut output);
    encode_vlq(1, &mut output);
    encode_vlq(-1, &mut output);
    assert_eq!(output, "ACD");
  }
}
