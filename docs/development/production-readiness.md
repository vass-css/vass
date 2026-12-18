# Production Readiness Evidence

Assessment date: 2026-12-18

## Status

**FAIL — NOT PRODUCTION READY**

This decision is based on the verified evidence below and known unsupported
features and unverified distribution/platform paths. Passing local Rust gates
does not establish end-to-end readiness for every advertised interface.

## Verified locally

| Check | Result |
| --- | --- |
| `./scripts/verify.sh` | PASS in 201.16 s: formatting, strict Clippy, workspace all-target check, and default workspace tests |
| `cargo test --workspace --locked` | PASS in 13.42 s with warm artifacts |
| `cargo test --workspace --all-features --locked` | PASS |
| `cargo +1.99.0 check --workspace --all-targets --locked` | PASS on the declared MSRV |
| `cargo +1.99.0 test --workspace --locked` | PASS on the declared MSRV |
| `cargo +1.99.0 test -p vass --locked` | PASS after the plugin/REPL error behavior changes |
| `cargo check -p vass-wasm --target wasm32-unknown-unknown --locked` | PASS: WebAssembly target compiles |
| Node.js WebAssembly runtime smoke test | PASS: generated bindings compiled valid Sass-like input, compressed output, and invalid-style error |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked` | PASS |
| `cargo build --workspace --release --locked` | PASS on Linux x86_64; final incremental rebuild 23.38 s |
| `cargo audit` | PASS: no current advisories or yanked-package warnings |
| `./scripts/coverage-line.sh` | PASS: 78.11% line coverage (9,344 / 11,963 lines); no project threshold is declared |
| `./scripts/coverage-branch.sh` | PASS: 59.19% branch coverage (2,261 / 3,820 branches); no project threshold is declared |
| GitHub Actions run [50339059060](https://github.com/vass-css/vass/actions/runs/50339059060), final attempt | PASS: Check, docs, tests, both coverage jobs, and Linux x64, Windows x64, macOS x64, and macOS ARM64 builds; all four artifacts uploaded |
| GitHub Actions security audit [50339058719](https://github.com/vass-css/vass/actions/runs/50339058719) | PASS |
| npm version validation, JavaScript syntax checks, `npm pack --dry-run` | PASS; pack output identifies `vass-css@1.0.0` |
| GitHub Actions workflow YAML parsing | PASS for CI, release, security, docs, and benchmark workflows |

The local dependency audit was clean after updating the lockfile to patched
`serde_json` 1.0.157 and non-yanked compatible `serde` 1.0.230 and
`pin-project-lite` 0.2.19 releases. The successful hosted security audit and
CI run above exercised that lockfile. The first CI attempt exposed a fixture
runner assumption that the CLI always lives under `target/debug`; the runner
now uses Cargo's `CARGO_BIN_EXE_vass` path, and both coverage jobs pass with
their isolated target directories.

## Changes made during verification

- Restored the configured Clippy module-item ordering groups and added the new
  Rust item category required by the installed Clippy version. The lint policy
  is retained rather than removed to get Clippy to pass.
- Changed the test profile to `opt-level = 0` based on the evaluator test
  compile/runtime measurements in [build-performance.md](./build-performance.md).
- Improved CI target-cache key inputs and added restore keys.
- Pinned GitHub Actions references to full commit SHAs and made Rust
  toolchain/install-action inputs explicit.
- Added `scripts/dev-check.sh` for package-targeted checks.
- Updated release and CI target matrices to include both macOS architectures
  already supported by the npm installer.
- Corrected npm package metadata and documentation to use the intended
  `vass-css` package name, and added a package-name check.
- Removed an invalid TypeScript declaration entry that pointed at the CLI
  JavaScript launcher.
- Made `vass repl` return a failure instead of success-shaped output while the
  feature remains unimplemented.
- Corrected documentation that previously implied source maps and the REPL
  were implemented.
- Fixed Rustdoc link warnings found by the documentation build.

## Remaining blockers and unverified areas

1. **Incomplete advertised functionality:** Source-map generation is not
   implemented. The REPL is not implemented and now exits with a clear error.
   Plugin execution and management are also not implemented; plugin CLI
   commands now return a clear error instead of success-shaped placeholder
   output. The documentation is corrected, but these features are still absent.
2. **npm distribution is not published:** The public npm registry returned 404
   for both `vass-css` and `vass` when checked. Package packing is verified,
   but an actual registry install, release download, and install-time binary
   verification could not be completed.
3. **Published release artifacts are unverified:** Linux x64, Windows x64,
   macOS x64, and macOS ARM64 release-target binaries built and uploaded as CI
   artifacts. The release workflow has not produced published archives,
   checksums, or attestations, and no GitHub release is available to verify.
4. **Browser/editor runtime is unverified:** Node.js WASM binding smoke tests
   passed, but browser runtime behavior was not executed. The VS Code extension
   was syntax/metadata checked but not launched in VS Code against the language
   server; the VS Code executable is unavailable in this environment.
5. **Workflow pin maintenance remains ongoing:** All current workflow action
   references are pinned to full commit SHAs, with release-version comments.
   Periodic review and deliberate updates are still required.
6. **CI cache behavior has limited evidence:** In the hosted run, the registry
   cache hit exactly, the git cache missed because its path was absent, and
   both check/test jobs restored a compatible target cache from the prior
   commit before saving an updated cache. One run does not establish a
   long-term cache hit rate.
7. **Non-fatal manifest warnings remain:** Cargo reports unused workspace
   dependency/package metadata warnings. Strict Clippy and the documented
   verification script pass, but these warnings have not been fully audited
   for safe removal.
8. **Coverage is not exhaustive:** Stable line coverage is 78.11%
   (9,344 / 11,963 lines), and nightly branch coverage is 59.19%
   (2,261 / 3,820 branches). The project declares no coverage threshold, and
   these percentages do not establish feature completeness or production
   correctness. CI now installs `llvm-tools-preview` and `cargo-llvm-cov`;
   the branch-coverage script fails on missing prerequisites or test errors.
9. **No GitHub release artifacts are currently listed:** The release listing
   returned no published releases, so no download, checksum, or provenance
   artifact could be verified.

## Scope boundary

All reported PASS results are for the exact local commands and target
environment above. They do not prove compatibility with every supported
platform, successful npm publication, production release provenance, or
complete feature parity. Reassess after the external CI/release paths run and
the unsupported features are either implemented or formally removed from the
product scope.
