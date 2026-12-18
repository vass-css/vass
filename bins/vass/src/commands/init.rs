//! Init command

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

use clap::Args as ClapArgs;

/// Initialize a new VASS project.
#[derive(ClapArgs, Debug)]
pub struct Args {
  /// Project directory to create or initialize.
  #[arg(value_name = "NAME")]
  pub name: String,

  /// Use VCSS-style syntax (.vcss) instead of indented (.vass).
  #[arg(long)]
  pub vcss: bool,
}

/// Run the init command.
pub async fn run(args: Args) -> anyhow::Result<()> {
  if args.name.trim().is_empty() {
    anyhow::bail!("project directory cannot be empty");
  }

  let project_path = Path::new(&args.name);
  let extension = if args.vcss { "vcss" } else { "vass" };
  let main_file = project_path.join("src").join(format!("main.{extension}"));
  let config_file = project_path.join("vass.toml");

  // Refuse to overwrite any project-owned file.
  for existing in [&main_file, &config_file] {
    if existing.exists() {
      anyhow::bail!(
        "refusing to overwrite existing project file '{}'",
        existing.display()
      );
    }
  }

  fs::create_dir_all(project_path.join("src"))?;
  fs::create_dir_all(project_path.join("dist"))?;

  let content = if args.vcss {
    r#"// Main VASS stylesheet
// Project: {name}

$primary-color: #3498db;
$secondary-color: #2ecc71;
$spacing: 1rem;

body {
    margin: 0;
    padding: $spacing;
}

.container {
    max-width: 1200px;
    margin: 0 auto;
}
"#
    .replace("{name}", &args.name)
  } else {
    r#"// Main VASS stylesheet
// Project: {name}

$primary-color: #3498db
$secondary-color: #2ecc71
$spacing: 1rem

body
  margin: 0
  padding: $spacing

.container
  max-width: 1200px
  margin: 0 auto
"#
    .replace("{name}", &args.name)
  };

  write_new_file(&main_file, &content)?;

  // Keep the scaffold's project metadata and suggested compile settings, but
  // do not enable source maps: VASS 1.0 does not implement them yet. The CLI
  // does not automatically consume vass.toml, so the next-step command below
  // passes the input and output paths explicitly.
  let config = format!(
    r#"# Project metadata and suggested compile settings.
# The VASS 1.0 CLI does not automatically load this file.
[project]
name = "{}"
version = "0.1.0"

[compile]
input = "src/main.{}"
output = "dist/main.css"
style = "expanded"
"#,
    args.name, extension
  );

  if let Err(error) = write_new_file(&config_file, &config) {
    let _ = fs::remove_file(&main_file);
    return Err(error);
  }

  println!(
    "Created project '{}' at {}",
    args.name,
    project_path.display()
  );
  println!();
  println!("Next steps:");
  println!("  cd \"{}\"", args.name);
  println!("  {}", compile_command(extension));

  Ok(())
}

fn write_new_file(path: &Path, content: &str) -> anyhow::Result<()> {
  let mut file = OpenOptions::new()
    .write(true)
    .create_new(true)
    .open(path)
    .map_err(|error| {
      if error.kind() == std::io::ErrorKind::AlreadyExists {
        anyhow::anyhow!(
          "refusing to overwrite existing project file '{}'",
          path.display()
        )
      } else {
        anyhow::anyhow!(error)
      }
    })?;

  if let Err(error) = file.write_all(content.as_bytes()) {
    drop(file);
    let _ = fs::remove_file(path);
    return Err(error.into());
  }
  Ok(())
}

fn compile_command(extension: &str) -> String {
  format!("vass compile src/main.{extension} --output dist/main.css")
}

#[cfg(test)]
mod tests {
  use super::*;
  use tempfile::tempdir;
  use vass_transpiler::OutputStyle;

  fn compile_generated_project(project_path: &Path, extension: &str) {
    let input = project_path.join("src").join(format!("main.{extension}"));
    let output = project_path.join("dist").join("main.css");

    let bytes = super::super::compile::compile_file(&input, Some(&output), OutputStyle::Expanded)
      .expect("generated project stylesheet should compile");
    assert!(bytes > 0);

    let css = fs::read_to_string(output).expect("generated CSS should exist");
    assert!(css.contains("body {"), "{css}");
    assert!(css.contains("padding: 1rem;"), "{css}");
  }

  #[tokio::test]
  async fn init_creates_a_vass_project_that_compiles() {
    let temp = tempdir().expect("temporary directory");
    let project_path = temp.path().join("vass-project");

    run(Args {
      name: project_path.display().to_string(),
      vcss: false,
    })
    .await
    .expect("init should create a VASS project");

    assert!(project_path.join("src/main.vass").is_file());
    assert!(project_path.join("dist").is_dir());
    let config =
      fs::read_to_string(project_path.join("vass.toml")).expect("project config template exists");
    assert!(config.contains("input = \"src/main.vass\""));
    assert!(config.contains("output = \"dist/main.css\""));
    assert!(!config.contains("source-map"));

    compile_generated_project(&project_path, "vass");
    assert_eq!(
      compile_command("vass"),
      "vass compile src/main.vass --output dist/main.css"
    );
  }

  #[tokio::test]
  async fn init_creates_a_vcss_project_that_compiles() {
    let temp = tempdir().expect("temporary directory");
    let project_path = temp.path().join("vcss-project");

    run(Args {
      name: project_path.display().to_string(),
      vcss: true,
    })
    .await
    .expect("init should create a VCSS project");

    assert!(project_path.join("src/main.vcss").is_file());
    assert!(project_path.join("dist").is_dir());
    let config =
      fs::read_to_string(project_path.join("vass.toml")).expect("project config template exists");
    assert!(config.contains("input = \"src/main.vcss\""));
    assert!(config.contains("output = \"dist/main.css\""));
    assert!(!config.contains("source-map"));

    compile_generated_project(&project_path, "vcss");
    assert_eq!(
      compile_command("vcss"),
      "vass compile src/main.vcss --output dist/main.css"
    );
  }

  #[tokio::test]
  async fn init_refuses_to_overwrite_an_existing_config_file() {
    let temp = tempdir().expect("temporary directory");
    let project_path = temp.path().join("existing-config");
    fs::create_dir_all(&project_path).expect("project directory");
    let config_path = project_path.join("vass.toml");
    fs::write(&config_path, "user-owned config").expect("existing config");

    let result = run(Args {
      name: project_path.display().to_string(),
      vcss: false,
    })
    .await;

    assert!(result.is_err());
    assert_eq!(
      fs::read_to_string(config_path).expect("existing config should remain"),
      "user-owned config"
    );
    assert!(
      !project_path.join("src/main.vass").exists(),
      "init must not leave a partially generated entry file"
    );
  }

  #[tokio::test]
  async fn init_refuses_to_overwrite_an_existing_entry_file() {
    let temp = tempdir().expect("temporary directory");
    let project_path = temp.path().join("existing-project");
    let source_dir = project_path.join("src");
    let main_file = source_dir.join("main.vass");
    fs::create_dir_all(&source_dir).expect("source directory");
    fs::write(&main_file, "user-owned content").expect("existing source file");

    let result = run(Args {
      name: project_path.display().to_string(),
      vcss: false,
    })
    .await;

    assert!(result.is_err());
    assert_eq!(
      fs::read_to_string(main_file).expect("existing file should remain"),
      "user-owned content"
    );
  }

  #[tokio::test]
  async fn init_rejects_an_empty_project_directory_argument() {
    let result = run(Args {
      name: "   ".to_string(),
      vcss: false,
    })
    .await;

    assert!(result.is_err());
  }
}
