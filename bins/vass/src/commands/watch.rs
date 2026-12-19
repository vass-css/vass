//! Watch command
//!
//! Recompiles the input file whenever it changes. Uses a dependency-free
//! polling watcher (mtime + size) so it works identically on every platform
//! and keeps cross-compilation trivial.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use clap::Args as ClapArgs;
use vass_transpiler::OutputStyle;

/// Debounce window: file must be stable for this long before recompiling.
const DEBOUNCE: Duration = Duration::from_millis(60);

/// Watch files for changes and recompile
#[derive(ClapArgs, Debug)]
pub struct Args {
  /// Input VASS file to watch
  #[arg(value_name = "INPUT")]
  pub input: String,

  /// Output CSS file (default: input path with a .css extension)
  #[arg(short, long, value_name = "OUTPUT")]
  pub output: Option<String>,

  /// Polling interval in milliseconds
  #[arg(long, default_value = "150")]
  pub poll_interval: u64,

  /// Generate a Source Map v3 sidecar on initial compile and every recompile
  #[arg(long)]
  pub source_map: bool,
}

/// State of the watched file between polls.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct FileStamp {
  mtime: SystemTime,
  len: u64,
}

impl FileStamp {
  fn of(path: &Path) -> Option<FileStamp> {
    let meta = std::fs::metadata(path).ok()?;
    Some(FileStamp {
      mtime: meta.modified().ok()?,
      len: meta.len(),
    })
  }
}

/// Derive the default output path: `style.vass` -> `style.css`,
/// preserving parent directories and case-insensitive extension handling.
fn derive_css_path(input: &Path) -> PathBuf {
  let mut out = input.to_path_buf();
  out.set_extension("css");
  out
}

/// Run the watch command
pub async fn run(args: Args) -> anyhow::Result<()> {
  let input = PathBuf::from(&args.input);
  let output: PathBuf = match &args.output {
    Some(p) => PathBuf::from(p),
    None => derive_css_path(&input),
  };
  let tick = Duration::from_millis(args.poll_interval.max(50));

  if !input.exists() {
    anyhow::bail!("File not found: {}", input.display());
  }

  // Register process-shutdown handlers before emitting output or compiling.
  // The CLI's watch test sends SIGINT as soon as it observes the initial
  // compile message, so lazy registration inside the loop can miss that signal.
  // Keeping these streams alive also ensures repeated polling never drops them.
  #[cfg(unix)]
  let mut interrupt = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::interrupt())?;
  #[cfg(windows)]
  let mut ctrl_c = tokio::signal::windows::ctrl_c()?;
  #[cfg(windows)]
  let mut ctrl_break = tokio::signal::windows::ctrl_break()?;

  println!(
    "Watching {} -> {}  (Ctrl+C to stop)",
    input.display(),
    output.display()
  );

  // Initial compile. A broken input must NOT kill the watcher: the user
  // may have invoked `watch` while the file is mid-edit, and the whole
  // point of watch mode is to recover on the next save (same semantics as
  // the mid-watch error path below and as dart-sass `--watch`). Only a
  // MISSING input is fatal (checked above).
  let style = OutputStyle::Expanded;
  let started = std::time::Instant::now();
  match compile_watch_file(&input, &output, style, args.source_map) {
    Ok(bytes) => println!(
      "[{}] initial compile OK: {} ({} bytes, {} ms)",
      timestamp(),
      output.display(),
      bytes,
      started.elapsed().as_millis()
    ),
    Err(e) => {
      // Keep watching; `e` already carries the rustc-style diagnostic.
      eprintln!("[{}]", timestamp());
      eprintln!("{e}");
      eprintln!();
      eprintln!("Build failed - vass keeps watching. Fix the error and save to retry.");
    }
  }

  let mut last = FileStamp::of(&input).expect("input exists, checked above");

  // CTRL+C is registered above on every supported platform. Windows also
  // listens for CTRL+BREAK so callers using a dedicated process group can
  // stop this watcher without sending a console-wide CTRL+C event.
  loop {
    #[cfg(windows)]
    let shutdown_signal = async {
      tokio::select! {
        _ = ctrl_c.recv() => {},
        _ = ctrl_break.recv() => {},
      }
    };
    #[cfg(unix)]
    let shutdown_signal = interrupt.recv();

    tokio::select! {
      _ = tokio::time::sleep(tick) => {}
      _ = shutdown_signal => {
        println!("\nStopping watch mode...");
        return Ok(());
      }
    }

    let Some(now) = FileStamp::of(&input) else {
      // File temporarily missing (editor save-in-place): keep waiting.
      continue;
    };

    if now == last {
      continue;
    }

    // A zero-length file is almost always the transient window of an
    // editor save-in-place (truncate, then write). Compiling it would
    // clobber the last good CSS with an empty file — skip and wait.
    if now.len == 0 {
      last = now;
      eprintln!(
        "[{}] input is empty (mid-save?) — keeping last output",
        timestamp()
      );
      continue;
    }

    // Debounce: wait for the file to settle before compiling.
    tokio::time::sleep(DEBOUNCE).await;
    let settled = FileStamp::of(&input).unwrap_or(now);
    if settled != now {
      // Still changing; the next tick will pick it up again.
      continue;
    }

    last = settled;
    let started = std::time::Instant::now();
    match compile_watch_file(&input, &output, style, args.source_map) {
      Ok(bytes) => println!(
        "[{}] recompiled OK: {} ({} bytes, {} ms)",
        timestamp(),
        output.display(),
        bytes,
        started.elapsed().as_millis()
      ),
      Err(e) => {
        // Keep watching even when the user is mid-edit. The output
        // file is only written after a successful compile, so the
        // last good CSS always survives a broken intermediate state.
        // `e` already carries the rustc-style diagnostic block.
        eprintln!("[{}]", timestamp());
        eprintln!("{e}");
        eprintln!();
        eprintln!("Build failed - vass keeps watching. Fix the error and save to retry.");
      }
    }
  }
}

/// Compile once using the same optional source-map path for initial and
/// subsequent watch builds.
fn compile_watch_file(
  input: &Path,
  output: &Path,
  style: OutputStyle,
  source_map: bool,
) -> anyhow::Result<usize> {
  if source_map {
    super::compile::compile_file_with_source_map(input, output, style)
  } else {
    super::compile::compile_file(input, Some(output), style)
  }
}

/// Human-readable local timestamp for watch log lines.
fn timestamp() -> String {
  let secs = SystemTime::now()
    .duration_since(SystemTime::UNIX_EPOCH)
    .map(|d| d.as_secs())
    .unwrap_or(0);
  format!(
    "{:02}:{:02}:{:02}",
    (secs / 3600) % 24,
    (secs / 60) % 60,
    secs % 60
  )
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_derive_css_path_basic() {
    assert_eq!(
      derive_css_path(Path::new("style.vass")),
      PathBuf::from("style.css")
    );
  }

  #[test]
  fn test_derive_css_path_dirs_and_vcss() {
    assert_eq!(
      derive_css_path(Path::new("examples/test.vcss")),
      PathBuf::from("examples/test.css")
    );
  }

  #[test]
  fn test_derive_css_path_no_extension() {
    assert_eq!(
      derive_css_path(Path::new("style")),
      PathBuf::from("style.css")
    );
  }

  #[test]
  fn watch_compile_can_generate_a_source_map_sidecar() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("src").join("main.vass");
    let output = dir.path().join("dist").join("main.css");
    std::fs::create_dir_all(input.parent().unwrap()).unwrap();
    std::fs::write(&input, ".card\n  color: red\n").unwrap();

    compile_watch_file(&input, &output, OutputStyle::Expanded, true).unwrap();

    let css = std::fs::read_to_string(&output).unwrap();
    let map: serde_json::Value =
      serde_json::from_str(&std::fs::read_to_string(source_map_path_for_test(&output)).unwrap())
        .unwrap();
    assert!(css.contains("sourceMappingURL=main.css.map"));
    assert_eq!(map["sources"][0], "../src/main.vass");
    assert!(!map["mappings"].as_str().unwrap().is_empty());
  }

  fn source_map_path_for_test(output: &Path) -> PathBuf {
    let mut path = output.as_os_str().to_os_string();
    path.push(".map");
    PathBuf::from(path)
  }

  #[test]
  fn test_file_stamp_detects_change() {
    let dir = tempfile::tempdir().unwrap();
    let f = dir.path().join("w.vass");
    std::fs::write(&f, "a\n  color: red\n").unwrap();
    let s1 = FileStamp::of(&f).unwrap();
    // Different content -> different length -> stamp changes even with
    // coarse mtime granularity on some filesystems.
    std::thread::sleep(std::time::Duration::from_millis(10));
    std::fs::write(&f, "a\n  color: blue;\n\n\n").unwrap();
    let s2 = FileStamp::of(&f).unwrap();
    assert_ne!(s1, s2);
  }
}
