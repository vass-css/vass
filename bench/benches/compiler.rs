//! Repeated, machine-readable parser and compiler-pipeline benchmarks.
//!
//! Each result is the median per-operation time over independent samples.
//! The benchmark workflow runs this exact harness against both the PR base
//! revision and the candidate revision on the same hosted runner.

use std::hint::black_box;
use std::time::{Duration, Instant};

use vass_bench::SMALL_STYLESHEET;
use vass_evaluator::evaluate;
use vass_parser::{Syntax, parse};
use vass_transpiler::{OutputStyle, render};

const WARMUP_ITERATIONS: usize = 2_000;
const SAMPLE_ITERATIONS: usize = 20_000;
const SAMPLES: usize = 9;

fn median(values: &mut [u128]) -> u128 {
  values.sort_unstable();
  values[values.len() / 2]
}

fn measure(label: &str, mut operation: impl FnMut()) {
  for _ in 0..WARMUP_ITERATIONS {
    operation();
  }

  let mut samples = Vec::with_capacity(SAMPLES);
  for _ in 0..SAMPLES {
    let started = Instant::now();
    for _ in 0..SAMPLE_ITERATIONS {
      operation();
    }
    let elapsed: Duration = started.elapsed();
    samples.push((elapsed.as_nanos() / SAMPLE_ITERATIONS as u128).max(1));
  }

  let median_ns = median(&mut samples);
  println!(
    "VASS_BENCH_RESULT name={label} median_ns={median_ns} samples={SAMPLES} iterations={SAMPLE_ITERATIONS}"
  );
}

fn main() {
  measure("parse_braced_small", || {
    let sheet =
      parse(black_box(SMALL_STYLESHEET), Syntax::Braces).expect("benchmark stylesheet must parse");
    black_box(sheet);
  });

  let parsed = parse(SMALL_STYLESHEET, Syntax::Braces).expect("benchmark stylesheet must parse");
  measure("evaluate_render_expanded_small", || {
    let css = evaluate(black_box(&parsed)).expect("benchmark stylesheet must evaluate");
    black_box(render(&css, OutputStyle::Expanded));
  });

  measure("full_pipeline_compressed_small", || {
    let sheet =
      parse(black_box(SMALL_STYLESHEET), Syntax::Braces).expect("benchmark stylesheet must parse");
    let css = evaluate(&sheet).expect("benchmark stylesheet must evaluate");
    black_box(render(&css, OutputStyle::Compressed));
  });
}
