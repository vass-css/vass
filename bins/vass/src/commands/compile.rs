//! Compile command
//!
//! Reads a `.vass`/`.vcss` file, parses, evaluates and writes CSS.
//! The core pipeline is exposed as [`compile_file`] so `watch` can reuse it.

use std::ffi::OsString;
use std::fs::OpenOptions;
use std::io::{IsTerminal, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use clap::Args as ClapArgs;
use vass_core::ast::css::{CssChild, CssNode, CssSourceFile};
use vass_transpiler::OutputStyle;

/// Compile a VASS file to CSS
#[derive(ClapArgs, Debug)]
pub struct Args {
  /// Input VASS file
  #[arg(value_name = "INPUT")]
  pub input: String,

  /// Output CSS file (stdout if not specified)
  #[arg(short, long, value_name = "OUTPUT")]
  pub output: Option<String>,

  /// Generate a Source Map v3 sidecar with UTF-16 columns and multi-source mappings
  #[arg(
    long,
    help = "Generate a Source Map v3 sidecar with UTF-16 columns and multi-source mappings"
  )]
  pub source_map: bool,

  /// Minify output
  #[arg(long)]
  pub minify: bool,

  /// Output style (expanded, compressed)
  #[arg(long, default_value = "expanded")]
  pub style: String,
}

/// Run the compile command
pub async fn run(args: Args) -> anyhow::Result<()> {
  let input = PathBuf::from(&args.input);

  let style = if args.minify {
    OutputStyle::Compressed
  } else {
    super::parse_style(&args.style)?
  };

  match &args.output {
    Some(path) => {
      let out = PathBuf::from(path);
      let bytes = if args.source_map {
        compile_file_with_source_map(&input, &out, style)?
      } else {
        compile_file(&input, Some(&out), style)?
      };
      println!("compiled {} -> {} ({} bytes)", args.input, path, bytes);
    }
    None if args.source_map => {
      anyhow::bail!("--source-map requires --output so the CSS and map can be written as files");
    }
    None => {
      compile_file(&input, None, style)?;
    }
  }

  Ok(())
}

/// Compile `input` once and write CSS to `output` (or stdout if `None`).
///
/// Returns the number of bytes written. Shared by `compile` and `watch`.
pub fn compile_file(
  input: &Path,
  output: Option<&Path>,
  style: OutputStyle,
) -> anyhow::Result<usize> {
  compile_file_internal(input, output, style, false)
}

/// Compile a stylesheet and write a Source Map v3 sidecar next to the CSS.
pub(crate) fn compile_file_with_source_map(
  input: &Path,
  output: &Path,
  style: OutputStyle,
) -> anyhow::Result<usize> {
  compile_file_internal(input, Some(output), style, true)
}

fn compile_file_internal(
  input: &Path,
  output: Option<&Path>,
  style: OutputStyle,
  include_source_map: bool,
) -> anyhow::Result<usize> {
  if include_source_map && output.is_none() {
    anyhow::bail!("source maps require a CSS output file");
  }

  let source = vass_io::read_to_string(input).map_err(|e| anyhow::anyhow!("{}", e))?;
  let syntax = vass_parser::detect_syntax(input);
  let sheet = vass_parser::parse(&source, syntax).map_err(|e| render_error(input, &e))?;
  let options = vass_evaluator::EvalOptions {
    entry: Some(input.to_path_buf()),
    load_paths: Vec::new(),
    loader: None,
  };
  let mut css =
    vass_evaluator::evaluate_with(&sheet, options).map_err(|e| render_error(input, &e))?;
  let rendered = vass_transpiler::render(&css, style);

  match output {
    Some(path) => {
      if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
      {
        std::fs::create_dir_all(parent)?;
      }

      if include_source_map {
        let map_path = source_map_path(path);
        let source_name = relative_source_name(input, path)?;
        let root_source = Arc::new(CssSourceFile::new(source_name, source.clone()));
        css.nodes = css
          .nodes
          .into_iter()
          .map(|node| node.with_source(root_source.clone()))
          .collect();
        for node in &mut css.nodes {
          relativize_source_names(node, path)?;
        }
        let output_name = path
          .file_name()
          .map(|name| name.to_string_lossy().into_owned())
          .unwrap_or_else(|| path.to_string_lossy().into_owned());
        let map = vass_transpiler::source_map::generate_multi_with_sources(
          &css,
          std::slice::from_ref(&root_source),
          &output_name,
          &rendered,
        );
        let map_reference = path_url_component(
          &map_path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| map_path.to_string_lossy().into_owned()),
        );

        let mut css_with_map = rendered;
        if !css_with_map.is_empty() && !css_with_map.ends_with('\n') {
          css_with_map.push('\n');
        }
        css_with_map.push_str("/*# sourceMappingURL=");
        css_with_map.push_str(&map_reference);
        css_with_map.push_str(" */\n");

        write_output_pair(path, css_with_map.as_bytes(), &map_path, map.as_bytes())?;
        Ok(css_with_map.len())
      } else {
        std::fs::write(path, &rendered)?;
        Ok(rendered.len())
      }
    }
    None => {
      print!("{}", rendered);
      Ok(rendered.len())
    }
  }
}

static OUTPUT_TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Append the .map suffix without converting a possibly non-UTF-8 path to text.
fn source_map_path(output: &Path) -> PathBuf {
  let mut path: OsString = output.as_os_str().to_os_string();
  path.push(".map");
  PathBuf::from(path)
}

/// Percent-encode a path for a source map URL. Slashes remain separators.
fn path_url_component(value: &str) -> String {
  let mut encoded = String::with_capacity(value.len());
  for byte in value.bytes() {
    if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~' | b'/' | b':') {
      encoded.push(byte as char);
    } else {
      encoded.push_str(&format!("%{byte:02X}"));
    }
  }
  encoded
}

/// Resolve the source relative to the CSS/map directory so nested inputs map
/// correctly (for example ../src/main.vass).
fn relative_source_name(input: &Path, output: &Path) -> anyhow::Result<String> {
  let input = std::fs::canonicalize(input)?;
  let output_parent = output
    .parent()
    .filter(|parent| !parent.as_os_str().is_empty())
    .unwrap_or_else(|| Path::new("."));
  let output_parent = std::fs::canonicalize(output_parent)?;

  let input_components: Vec<_> = input.components().collect();
  let output_components: Vec<_> = output_parent.components().collect();
  if input_components.first() != output_components.first() {
    return Ok(path_url_component(
      &input.to_string_lossy().replace('\\', "/"),
    ));
  }

  let common = input_components
    .iter()
    .zip(&output_components)
    .take_while(|(left, right)| left == right)
    .count();
  let mut relative = PathBuf::new();
  for component in &output_components[common..] {
    if matches!(component, Component::Normal(_)) {
      relative.push("..");
    }
  }
  for component in &input_components[common..] {
    if matches!(component, Component::Normal(_)) {
      relative.push(component.as_os_str());
    }
  }

  if relative.as_os_str().is_empty() {
    anyhow::bail!(
      "could not derive a relative source path for '{}'",
      input.display()
    );
  }
  Ok(path_url_component(
    &relative.to_string_lossy().replace('\\', "/"),
  ))
}

/// Replace absolute source paths in source-map metadata with paths relative
/// to the generated CSS file. Source contents are preserved unchanged.
fn relativize_source_names(node: &mut CssNode, output: &Path) -> anyhow::Result<()> {
  match node {
    CssNode::SourceMapped { source, node } => {
      if Path::new(&source.name).is_absolute() {
        *source = Arc::new(CssSourceFile::new(
          relative_source_name(Path::new(&source.name), output)?,
          source.content.clone(),
        ));
      }
      relativize_source_names(node.as_mut(), output)?;
    }
    CssNode::Rule { children, .. } => {
      for child in children {
        relativize_child_source_names(child, output)?;
      }
    }
    CssNode::AtRule {
      children, nodes, ..
    } => {
      for child in children {
        relativize_child_source_names(child, output)?;
      }
      for child in nodes {
        relativize_source_names(child, output)?;
      }
    }
    CssNode::Comment(_, _) | CssNode::Raw(_, _) => {}
  }
  Ok(())
}

fn relativize_child_source_names(child: &mut CssChild, output: &Path) -> anyhow::Result<()> {
  if let CssChild::SourceMapped { source, child } = child {
    if Path::new(&source.name).is_absolute() {
      *source = Arc::new(CssSourceFile::new(
        relative_source_name(Path::new(&source.name), output)?,
        source.content.clone(),
      ));
    }
    relativize_child_source_names(child.as_mut(), output)?;
  }
  Ok(())
}

fn unique_sibling_path(target: &Path, role: &str) -> PathBuf {
  let parent = target.parent().unwrap_or_else(|| Path::new("."));
  let name = target
    .file_name()
    .map(|name| name.to_string_lossy().into_owned())
    .unwrap_or_else(|| "vass-output".to_string());
  let id = OUTPUT_TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
  parent.join(format!(".{name}.{}.{}.{}", std::process::id(), id, role))
}

fn stage_output(target: &Path, role: &str, contents: &[u8]) -> anyhow::Result<PathBuf> {
  for _ in 0..128 {
    let candidate = unique_sibling_path(target, role);
    match OpenOptions::new()
      .write(true)
      .create_new(true)
      .open(&candidate)
    {
      Ok(mut file) => {
        if let Err(error) = file.write_all(contents).and_then(|_| file.sync_all()) {
          drop(file);
          let _ = std::fs::remove_file(&candidate);
          return Err(error.into());
        }
        return Ok(candidate);
      }
      Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
      Err(error) => return Err(error.into()),
    }
  }
  anyhow::bail!(
    "could not reserve a temporary output beside '{}'",
    target.display()
  )
}

fn backup_existing(target: &Path, role: &str) -> anyhow::Result<Option<PathBuf>> {
  match std::fs::symlink_metadata(target) {
    Ok(metadata) => {
      if !metadata.file_type().is_file() && !metadata.file_type().is_symlink() {
        anyhow::bail!("refusing to replace non-file output '{}'", target.display());
      }
      for _ in 0..128 {
        let backup = unique_sibling_path(target, role);
        if backup.exists() {
          continue;
        }
        std::fs::rename(target, &backup)?;
        return Ok(Some(backup));
      }
      anyhow::bail!("could not reserve a backup path for '{}'", target.display())
    }
    Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
    Err(error) => Err(error.into()),
  }
}

fn restore_output(target: &Path, backup: Option<&Path>) {
  let _ = std::fs::remove_file(target);
  if let Some(backup) = backup {
    let _ = std::fs::rename(backup, target);
  }
}

/// Stage both files before changing either destination, then roll back the
/// previous pair if an install rename fails. Temporary and backup files live
/// beside their destinations to keep renames on the same filesystem.
fn write_output_pair(
  css_path: &Path,
  css: &[u8],
  map_path: &Path,
  map: &[u8],
) -> anyhow::Result<()> {
  for path in [css_path, map_path] {
    if let Ok(metadata) = std::fs::symlink_metadata(path)
      && !metadata.file_type().is_file()
      && !metadata.file_type().is_symlink()
    {
      anyhow::bail!("refusing to replace non-file output '{}'", path.display());
    }
  }

  let css_temp = stage_output(css_path, "css-tmp", css)?;
  let map_temp = match stage_output(map_path, "map-tmp", map) {
    Ok(path) => path,
    Err(error) => {
      let _ = std::fs::remove_file(&css_temp);
      return Err(error);
    }
  };

  let css_backup = match backup_existing(css_path, "css-backup") {
    Ok(path) => path,
    Err(error) => {
      let _ = std::fs::remove_file(&css_temp);
      let _ = std::fs::remove_file(&map_temp);
      return Err(error);
    }
  };
  let map_backup = match backup_existing(map_path, "map-backup") {
    Ok(path) => path,
    Err(error) => {
      restore_output(css_path, css_backup.as_deref());
      let _ = std::fs::remove_file(&css_temp);
      let _ = std::fs::remove_file(&map_temp);
      return Err(error);
    }
  };

  if let Err(error) = std::fs::rename(&css_temp, css_path) {
    restore_output(css_path, css_backup.as_deref());
    restore_output(map_path, map_backup.as_deref());
    let _ = std::fs::remove_file(&css_temp);
    let _ = std::fs::remove_file(&map_temp);
    return Err(error.into());
  }
  if let Err(error) = std::fs::rename(&map_temp, map_path) {
    restore_output(css_path, css_backup.as_deref());
    restore_output(map_path, map_backup.as_deref());
    let _ = std::fs::remove_file(&map_temp);
    return Err(error.into());
  }

  if let Some(backup) = css_backup {
    let _ = std::fs::remove_file(backup);
  }
  if let Some(backup) = map_backup {
    let _ = std::fs::remove_file(backup);
  }
  Ok(())
}

/// Format an error as an ESLint-crisp block: a heavy rule, a
/// `file 🔥 1 error 🔥` headline, the offending source line with an `↑`
/// caret under the exact column and a `└─ ✖ message [ code ]` row, plus
/// any help/notes. Falls back to the message-only layout when the source
/// can't be re-read (virtual/generated inputs).
///
/// Shared by `compile`, `watch` and `build`.
pub(crate) fn render_error(file: &Path, err: &vass_core::error::Error) -> anyhow::Error {
  let mut e = err.clone();
  if e.file.is_none() {
    e.file = Some(file.display().to_string());
  }
  let color = vass_core::error::color_enabled(std::io::stderr().is_terminal());
  let text =
    vass_core::error::render::render(&e, &|path| vass_io::read_to_string(path).ok(), color);
  anyhow::anyhow!("{}", text.trim_end())
}

#[cfg(test)]
mod source_map_tests {
  use super::*;
  use tempfile::tempdir;

  #[test]
  fn source_maps_accept_builtin_modules() {
    let temp = tempdir().unwrap();
    let input = temp.path().join("main.vcss");
    let output = temp.path().join("dist").join("main.css");
    std::fs::write(
      &input,
      "@use \"vass:math\"; .card { width: math.floor(3px); }",
    )
    .unwrap();

    compile_file_with_source_map(&input, &output, OutputStyle::Expanded).unwrap();
    let map: serde_json::Value =
      serde_json::from_slice(&std::fs::read(source_map_path(&output)).unwrap()).unwrap();
    assert_eq!(map["sources"].as_array().unwrap().len(), 1);
    assert_eq!(map["sources"][0], "../main.vcss");
  }

  #[test]
  fn source_maps_keep_entry_source_for_empty_stylesheets() {
    let temp = tempdir().unwrap();
    let input = temp.path().join("empty.vcss");
    let output = temp.path().join("dist").join("empty.css");
    std::fs::write(&input, "").unwrap();

    compile_file_with_source_map(&input, &output, OutputStyle::Expanded).unwrap();
    let map: serde_json::Value =
      serde_json::from_slice(&std::fs::read(source_map_path(&output)).unwrap()).unwrap();

    assert_eq!(map["sources"], serde_json::json!(["../empty.vcss"]));
    assert_eq!(map["sourcesContent"], serde_json::json!([""]));
    assert_eq!(map["mappings"], "");
  }

  #[test]
  fn source_maps_include_use_forward_import_and_entry_sources() {
    let temp = tempdir().unwrap();
    let source_dir = temp.path().join("src");
    let output = temp.path().join("dist").join("css").join("bundle.css");
    std::fs::create_dir_all(&source_dir).unwrap();

    let tokens = source_dir.join("_tokens.vcss");
    let forwarder = source_dir.join("_forwarder.vcss");
    let legacy = source_dir.join("legacy.vcss");
    let input = source_dir.join("main.vcss");
    std::fs::write(&tokens, "$accent: red;\n.token { color: $accent; }\n").unwrap();
    std::fs::write(
      &forwarder,
      "@forward \"tokens\";\n.forwarded { color: green; }\n",
    )
    .unwrap();
    std::fs::write(&legacy, ".legacy { color: blue; }\n").unwrap();
    std::fs::write(
      &input,
      "@use \"forwarder\";\n@import \"legacy.vcss\";\n.main { color: forwarder.$accent; }\n",
    )
    .unwrap();

    compile_file_with_source_map(&input, &output, OutputStyle::Expanded).unwrap();
    let css = std::fs::read_to_string(&output).unwrap();
    let map: serde_json::Value =
      serde_json::from_slice(&std::fs::read(source_map_path(&output)).unwrap()).unwrap();
    let sources = map["sources"].as_array().unwrap();

    assert_eq!(
      sources.len(),
      4,
      "all four contributing files must be listed: {sources:?}"
    );
    assert!(sources.iter().any(|s| s == "../../src/_tokens.vcss"));
    assert!(sources.iter().any(|s| s == "../../src/_forwarder.vcss"));
    assert!(sources.iter().any(|s| s == "../../src/legacy.vcss"));
    assert!(sources.iter().any(|s| s == "../../src/main.vcss"));
    assert_eq!(map["sourcesContent"].as_array().unwrap().len(), 4);
    assert!(css.contains(".token"));
    assert!(css.contains(".forwarded"));
    assert!(css.contains(".legacy"));
    assert!(css.contains(".main"));
    assert!(!map["mappings"].as_str().unwrap().is_empty());
  }

  #[test]
  fn source_map_source_path_is_relative_to_the_css_directory() {
    let temp = tempdir().unwrap();
    let input = temp
      .path()
      .join("src")
      .join("components")
      .join("button.vcss");
    let output = temp.path().join("dist").join("css").join("button.css");
    std::fs::create_dir_all(input.parent().unwrap()).unwrap();
    std::fs::write(&input, ".button { color: red; }").unwrap();
    std::fs::create_dir_all(output.parent().unwrap()).unwrap();

    let source_name = relative_source_name(&input, &output).unwrap();
    assert_eq!(source_name, "../../src/components/button.vcss");
  }

  #[test]
  fn source_map_paths_encode_spaces_and_unicode() {
    assert_eq!(
      path_url_component("../src/my file- বাংলা.vass"),
      "../src/my%20file-%20%E0%A6%AC%E0%A6%BE%E0%A6%82%E0%A6%B2%E0%A6%BE.vass"
    );
    let output = Path::new("dist/main.css");
    assert_eq!(source_map_path(output), PathBuf::from("dist/main.css.map"));
  }

  #[test]
  fn output_pair_replaces_existing_css_and_map_together() {
    let temp = tempdir().unwrap();
    let css = temp.path().join("main.css");
    let map = temp.path().join("main.css.map");
    std::fs::write(&css, "old css").unwrap();
    std::fs::write(&map, "old map").unwrap();

    write_output_pair(&css, b"new css", &map, b"new map").unwrap();

    assert_eq!(std::fs::read(&css).unwrap(), b"new css");
    assert_eq!(std::fs::read(&map).unwrap(), b"new map");
  }

  #[test]
  fn output_pair_refuses_non_file_targets_without_destroying_existing_output() {
    let temp = tempdir().unwrap();
    let css = temp.path().join("main.css");
    let map = temp.path().join("main.css.map");
    std::fs::write(&css, "previous css").unwrap();
    std::fs::create_dir(&map).unwrap();
    std::fs::write(map.join("marker"), "keep").unwrap();

    assert!(write_output_pair(&css, b"new css", &map, b"new map").is_err());

    assert_eq!(std::fs::read_to_string(css).unwrap(), "previous css");
    assert_eq!(std::fs::read_to_string(map.join("marker")).unwrap(), "keep");
  }

  #[test]
  fn compile_writes_css_and_source_map_sidecar() {
    let temp = tempdir().unwrap();
    let input = temp.path().join("source.vass");
    let output = temp.path().join("dist").join("style.css");
    std::fs::write(&input, ".card\n  color: red\n").unwrap();

    let bytes = compile_file_with_source_map(&input, &output, OutputStyle::Expanded).unwrap();
    let css = std::fs::read_to_string(&output).unwrap();
    let map_path = PathBuf::from(format!("{}.map", output.to_string_lossy()));
    let map_text = std::fs::read_to_string(&map_path).unwrap();
    let map: serde_json::Value = serde_json::from_str(&map_text).unwrap();

    assert_eq!(bytes, css.len());
    assert!(css.contains("sourceMappingURL=style.css.map"));
    assert_eq!(map["version"], 3);
    assert_eq!(map["file"], "style.css");
    assert_eq!(map["sources"][0], "../source.vass");
    assert_eq!(map["sourcesContent"][0], ".card\n  color: red\n");
    assert!(!map["mappings"].as_str().unwrap().is_empty());
  }

  #[test]
  fn compile_writes_compressed_css_and_source_map_sidecar() {
    let temp = tempdir().unwrap();
    let input = temp.path().join("source.vcss");
    let output = temp.path().join("dist").join("style.css");
    std::fs::write(&input, ".card { color: red; }").unwrap();

    compile_file_with_source_map(&input, &output, OutputStyle::Compressed).unwrap();
    let css = std::fs::read_to_string(&output).unwrap();
    let map: serde_json::Value =
      serde_json::from_slice(&std::fs::read(source_map_path(&output)).unwrap()).unwrap();

    assert!(css.starts_with(".card{color:red}\\n"), "{css}");
    assert!(css.contains("sourceMappingURL=style.css.map"), "{css}");
    assert_eq!(map["version"], 3);
    assert!(!map["mappings"].as_str().unwrap().is_empty());
  }
}
