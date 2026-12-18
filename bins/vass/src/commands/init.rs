//! Init command

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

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
  let main_file = project_path
    .join("src")
    .join(format!("main.{extension}"));

  // Refuse to overwrite a user's existing entry stylesheet.
  if main_file.exists() {
    anyhow::bail!(
      "refusing to overwrite existing project file '{}'",
      main_file.display()
    );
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

  // create_new protects existing files even if another process creates the
  // destination after the initial existence check.
  let mut file = OpenOptions::new()
    .write(true)
    .create_new(true)
    .open(&main_file)
    .map_err(|error| {
      if error.kind() == std::io::ErrorKind::AlreadyExists {
        anyhow::anyhow!(
          "refusing to overwrite existing project file '{}'",
          main_file.display()
        )
      } else {
        anyhow::anyhow!(error)
      }
    })?;

  if let Err(error) = file.write_all(content.as_bytes()) {
    drop(file);
    let _ = fs::remove_file(&main_file);
    return Err(error.into());
  }

  println!("Created project '{}' at {}", args.name, project_path.display());
  println!();
  println!("Next steps:");
  println!("  cd \"{}\"", args.name);
  println!("  {}", compile_command(extension));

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

    let bytes =
      super::super::compile::compile_file(&input, Some(&output), OutputStyle::Expanded)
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
    assert!(
      !project_path.join("vass.toml").exists(),
      "init must not generate an unsupported configuration file"
    );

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
    assert!(
      !project_path.join("vass.toml").exists(),
      "init must not generate an unsupported configuration file"
    );

    compile_generated_project(&project_path, "vcss");
    assert_eq!(
      compile_command("vcss"),
      "vass compile src/main.vcss --output dist/main.css"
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
