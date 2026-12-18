# Production Readiness Evidence

Assessment date: 2026-12-18  
Verified PR head: `d9f53318b5fb1ccfc7b3610eaa1b8da261de944b`  
Pull request: [#7 — production-readiness remediation](https://github.com/vass-css/vass/pull/7)  
CI run: [50400319346](https://github.com/vass-css/vass/actions/runs/50400319346)

## Decision

**NOT PRODUCTION READY — CI remediation gates pass, but release and feature-scope blockers remain.**

The CI run below is fully successful for the PR head. That establishes a substantial verification baseline, not publication, full Sass compatibility, or complete Source Map parity. PR #7 is still unmerged; this evidence must not be represented as proof for `main` until the PR is merged and main-branch CI passes.

## Exact-head CI evidence

| Gate | Result | Evidence |
| --- | --- | --- |
| `cargo fmt --all -- --check` | PASS | CI Check job |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | PASS | CI Check job |
| `cargo check --workspace --all-targets --locked` | PASS | CI Check job |
| `cargo test --workspace --locked` | PASS | Test job |
| `cargo doc --workspace --no-deps --locked` | PASS | Documentation job |
| `cargo audit` | PASS | Security Audit run [50400319425](https://github.com/vass-css/vass/actions/runs/50400319425) |
| Stable line coverage | PASS — **78.21% (9,759/12,478)**; required 78% | Stable Line Coverage job |
| Nightly branch coverage | PASS — **65.66% (2,633/4,010)**; required 59% | Nightly Branch Coverage job |
| WASM browser runtime | PASS | Headless Chrome / wasm-pack runtime job |
| VS Code Extension Host E2E | PASS | Real VS Code extension host, real VASS server, diagnostics and formatting |
| Independent Source Map consumer | PASS | `source-map-js` decodes the nested Unicode fixture and verifies original source content |
| Linux x64 build | PASS | `x86_64-unknown-linux-gnu` |
| Windows x64 build | PASS | `x86_64-pc-windows-msvc` |
| macOS x64 build | PASS | `x86_64-apple-darwin` |
| macOS ARM64 build | PASS | `aarch64-apple-darwin` |
| npm metadata and package validation | PASS | CI Check validates metadata/scripts and creates an npm package archive |
| Timed benchmark execution | PASS | Benchmark run [50400319309](https://github.com/vass-css/vass/actions/runs/50400319309) |

**Overall CI:** 13/13 jobs PASS; workflow conclusion `success`.

## Feature implementation and limitations

### Source Maps

The compiler can emit a Source Map v3 sidecar using `vass compile --source-map --output <file>`. The generated map uses line-level Base64 VLQ mappings and embedded source content. An independent `source-map-js` consumer successfully decoded the nested Unicode fixture.

This is deliberately a **single-source, line-level implementation**. The current CSS AST does not retain source columns or source-file identity for emitted nodes. File-backed `@use`/`@forward` and `@import` are rejected for Source Map builds instead of producing misleading mappings. UTF-16 column precision and multi-source maps are not implemented. Therefore the full 22-item Source Map acceptance target is not complete.

### REPL and plugins

The interactive REPL supports braced input, indented input submitted by a blank line, persistent session definitions, prelude files, help/reset/quit commands, and recovery after a parse error. The tests exercise these paths through the CLI.

Plugin management and execution are intentionally excluded from the supported VASS 1.x CLI. The reserved prototype crate is not exposed as a working plugin runtime.

### WASM and VS Code

Headless Chrome tests pass for braced and indented compilation, compressed output, invalid-style errors, and invalid stylesheet propagation. The VS Code extension-host test launches the real VASS server and verifies extension activation, language registration, diagnostics, and formatting.

This does not yet verify every editor capability in every editor/OS. The embedded Rust crate has not had a separate end-to-end consumer application test.

### Project scaffolding

The init command now prints an executable compile command including the generated input and output paths. Generated `vass.toml` templates do not enable unsupported Source Maps by default. Tests verify both syntax templates and ensure existing user-owned config/entry files are not overwritten. CLI config-file loading is not claimed.

### Performance

The custom benchmark harness performs 1,000 iterations per case. Run 50400319309 recorded:

| Case | Iterations | Elapsed | Throughput |
| --- | ---: | ---: | ---: |
| Parse / braced / small | 1,000 | 0.007 s | 151,993.6 ops/s |
| Evaluate-render / braced / small | 1,000 | 0.003 s | 360,726.9 ops/s |
| Full pipeline / compressed / small | 1,000 | 0.011 s | 90,008.7 ops/s |

These are single-run hosted CI measurements, not a stable performance baseline, benchmark confidence interval, or regression budget. Criterion is not used.

## Remaining production blockers

1. **No published distribution:** no verified GitHub Release or public npm release is associated with this PR head. The tag-triggered npm publisher requires the repository secret `NPM_TOKEN` and package publishing rights. CI package validation is not proof that `npm install vass-css` works from the public registry.
2. **Source Map parity is partial:** no source-column/UTF-16 mappings and no multi-source mappings. The current behavior is explicitly limited to one source file.
3. **Linux portability scope is incomplete:** Linux GNU x64 builds, but Linux musl and minimum-glibc compatibility are unverified.
4. **Editor feature coverage is focused:** the extension-host E2E verifies activation, diagnostics, and formatting. Definition, document symbols, completion/hover end-to-end flows and cross-editor behavior need additional runtime cases.
5. **Embedded integration is not end-to-end verified:** the crate builds as part of the workspace, but no consumer application has been tested.
6. **Coverage remains a floor, not completeness:** 78.21% line and 65.66% branch coverage mean substantial code paths remain uncovered. The thresholds are enforced, but they do not demonstrate feature completeness.
7. **Sass compatibility is not full parity:** VASS remains a Sass-inspired language and must not be marketed as a drop-in Sass replacement.
8. **Benchmark baselines are preliminary:** current CI executes timed cases but does not yet compare repeated samples against a versioned baseline or regression threshold.

## Release gates still required

- Merge PR #7 only after all required checks remain successful and repository review requirements are satisfied.
- Verify main-branch CI on the resulting merge commit.
- Configure `NPM_TOKEN` with the required npm package permissions.
- Create the matching release tag only after the release candidate has been reviewed.
- Verify the published GitHub Release archives, SHA-256 checksums, provenance attestations, npm package installation and execution on every declared target.
- Keep unsupported Source Map precision/platform cases clearly documented or implement and test them before claiming full compatibility.

**Conclusion:** the remediation branch's CI is green, but VASS is still **NOT PRODUCTION READY** until release distribution is published and verified and the remaining scope limitations are resolved or formally accepted.
