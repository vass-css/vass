//! Lightweight, reproducible parser and compile-pipeline benchmarks.
//!
//! Run with: cargo bench --package vass-bench

use std::hint::black_box;
use std::time::Instant;

use vass_bench::SMALL_STYLESHEET;
use vass_evaluator::evaluate;
use vass_parser::{Syntax, parse};
use vass_transpiler::{OutputStyle, render};

const ITERATIONS: usize = 1_000;

fn report(label: &str, iterations: usize, started: Instant) {
  let elapsed = started.elapsed();
  let seconds = elapsed.as_secs_f64().max(f64::MIN_POSITIVE);
  println!(
    "{label}: {iterations} iterations in {:.3}s ({:.1} ops/s)",
    seconds,
    iterations as f64 / seconds
  );
}

fn main() {
  let started = Instant::now();
  for _ in 0..ITERATIONS {
    let sheet = parse(black_box(SMALL_STYLESHEET), Syntax::Braces)
      .expect("benchmark stylesheet must parse");
    black_box(sheet);
  }
  report("parse/braced/small", ITERATIONS, started);

  let parsed = parse(SMALL_STYLESHEET, Syntax::Braces)
    .expect("benchmark stylesheet must parse");
  let started = Instant::now();
  for _ in 0..ITERATIONS {
    let css = evaluate(black_box(&parsed)).expect("benchmark stylesheet must evaluate");
    black_box(render(&css, OutputStyle::Expanded));
  }
  report("evaluate-render/braced/small", ITERATIONS, started);

  let started = Instant::now();
  for _ in 0..ITERATIONS {
    let sheet = parse(black_box(SMALL_STYLESHEET), Syntax::Braces)
      .expect("benchmark stylesheet must parse");
    let css = evaluate(&sheet).expect("benchmark stylesheet must evaluate");
    black_box(render(&css, OutputStyle::Compressed));
  }
  report("full-pipeline/compressed/small", ITERATIONS, started);
}
