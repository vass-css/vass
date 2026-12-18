//! Windows/native subprocess coverage for release-binary CLI features.

use std::process::Command;

fn vass_bin() -> &'static str {
  env!("CARGO_BIN_EXE_vass")
}

#[test]
fn compile_source_map_writes_css_and_v3_sidecar() {
  let dir = tempfile::tempdir().expect("temporary directory");
  let input = dir.path().join("input.vcss");
  let output = dir.path().join("dist").join("style.css");
  let map_path = std::path::PathBuf::from(format!("{}.map", output.display()));

  std::fs::write(&input, ".card {\n  color: red;\n}\n").expect("write input");

  let result = Command::new(vass_bin())
    .arg("compile")
    .arg(&input)
    .arg("--source-map")
    .arg("--output")
    .arg(&output)
    .output()
    .expect("run vass compile");

  assert!(
    result.status.success(),
    "source-map CLI failed (status: {:?})\nstdout: {}\nstderr: {}",
    result.status.code(),
    String::from_utf8_lossy(&result.stdout),
    String::from_utf8_lossy(&result.stderr)
  );

  let css = std::fs::read_to_string(&output).expect("read CSS output");
  let map_text = std::fs::read_to_string(&map_path).expect("read source-map sidecar");
  let map: serde_json::Value =
    serde_json::from_str(&map_text).expect("source-map sidecar must be valid JSON");

  assert!(css.contains("sourceMappingURL=style.css.map"), "{css}");
  assert_eq!(map["version"], 3);
  assert_eq!(map["file"], "style.css");
  assert_eq!(map["sources"][0], "input.vcss");
  assert_eq!(
    map["sourcesContent"][0],
    ".card {\n  color: red;\n}\n"
  );
  assert!(
    !map["mappings"].as_str().unwrap_or_default().is_empty(),
    "source-map mappings must not be empty"
  );
}

#[test]
fn compile_help_does_not_mark_source_maps_unsupported() {
  let result = Command::new(vass_bin())
    .args(["compile", "--help"])
    .output()
    .expect("run vass compile --help");

  assert!(result.status.success());
  let help = String::from_utf8_lossy(&result.stdout);
  assert!(
    !help.to_ascii_lowercase().contains("not supported yet"),
    "CLI help still describes source maps as unsupported:\n{help}"
  );
}
