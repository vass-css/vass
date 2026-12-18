//! Interactive VASS stylesheet REPL.
//!
//! Braced input is evaluated whenever its delimiters are balanced. With
//! --indented, submit a block by entering a blank line. Each successful
//! submission becomes part of the current session, so variables and mixins
//! remain available to later submissions.

use std::io::{self, BufRead, IsTerminal, Write};
use std::path::PathBuf;

use clap::Args as ClapArgs;
use vass_parser::Syntax;
use vass_transpiler::OutputStyle;

/// Start the interactive REPL.
#[derive(ClapArgs, Debug)]
pub struct Args {
  /// Initial stylesheet to load into the session.
  #[arg(short, long)]
  pub file: Option<String>,

  /// Use indentation-based input instead of braced input.
  #[arg(long)]
  pub indented: bool,

  /// CSS output style (expanded or compressed).
  #[arg(long, default_value = "expanded")]
  pub style: String,
}

/// Run the REPL.
pub async fn run(args: Args) -> anyhow::Result<()> {
  let style = super::parse_style(&args.style)?;
  let (base_source, entry, syntax) = match args.file {
    Some(path) => {
      let file = PathBuf::from(path);
      let source = std::fs::read_to_string(&file)
        .map_err(|error| anyhow::anyhow!("cannot read REPL prelude {}: {error}", file.display()))?;
      let syntax = if args.indented {
        Syntax::Indented
      } else {
        vass_parser::detect_syntax(&file)
      };
      (source, Some(file), syntax)
    }
    None => (
      String::new(),
      None,
      if args.indented {
        Syntax::Indented
      } else {
        Syntax::Braces
      },
    ),
  };

  let mut session_source = base_source.clone();
  if !base_source.trim().is_empty() {
    let css = evaluate(&session_source, syntax, style, entry.as_deref())?;
    if !css.is_empty() {
      print!("{css}");
      io::stdout().flush()?;
    }
  }

  let stdin = io::stdin();
  let interactive = stdin.is_terminal();
  let mut reader = stdin.lock();
  let mut pending = String::new();
  let mut line = String::new();

  loop {
    if interactive {
      print!(
        "{}",
        if pending.is_empty() {
          "vass> "
        } else {
          " ...> "
        }
      );
      io::stdout().flush()?;
    }

    line.clear();
    if reader.read_line(&mut line)? == 0 {
      break;
    }

    if pending.is_empty() {
      match line.trim() {
        ":help" | ":h" => {
          print_help();
          continue;
        }
        ":quit" | ":q" | ".exit" => break,
        ":reset" => {
          session_source = base_source.clone();
          println!("VASS session reset.");
          continue;
        }
        _ => {}
      }
    }

    if syntax == Syntax::Indented {
      if line.trim().is_empty() {
        if !pending.trim().is_empty() {
          submit(
            &mut session_source,
            &mut pending,
            syntax,
            style,
            entry.as_deref(),
          );
        }
      } else {
        pending.push_str(&line);
      }
    } else {
      pending.push_str(&line);
      if delimiters_complete(&pending) {
        submit(
          &mut session_source,
          &mut pending,
          syntax,
          style,
          entry.as_deref(),
        );
      }
    }
  }

  if !pending.trim().is_empty() {
    submit(
      &mut session_source,
      &mut pending,
      syntax,
      style,
      entry.as_deref(),
    );
  }

  Ok(())
}

fn submit(
  session_source: &mut String,
  pending: &mut String,
  syntax: Syntax,
  style: OutputStyle,
  entry: Option<&std::path::Path>,
) {
  let next_source = if session_source.trim().is_empty() {
    pending.clone()
  } else {
    format!("{}\n{}", session_source, pending)
  };

  match evaluate(&next_source, syntax, style, entry) {
    Ok(css) => {
      *session_source = next_source;
      if !css.is_empty() {
        print!("{css}");
        if !css.ends_with('\n') {
          println!();
        }
        let _ = io::stdout().flush();
      }
    }
    Err(error) => eprintln!("{error}"),
  }

  pending.clear();
}

fn evaluate(
  source: &str,
  syntax: Syntax,
  style: OutputStyle,
  entry: Option<&std::path::Path>,
) -> anyhow::Result<String> {
  let sheet = vass_parser::parse(source, syntax).map_err(|error| anyhow::anyhow!("{error}"))?;
  let options = vass_evaluator::EvalOptions {
    entry: entry.map(PathBuf::from),
    load_paths: Vec::new(),
    loader: None,
  };
  let css =
    vass_evaluator::evaluate_with(&sheet, options).map_err(|error| anyhow::anyhow!("{error}"))?;
  Ok(vass_transpiler::render(&css, style))
}

fn print_help() {
  println!("VASS REPL commands:");
  println!("  :help, :h       Show this help");
  println!("  :reset          Reset to the initial file (if any)");
  println!("  :quit, :q       Exit the REPL");
  println!();
  println!("Braced input is submitted when delimiters balance.");
  println!("Use --indented and a blank line to submit an indented block.");
  println!("Successful submissions are retained in the current session.");
}

/// Return true when the current braced input has no open delimiters.
///
/// Quotes and block/line comments are skipped so braces inside strings or
/// comments do not keep the prompt in continuation mode.
fn delimiters_complete(source: &str) -> bool {
  let chars: Vec<char> = source.chars().collect();
  let mut stack = Vec::new();
  let mut quote = None;
  let mut escaped = false;
  let mut block_comment = false;
  let mut line_comment = false;
  let mut index = 0usize;

  while index < chars.len() {
    let current = chars[index];
    let next = chars.get(index + 1).copied();

    if line_comment {
      if current == '\n' {
        line_comment = false;
      }
      index += 1;
      continue;
    }

    if block_comment {
      if current == '*' && next == Some('/') {
        block_comment = false;
        index += 2;
      } else {
        index += 1;
      }
      continue;
    }

    if let Some(active_quote) = quote {
      if escaped {
        escaped = false;
      } else if current == '\\' {
        escaped = true;
      } else if current == active_quote {
        quote = None;
      }
      index += 1;
      continue;
    }

    if current == '/' && next == Some('*') {
      block_comment = true;
      index += 2;
      continue;
    }
    if current == '/' && next == Some('/') {
      line_comment = true;
      index += 2;
      continue;
    }
    if current == '"' || current == '\'' {
      quote = Some(current);
      index += 1;
      continue;
    }

    match current {
      '{' | '(' | '[' => stack.push(current),
      '}' => {
        if stack.last() == Some(&'{') {
          stack.pop();
        } else {
          return true;
        }
      }
      ')' => {
        if stack.last() == Some(&'(') {
          stack.pop();
        } else {
          return true;
        }
      }
      ']' => {
        if stack.last() == Some(&'[') {
          stack.pop();
        } else {
          return true;
        }
      }
      _ => {}
    }
    index += 1;
  }

  stack.is_empty() && quote.is_none() && !block_comment
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn waits_for_multiline_blocks() {
    assert!(!delimiters_complete(".card {"));
    assert!(!delimiters_complete(".card { color: rgb(1, 2, 3);"));
    assert!(delimiters_complete(".card { color: rgb(1, 2, 3); }"));
  }

  #[test]
  fn ignores_delimiters_inside_strings_and_comments() {
    assert!(delimiters_complete(".card { content: \"}\"; }"));
    assert!(delimiters_complete(".card { /* } */ color: red; }"));
    assert!(delimiters_complete(
      ".card { color: url(\"https://example.test/a\"); }"
    ));
  }

  #[test]
  fn unclosed_string_and_comment_require_more_input() {
    assert!(!delimiters_complete(".card { content: \"unfinished; }"));
    assert!(!delimiters_complete(".card { /* unfinished"));
  }

  #[test]
  fn evaluates_braced_and_indented_stylesheets() {
    let braced = evaluate(
      ".card { color: red; }",
      Syntax::Braces,
      OutputStyle::Expanded,
      None,
    )
    .unwrap();
    assert!(braced.contains("color: red"));

    let indented = evaluate(
      ".card\n  color: red\n",
      Syntax::Indented,
      OutputStyle::Expanded,
      None,
    )
    .unwrap();
    assert!(indented.contains("color: red"));
  }

  #[test]
  fn session_source_keeps_previous_variables_available() {
    let source = "$brand: rebeccapurple;\n.card { color: $brand; }\n.button { color: $brand; }";
    let css = evaluate(source, Syntax::Braces, OutputStyle::Compressed, None).unwrap();
    assert!(css.contains(".card{color:rebeccapurple}"));
    assert!(css.contains(".button{color:rebeccapurple}"));
  }
}
