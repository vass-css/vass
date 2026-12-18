//! Compile command
//!
//! Reads a `.vass`/`.vcss` file, parses, evaluates and writes CSS.
//! The core pipeline is exposed as [`compile_file`] so `watch` can reuse it.

use std::io::IsTerminal;
use std::path::{Path, PathBuf};

use clap::Args as ClapArgs;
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

  /// Generate a Source Map v3 sidecar (line-level mappings)
  #[arg(long, help = "Generate a Source Map v3 sidecar (line-level mappings)")]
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
fn compile_file_with_source_map(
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
  let css = vass_evaluator::evaluate_with(&sheet, options).map_err(|e| render_error(input, &e))?;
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
        let map_path = PathBuf::from(format!("{}.map", path.to_string_lossy()));
        let source_name = input
          .file_name()
          .map(|name| name.to_string_lossy().into_owned())
          .unwrap_or_else(|| input.to_string_lossy().into_owned());
        let output_name = path
          .file_name()
          .map(|name| name.to_string_lossy().into_owned())
          .unwrap_or_else(|| path.to_string_lossy().into_owned());
        let map = vass_transpiler::source_map::generate(
          &css,
          &source,
          &source_name,
          &output_name,
          &rendered,
        );
        let map_reference = map_path
          .file_name()
          .map(|name| name.to_string_lossy().into_owned())
          .unwrap_or_else(|| map_path.to_string_lossy().into_owned());

        let mut css_with_map = rendered;
        if !css_with_map.is_empty() && !css_with_map.ends_with('\n') {
          css_with_map.push('\n');
        }
        css_with_map.push_str("/*# sourceMappingURL=");
        css_with_map.push_str(&map_reference);
        css_with_map.push_str(" */\n");

        std::fs::write(&map_path, map)?;
        if let Err(error) = std::fs::write(path, &css_with_map) {
          let _ = std::fs::remove_file(&map_path);
          return Err(error.into());
        }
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
    assert_eq!(map["sources"][0], "source.vass");
    assert_eq!(map["sourcesContent"][0], ".card\n  color: red\n");
    assert!(!map["mappings"].as_str().unwrap().is_empty());
  }
}
