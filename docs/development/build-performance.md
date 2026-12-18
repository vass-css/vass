# Rust Build Performance

Status: PASS — build-performance scope only; this is not an overall production-readiness decision.

Measurements use stable Rust 1.100.1 and Bash wall time on the Linux Codespace
workspace. Times are representative single-run measurements; cache and
dependency warmness are stated for each case.

## Baseline and cache state

- The repository started with a clean `main` branch and no uncommitted changes.
- The initial `target/` cache was approximately 2.1 GB.
- Incremental compilation is enabled for the default development profile.
- Existing CI workflows cached the Cargo registry, git index, and `target`, but
  target cache keys did not include `rust-toolchain.toml`.
- `Cargo.lock` was updated only to resolve dependency audit findings:
  `serde_json` 1.0.154 to 1.0.157 and yanked compatible releases of
  `serde`/`serde_core`/`serde_derive` (1.0.229 to 1.0.230) and
  `pin-project-lite` (0.2.17 to 0.2.19).
- The workspace has 15 Cargo members.
- The full verification command remains formatting, clippy, workspace check,
  and `cargo test --workspace --locked`.

## Development build measurements

| Scenario | Measured time |
| --- | ---: |
| Cold workspace check (`cargo check --workspace --all-targets --locked`) | 58.76 s |
| Warm unchanged workspace check | 0.21 s |
| Parser source modification (`cargo check -p vass-parser`) | 1.22 s |
| Evaluator source modification (`cargo check -p vass-evaluator`) | 1.30 s |
| CLI source modification (`cargo check -p vass`) | 14.48 s |
| CLI binary rebuild (`cargo build -p vass`) | 37.59 s |
| Full evaluator test at baseline `opt-level = 2` | 42.60 s |
| Full evaluator test at final `opt-level = 0` | 16.03 s |
| Release build, fat LTO and 1 codegen unit | 215 s |

The cold and warm workspace measurements share the same persistent target
directory and Rust toolchain. The prior target directory was preserved outside
the repository during the cold-cache measurement.

## Final verification timings

| Command | Elapsed time | Compilation summary |
| --- | ---: | --- |
| `./scripts/verify.sh` | 201.16 s | Clippy 62 s; workspace check 7.92 s; test profile 112 s; all gates passed |
| `cargo test --workspace --locked` | 13.42 s | Warm run; all test binaries and doc tests passed |
| `cargo build --workspace --release --locked` | 23.38 s | Incremental Linux release rebuild; release profile unchanged |

## Targeted development workflow

Use `scripts/dev-check.sh` for package-local iterations:

```sh
./scripts/dev-check.sh parser
./scripts/dev-check.sh evaluator
./scripts/dev-check.sh cli
./scripts/dev-check.sh vass-lsp
```

Aliases `parser`, `evaluator`, and `cli` select the package names that match
the dependency graph:

- `vass-parser` depends on `vass-core`.
- `vass-evaluator` depends on `vass-core` and `vass-parser`.
- `vass` depends on the parser, evaluator, transpiler, IO, plugins, LSP, and
  core crates.

Use `cargo test -p vass-parser`, `cargo test -p vass-evaluator`, or
`cargo test -p vass` while developing a package. Reserve
`cargo test --workspace --locked` for final validation.

## Test profile

The evaluator package was benchmarked with three test profile optimization levels:

| Test profile | Compilation and test wall time | Test runtime | Result |
| --- | ---: | ---: | --- |
| `opt-level = 2` | 42.60 s | approximately 0.07 s | 260 tests passed |
| `opt-level = 1` | 38.32 s | approximately 0.08 s | 260 tests passed |
| `opt-level = 0` | 16.03 s | approximately 0.18 s | 260 tests passed |

`opt-level = 0` was selected because it reduced evaluator compilation time by
62.4% from the baseline while retaining complete test coverage. The extra
runtime, approximately 0.11 s for this suite, is not disproportionate.

## Release benchmark

The existing release profile was retained:

```toml
lto = true
codegen-units = 1
opt-level = "s"
```

An alternative with `lto = "thin"` and `codegen-units = 16` was measured:

| Profile | Release build | Binary size | Representative compile-style runtime |
| --- | ---: | ---: | ---: |
| Fat LTO, 1 codegen unit | 215 s | 2,184,328 bytes | 0.005 s |
| Thin LTO, 16 codegen units | 125 s | 2,701,664 bytes | 0.004 s |

Thin LTO and 16 codegen units reduced cold release build time by approximately
41.9%, but increased binary size by 517,336 bytes (23.7%). The runtime sample
was effectively identical. The existing fat-LTO configuration is retained
because the measured size and representative runtime differences do not justify
changing production output optimization.

## Persistent cache and CI

- Keep `target/` in the workspace for persistent Codespaces reuse.
- Do not use `cargo clean` as a development optimization.
- CI target caches are scoped by runner OS and job, keyed by toolchain,
  `Cargo.lock`, and commit SHA so each run can save updated artifacts.
- Restore prefixes reuse a compatible cache for the same job and dependency
  graph before falling back to an OS/job cache.
- Cargo registry and git caches remain separate and pinned by `Cargo.lock`.
- Local development and test profiles keep Cargo incremental compilation
  enabled. The hosted CI toolchain action sets `CARGO_INCREMENTAL=0`, so CI
  relies on restored Cargo artifacts rather than incremental state.
- Coverage instrumentation uses dedicated target directories so it does not
  invalidate the regular development artifacts.
- sccache is not enabled because it does not cache Rust incremental
  compilations. Disabling incremental compilation to use sccache would change
  the development cache strategy and was not justified by a benchmark. Cache
  misses do not affect correctness because Cargo validates each fingerprint
  locally.

The GitHub Actions run for commit `9d644d3` verified the remote cache behavior:

- The Cargo registry cache was an exact-key hit (about 22 MB).
- The Cargo git cache missed because `~/.cargo/git` did not exist, so the
  cache action correctly skipped saving that path.
- The `Check` and `Test` jobs restored `target/` using the previous commit's
  compatible restore key, then saved the updated target cache under the new
  commit-specific key.
- Cache misses did not affect correctness; formatting, Clippy, workspace
  checks, tests, and both coverage jobs passed.

## Remaining bottlenecks

- A CLI source modification can rebuild many direct dependencies. It remains
  substantially faster than a cold workspace build.
- The CLI binary rebuild benchmark is 37.59 s because the initial build links
  a large dependency set.
- Full workspace verification is intentionally conservative and should remain
  a final validation step rather than a default edit-loop command.
- Release builds remain long by design because fat LTO is retained.

## Final status

PASS for the measured build-performance changes only. This report does not
certify full production readiness. The observed CI cache results are from one
run, not a long-term hit-rate measurement. All four Linux, Windows, and macOS
target builds passed in the final attempt of
[GitHub Actions run 50339059060](https://github.com/vass-css/vass/actions/runs/50339059060).
The initial macOS queue timed out, but rerunning the macOS jobs individually
completed both builds and uploaded their artifacts. Release-profile runtime is
a single small sample, not a statistically rigorous benchmark.
