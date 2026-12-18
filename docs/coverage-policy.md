# VASS Coverage Policy

VASS measures coverage in two independent modes. Line and branch coverage are never combined into one score.

## Enforced thresholds

| Metric | Minimum | Measurement |
| --- | ---: | --- |
| Stable line coverage | **78%** | Executed source lines / executable source lines |
| Nightly branch coverage | **59%** | Taken branches / instrumented branches |

These are merge gates, not claims of complete correctness. Both thresholds are applied to the LCOV files produced by the repository scripts. The minimums preserve the verified baseline while preventing regressions.

Override a threshold only for a deliberate, reviewed baseline change:

- `VASS_MIN_LINE_COVERAGE`
- `VASS_MIN_BRANCH_COVERAGE`

Both variables accept integer percentages from 0 through 100.

## Stable line coverage

Measured on the stable toolchain with cargo-tarpaulin:

```bash
./scripts/coverage-line.sh
```

The script writes `target/coverage/lcov.info` and enforces the 78% line threshold.

## Nightly branch coverage

Measured with nightly Rust source-based instrumentation and cargo-llvm-cov:

```bash
./scripts/coverage-branch.sh
```

The script writes `target/coverage/branch.lcov` and enforces the 59% branch threshold.

## Separation and interpretation

- Line coverage answers: which executable source lines ran?
- Branch coverage answers: which conditional branches were taken?
- The percentages have different denominators and must be reported independently.
- A threshold pass does not establish feature completeness, correctness, security, or production readiness.

## Adding tests

Every behavior change and public API should include focused tests. Add regression tests for bugs, boundary conditions, malformed input, failure behavior, and platform-specific paths.

Coverage reports are written under `target/coverage/`. Generated coverage artifacts are not committed.
