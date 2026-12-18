//! Source Map v3 generation for compiled CSS.
//!
//! Mappings retain source-file identity and UTF-16 original columns. The
//! evaluator wraps emitted nodes/children with their originating source file;
//! the generator converts those locations into standard Base64 VLQ segments.

use std::sync::Arc;

use serde_json::json;
use vass_core::ast::css::{CssChild, CssNode, CssSourceFile, CssStylesheet};

#[derive(Clone)]
struct Mapping {
  generated_line: usize,
  generated_column: u32,
  source: Arc<CssSourceFile>,
  original_line: u32,
  original_column: u32,
}

/// Generate a Source Map v3 document for a single-source stylesheet.
///
/// This compatibility entry point tags the stylesheet with the supplied
/// source and delegates to the multi-source generator.
pub fn generate(
  sheet: &CssStylesheet,
  source: &str,
  source_name: &str,
  output_name: &str,
  generated_css: &str,
) -> String {
  let source = Arc::new(CssSourceFile::new(source_name, source));
  let tagged = CssStylesheet {
    nodes: sheet
      .nodes
      .iter()
      .cloned()
      .map(|node| node.with_source(source.clone()))
      .collect(),
  };
  generate_multi_with_sources(
    &tagged,
    std::slice::from_ref(&source),
    output_name,
    generated_css,
  )
}

/// Generate a Source Map v3 document for CSS emitted from one or more files.
///
/// CSS AST source wrappers identify the correct source for each emitted node.
/// Original columns and generated columns are encoded as UTF-16 code units,
/// as required by source-map consumers in JavaScript tooling.
pub fn generate_multi(sheet: &CssStylesheet, output_name: &str, generated_css: &str) -> String {
  generate_multi_with_sources(sheet, &[], output_name, generated_css)
}

/// Generate a multi-source map while retaining source files even when they
/// emit no CSS (for example, an empty entry stylesheet).
pub fn generate_multi_with_sources(
  sheet: &CssStylesheet,
  additional_sources: &[Arc<CssSourceFile>],
  output_name: &str,
  generated_css: &str,
) -> String {
  let mut sources: Vec<Arc<CssSourceFile>> = Vec::new();
  for source in additional_sources {
    register_source(&mut sources, source.clone());
  }
  collect_source_files(&sheet.nodes, &mut sources);

  let mut collected = Vec::new();
  let mut generated_cursor = 0usize;
  for node in &sheet.nodes {
    collect_node(
      node,
      None,
      generated_css,
      &mut generated_cursor,
      &mut collected,
    );
  }

  let mut indexed = Vec::with_capacity(collected.len());
  for mapping in collected {
    let source_index = sources
      .iter()
      .position(|source| source.name == mapping.source.name)
      .unwrap_or_else(|| {
        register_source(&mut sources, mapping.source.clone());
        sources.len() - 1
      });
    indexed.push((mapping, source_index as i64));
  }
  indexed.sort_by_key(|(mapping, _)| (mapping.generated_line, mapping.generated_column));

  let sources_content: Vec<&str> = sources
    .iter()
    .map(|source| source.content.as_str())
    .collect();
  let source_names: Vec<&str> = sources.iter().map(|source| source.name.as_str()).collect();
  let mappings = encode_mappings(&indexed, generated_css.lines().count().max(1));

  json!({
    "version": 3,
    "file": output_name,
    "sourceRoot": "",
    "sources": source_names,
    "sourcesContent": sources_content,
    "names": [],
    "mappings": mappings,
  })
  .to_string()
}

fn register_source(sources: &mut Vec<Arc<CssSourceFile>>, source: Arc<CssSourceFile>) {
  if !sources.iter().any(|existing| existing.name == source.name) {
    sources.push(source);
  }
}

fn collect_source_files(nodes: &[CssNode], sources: &mut Vec<Arc<CssSourceFile>>) {
  for node in nodes {
    match node {
      CssNode::SourceMapped { source, node } => {
        register_source(sources, source.clone());
        collect_source_files_in_node(node, sources);
      }
      CssNode::Rule { children, .. } => collect_child_source_files(children, sources),
      CssNode::AtRule {
        children, nodes, ..
      } => {
        collect_child_source_files(children, sources);
        collect_source_files(nodes, sources);
      }
      CssNode::Comment(..) | CssNode::Raw(..) => {}
    }
  }
}

fn collect_source_files_in_node(node: &CssNode, sources: &mut Vec<Arc<CssSourceFile>>) {
  match node {
    CssNode::SourceMapped { source, node } => {
      register_source(sources, source.clone());
      collect_source_files_in_node(node, sources);
    }
    CssNode::Rule { children, .. } => collect_child_source_files(children, sources),
    CssNode::AtRule {
      children, nodes, ..
    } => {
      collect_child_source_files(children, sources);
      collect_source_files(nodes, sources);
    }
    CssNode::Comment(..) | CssNode::Raw(..) => {}
  }
}

fn collect_child_source_files(children: &[CssChild], sources: &mut Vec<Arc<CssSourceFile>>) {
  for child in children {
    if let CssChild::SourceMapped { source, child } = child {
      register_source(sources, source.clone());
      collect_child_source_files(std::slice::from_ref(child.as_ref()), sources);
    }
  }
}

fn collect_node(
  node: &CssNode,
  inherited_source: Option<Arc<CssSourceFile>>,
  generated_css: &str,
  generated_cursor: &mut usize,
  output: &mut Vec<Mapping>,
) {
  match node {
    CssNode::SourceMapped { source, node } => {
      collect_node(
        node,
        Some(source.clone()),
        generated_css,
        generated_cursor,
        output,
      );
    }
    CssNode::Rule {
      selector,
      children,
      open_line,
      close_line,
      group: _,
    } => {
      if let Some(source) = inherited_source.as_ref() {
        push_mapping(
          selector,
          source,
          *open_line,
          &[selector.as_str()],
          generated_css,
          generated_cursor,
          output,
        );
      }
      collect_children(
        children,
        inherited_source.clone(),
        generated_css,
        generated_cursor,
        output,
      );
      if let Some(source) = inherited_source.as_ref() {
        push_mapping(
          "}",
          source,
          *close_line,
          &["}"],
          generated_css,
          generated_cursor,
          output,
        );
      }
    }
    CssNode::AtRule {
      header,
      children,
      nodes,
      open_line,
      close_line,
      group: _,
    } => {
      if let Some(source) = inherited_source.as_ref() {
        push_mapping(
          header,
          source,
          *open_line,
          &[header.as_str()],
          generated_css,
          generated_cursor,
          output,
        );
      }
      collect_children(
        children,
        inherited_source.clone(),
        generated_css,
        generated_cursor,
        output,
      );
      for child in nodes {
        collect_node(
          child,
          inherited_source.clone(),
          generated_css,
          generated_cursor,
          output,
        );
      }
      if let Some(source) = inherited_source.as_ref() {
        push_mapping(
          "}",
          source,
          *close_line,
          &["}"],
          generated_css,
          generated_cursor,
          output,
        );
      }
    }
    CssNode::Comment(text, line) => {
      if let Some(source) = inherited_source.as_ref() {
        push_multiline_mapping(text, source, *line, generated_css, generated_cursor, output);
      }
    }
    CssNode::Raw(text, line) => {
      if let Some(source) = inherited_source.as_ref() {
        push_multiline_mapping(text, source, *line, generated_css, generated_cursor, output);
      }
    }
  }
}

fn collect_children(
  children: &[CssChild],
  inherited_source: Option<Arc<CssSourceFile>>,
  generated_css: &str,
  generated_cursor: &mut usize,
  output: &mut Vec<Mapping>,
) {
  for child in children {
    match child {
      CssChild::SourceMapped { source, child } => collect_child(
        child,
        Some(source.clone()),
        generated_css,
        generated_cursor,
        output,
      ),
      other => collect_child(
        other,
        inherited_source.clone(),
        generated_css,
        generated_cursor,
        output,
      ),
    }
  }
}

fn collect_child(
  child: &CssChild,
  source: Option<Arc<CssSourceFile>>,
  generated_css: &str,
  generated_cursor: &mut usize,
  output: &mut Vec<Mapping>,
) {
  match child {
    CssChild::SourceMapped { source, child } => collect_child(
      child,
      Some(source.clone()),
      generated_css,
      generated_cursor,
      output,
    ),
    CssChild::Decl(decl, line) => {
      if let Some(source) = source.as_ref()
        && push_mapping(
          &decl.prop,
          source,
          *line,
          &[decl.prop.as_str()],
          generated_css,
          generated_cursor,
          output,
        )
      {
        push_declaration_value_mapping(
          &decl.prop,
          source,
          *line,
          generated_css,
          generated_cursor,
          output,
        );
      }
    }
    CssChild::Comment(text, line) => {
      if let Some(source) = source.as_ref() {
        push_multiline_mapping(text, source, *line, generated_css, generated_cursor, output);
      }
    }
  }
}

fn push_multiline_mapping(
  text: &str,
  source: &Arc<CssSourceFile>,
  start_line: u32,
  generated_css: &str,
  generated_cursor: &mut usize,
  output: &mut Vec<Mapping>,
) {
  for (offset, line) in text.lines().enumerate() {
    let line_number = start_line.saturating_add(offset as u32);
    push_mapping(
      line,
      source,
      line_number,
      &[line.trim()],
      generated_css,
      generated_cursor,
      output,
    );
  }
}

fn push_mapping(
  generated_needle: &str,
  source: &Arc<CssSourceFile>,
  original_line: u32,
  source_needles: &[&str],
  generated_css: &str,
  generated_cursor: &mut usize,
  output: &mut Vec<Mapping>,
) -> bool {
  let Some((generated_line, generated_column)) =
    find_generated_position(generated_css, generated_needle, generated_cursor)
  else {
    return false;
  };
  let original_column = source_column(&source.content, original_line, source_needles);
  push_mapping_at_column(
    generated_line,
    generated_column,
    source,
    original_line,
    original_column,
    output,
  );
  true
}

fn push_mapping_at_column(
  generated_line: usize,
  generated_column: u32,
  source: &Arc<CssSourceFile>,
  original_line: u32,
  original_column: u32,
  output: &mut Vec<Mapping>,
) {
  output.push(Mapping {
    generated_line,
    generated_column,
    source: source.clone(),
    original_line: original_line.saturating_sub(1),
    original_column,
  });
}

fn push_declaration_value_mapping(
  property: &str,
  source: &Arc<CssSourceFile>,
  original_line: u32,
  generated_css: &str,
  generated_cursor: &mut usize,
  output: &mut Vec<Mapping>,
) {
  let Some((generated_line, generated_column)) =
    find_generated_value_position(generated_css, generated_cursor)
  else {
    return;
  };
  let original_column = declaration_value_column(&source.content, original_line, property)
    .unwrap_or_else(|| source_column(&source.content, original_line, &[property]));
  push_mapping_at_column(
    generated_line,
    generated_column,
    source,
    original_line,
    original_column,
    output,
  );
}

fn find_generated_value_position(generated_css: &str, cursor: &mut usize) -> Option<(usize, u32)> {
  let remaining = generated_css.get(*cursor..)?;
  let line_end = remaining.find('\n').unwrap_or(remaining.len());
  let line = &remaining[..line_end];
  let colon = line.find(':')?;
  let after_colon = *cursor + colon + 1;
  let value_offset = generated_css
    .get(after_colon..)?
    .char_indices()
    .find(|(_, character)| !character.is_whitespace())
    .map(|(offset, _)| after_colon + offset)?;
  *cursor = value_offset;

  let prefix = generated_css.get(..value_offset)?;
  let generated_line = prefix.bytes().filter(|byte| *byte == b'\n').count();
  let generated_column = prefix
    .rsplit('\n')
    .next()
    .unwrap_or_default()
    .encode_utf16()
    .count()
    .min(u32::MAX as usize) as u32;
  Some((generated_line, generated_column))
}

fn declaration_value_column(source: &str, line: u32, property: &str) -> Option<u32> {
  let line_text = source.lines().nth(line.checked_sub(1)? as usize)?;
  let property_start = line_text.find(property)?;
  let after_property = property_start + property.len();
  let colon = line_text.get(after_property..)?.find(':')? + after_property;
  let after_colon = colon + 1;
  let value_start = line_text
    .get(after_colon..)?
    .char_indices()
    .find(|(_, character)| !character.is_whitespace())
    .map(|(offset, _)| after_colon + offset)?;
  Some(
    line_text[..value_start]
      .encode_utf16()
      .count()
      .min(u32::MAX as usize) as u32,
  )
}

fn find_generated_position(
  generated_css: &str,
  needle: &str,
  cursor: &mut usize,
) -> Option<(usize, u32)> {
  if needle.is_empty() || *cursor > generated_css.len() {
    return None;
  }
  let relative = generated_css.get(*cursor..)?.find(needle)?;
  let byte_index = *cursor + relative;
  *cursor = byte_index.saturating_add(needle.len());

  let prefix = generated_css.get(..byte_index)?;
  let line = prefix.bytes().filter(|byte| *byte == b'\n').count();
  let column_text = prefix.rsplit('\n').next().unwrap_or_default();
  Some((
    line,
    column_text.encode_utf16().count().min(u32::MAX as usize) as u32,
  ))
}

fn source_column(source: &str, line: u32, needles: &[&str]) -> u32 {
  if line == 0 {
    return 0;
  }
  let Some(line_text) = source.lines().nth(line.saturating_sub(1) as usize) else {
    return 0;
  };

  let byte_column = needles
    .iter()
    .filter(|needle| !needle.is_empty())
    .find_map(|needle| line_text.find(needle))
    .unwrap_or_else(|| {
      line_text
        .char_indices()
        .find(|(_, character)| !character.is_whitespace())
        .map(|(index, _)| index)
        .unwrap_or(0)
    });
  line_text[..byte_column]
    .encode_utf16()
    .count()
    .min(u32::MAX as usize) as u32
}

fn encode_mappings(mappings: &[(Mapping, i64)], generated_line_count: usize) -> String {
  let mut encoded = String::new();
  let mut index = 0usize;
  let mut previous_source = 0i64;
  let mut previous_original_line = 0i64;
  let mut previous_original_column = 0i64;

  for generated_line in 0..generated_line_count {
    if generated_line > 0 {
      encoded.push(';');
    }
    let mut previous_generated_column = 0i64;
    let mut first_segment = true;
    while index < mappings.len() && mappings[index].0.generated_line == generated_line {
      let (mapping, source_index) = &mappings[index];
      if !first_segment {
        encoded.push(',');
      }
      let generated_column = mapping.generated_column as i64;
      encode_vlq(generated_column - previous_generated_column, &mut encoded);
      encode_vlq(*source_index - previous_source, &mut encoded);
      encode_vlq(
        mapping.original_line as i64 - previous_original_line,
        &mut encoded,
      );
      encode_vlq(
        mapping.original_column as i64 - previous_original_column,
        &mut encoded,
      );
      previous_generated_column = generated_column;
      previous_source = *source_index;
      previous_original_line = mapping.original_line as i64;
      previous_original_column = mapping.original_column as i64;
      first_segment = false;
      index += 1;
    }
  }
  encoded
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
    CssNode::SourceMapped { node, .. } => contains_charset(std::slice::from_ref(node.as_ref())),
    CssNode::AtRule { header, nodes, .. } => is_charset_rule(header) || contains_charset(nodes),
    CssNode::Raw(text, _) => is_charset_rule(text),
    CssNode::Rule { .. } | CssNode::Comment(_, _) => false,
  })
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
    assert!(value["mappings"].as_str().unwrap().contains(','));
  }

  #[test]
  fn source_map_uses_utf16_original_columns() {
    let source = "  .card {\n    color: red;\n  }\n";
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
    assert_eq!(value["sourcesContent"][0], source);
    // The first generated selector maps to source column 2; the declaration
    // maps to its source column 4, both counted as UTF-16 code units.
    assert!(value["mappings"].as_str().unwrap().starts_with("AAAE"));
    assert!(value["mappings"].as_str().unwrap().contains(","));
  }

  #[test]
  fn generated_and_original_columns_count_emoji_as_two_utf16_units() {
    let source = "/* 😀 */ .card { color: red; }";
    let sheet = CssStylesheet {
      nodes: vec![CssNode::Rule {
        selector: ".card".into(),
        children: vec![CssChild::Decl(
          CssDecl {
            prop: "color".into(),
            value: "red".into(),
          },
          1,
        )],
        group: 0,
        open_line: 1,
        close_line: 1,
      }],
    };
    let map = generate(
      &sheet,
      source,
      "input.vcss",
      "output.css",
      "/* 😀 */ .card { color: red; }",
    );
    let value: serde_json::Value = serde_json::from_str(&map).unwrap();
    // "/* 😀 */ " occupies 9 UTF-16 code units, not 11 UTF-8 bytes.
    assert!(value["mappings"].as_str().unwrap().starts_with("SAAS"));
  }

  #[test]
  fn source_map_can_encode_multiple_source_files() {
    let first = Arc::new(CssSourceFile::new(
      "src/_colors.vcss",
      ".red {\n  color: red;\n}\n",
    ));
    let second = Arc::new(CssSourceFile::new(
      "src/main.vcss",
      ".blue {\n  color: blue;\n}\n",
    ));
    let first_node = CssNode::Rule {
      selector: ".red".into(),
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
    }
    .with_source(first);
    let second_node = CssNode::Rule {
      selector: ".blue".into(),
      children: vec![CssChild::Decl(
        CssDecl {
          prop: "color".into(),
          value: "blue".into(),
        },
        2,
      )],
      group: 1,
      open_line: 1,
      close_line: 3,
    }
    .with_source(second);
    let sheet = CssStylesheet {
      nodes: vec![first_node, second_node],
    };

    let map = generate_multi(
      &sheet,
      "bundle.css",
      ".red {\n  color: red;\n}\n.blue {\n  color: blue;\n}\n",
    );
    let value: serde_json::Value = serde_json::from_str(&map).unwrap();
    assert_eq!(
      value["sources"],
      json!(["src/_colors.vcss", "src/main.vcss"])
    );
    assert_eq!(value["sourcesContent"][0], ".red {\n  color: red;\n}\n");
    assert_eq!(value["sourcesContent"][1], ".blue {\n  color: blue;\n}\n");
    let mappings = value["mappings"].as_str().unwrap();
    assert!(!mappings.is_empty());
    assert!(
      mappings
        .split(';')
        .any(|line| line.split(',').filter(|segment| !segment.is_empty()).count() >= 2),
      "the generated map must include segments for multiple source files"
    );
  }

  #[test]
  fn compressed_output_has_multiple_generated_column_segments() {
    let source = ".a { color: red; }\n.b { color: blue; }";
    let sheet = CssStylesheet {
      nodes: vec![
        CssNode::Rule {
          selector: ".a".into(),
          children: vec![CssChild::Decl(
            CssDecl {
              prop: "color".into(),
              value: "red".into(),
            },
            1,
          )],
          group: 0,
          open_line: 1,
          close_line: 1,
        },
        CssNode::Rule {
          selector: ".b".into(),
          children: vec![CssChild::Decl(
            CssDecl {
              prop: "color".into(),
              value: "blue".into(),
            },
            2,
          )],
          group: 1,
          open_line: 2,
          close_line: 2,
        },
      ],
    };

    let map = generate(
      &sheet,
      source,
      "input.vcss",
      "bundle.css",
      ".a{color:red}.b{color:blue}\n",
    );
    let value: serde_json::Value = serde_json::from_str(&map).unwrap();
    let first_line = value["mappings"]
      .as_str()
      .unwrap()
      .split(';')
      .next()
      .unwrap();
    assert!(first_line.matches(',').count() >= 5);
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
