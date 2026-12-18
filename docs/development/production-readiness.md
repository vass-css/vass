# Production Readiness Evidence

Assessment date: 2026-12-19  
Verified PR head: `3799acd0e487b863bc571ed7ce72ee60548e722c`  
Pull request: [#7 — production-readiness remediation](https://github.com/vass-css/vass/pull/7)  
CI run: [50405673891](https://github.com/vass-css/vass/actions/runs/50405673891)  
Security run: [50405673935](https://github.com/vass-css/vass/actions/runs/50405673935)  
Benchmark run: [50405673912](https://github.com/vass-css/vass/actions/runs/50405673912)

## Decision

**NOT PRODUCTION READY.** The current PR head has a substantial green verification baseline, but the CI matrix was not fully complete at the time of this assessment, the PR is unmerged, no GitHub Release is published, and several capabilities remain explicitly partial or unverified.

This report is tied to the exact PR head above. It is not evidence for `main`, and it must not be used as a blanket production-readiness claim. Any later commit requires a fresh exact-head verification.

## Exact-head CI evidence

Observed status for CI run 50405673891:

| Gate | Result | Evidence |
| --- | --- | --- |
| Stable formatting | PASS | CI Check job |
| Clippy with warnings denied | PASS | CI Check job |
| Workspace check | PASS | CI Check job |
| Full Rust workspace tests | PASS | Test job |
| Windows native workspace tests and CLI smoke test | PASS | Native tests (`windows-latest`) |
| macOS native workspace tests and CLI smoke test | PASS | Native tests (`macos-latest`) |
| Headless Chrome WASM runtime | PASS | WASM Browser Runtime |
| VS Code extension-host runtime | PASS | VS Code Extension Runtime E2E |
| Independent Source Map consumer | PASS | `source-map-js` validates the nested Unicode fixture |
| Documentation build | PASS | Documentation job |
| Coverage threshold policy | PASS | Coverage Threshold Policy |
| Stable line coverage | PASS — **78.21% (9,760/12,479)**; required 78% | Stable Line Coverage job |
| Nightly branch coverage | PASS — **65.66% (2,633/4,010)**; required 59% | Nightly Branch Coverage job |
| Linux GNU x64 build | PASS | `x86_64-unknown-linux-gnu` |
| Linux musl x64 build | PASS | `x86_64-unknown-linux-musl` |
| Windows x64 build | PASS | `x86_64-pc-windows-msvc` |
| macOS x64 build | PASS | `x86_64-apple-darwin` |
| macOS ARM64 build | QUEUED at observation time | `aarch64-apple-darwin`; no completion result was available |
| Security audit | PASS | [Security run 50405673935](https://github.com/vass-css/vass/actions/runs/50405673935) |
| Timed benchmark workflow | PASS | [Benchmark run 50405673912](https://github.com/vass-css/vass/actions/runs/50405673912) |

At observation time, **15 CI jobs had completed successfully and 1 matrix build remained queued**. The CI workflow conclusion was still `null` / queued; therefore the overall workflow must be treated as **IN PROGRESS**, not PASS.

An earlier Windows run failed in the watch test's graceful-shutdown scenario because the test did not observe the shutdown message after sending Ctrl+C. The current PR head changes the Windows test to use a dedicated process group and CTRL+BREAK; the current Windows native test passes. The earlier failure is historical and must not be attributed to the current head.

## Feature implementation and limitations

### Source Maps

The compiler emits a Source Map v3 sidecar through `vass compile --source-map`. The current implementation is deliberately limited to **one source file and line-level mappings**. It does not preserve generated/source column positions, full UTF-16 column precision, or multi-source mappings. File-backed `@use`/`@forward` and `@import` are rejected for source-map builds rather than emitting misleading maps.

The independent consumer check proves that the tested map is decodable and carries embedded source content. It does **not** prove full Source Map parity or correctness for every transformation. Treat this capability as **PARTIAL**, not complete.

### Language server and VS Code

The VS Code extension-host suite starts the real VASS executable and currently exercises:
- extension activation, language registration, and contributed command registration;
- diagnostics for invalid source;
- variable completion;
- variable hover documentation;
- go-to-definition for a variable;
- document symbols; and
- document formatting.

These tests are meaningful runtime evidence for the tested flows on the hosted CI runner. They do not establish full behavior in every editor, operating system, workspace layout, or malformed/large-file scenario. Keep cross-editor and broader compatibility claims unverified until tested.

### WASM

Headless Chrome tests cover braced and indented compilation, compressed output, invalid-style errors, and invalid stylesheet propagation. This is a focused runtime suite, not a complete browser integration matrix.

### Embedded integration

The current `vass-embedded` crate exposes only a small error/result surface and unit tests for those types. A production consumer integration, protocol round trip, importer dispatch test, or end-to-end embedding sample has not been demonstrated. Do not describe embedded compilation as production-verified.

### REPL and plugin scope

The REPL supports braced/indented input, persistent session definitions, prelude loading, help/reset/quit commands, and recovery after parse errors in the tested CLI paths. Plugin management/execution is intentionally outside the supported VASS 1.x scope; it must not be advertised as an implemented runtime feature.

### Project scaffolding

The init command prints an executable compile command with generated input/output paths. Tests cover generated templates and protection of existing user-owned configuration/entry files. CLI consumption of a project configuration file is not claimed.

### Performance

The benchmark workflow passes, but the current custom harness runs a small fixed set of 1,000-iteration cases. A single hosted-run measurement is not a statistically stable baseline, regression budget, or cross-platform performance guarantee. Do not claim performance regression protection until repeated samples and versioned thresholds are enforced.

## Remaining production blockers

1. **Release and installation verification:** no GitHub Release is published for this PR head. No successful public npm publication or consumer installation has been verified. CI package metadata validation and a build artifact are not release evidence.
2. **CI matrix completion:** the macOS ARM64 build was still queued in the latest observed CI run. A queued job is neither PASS nor FAIL.
3. **Branch integration and governance:** PR #7 is still open and unmerged. The `main` branch currently has branch protection disabled; required checks/review enforcement are therefore not configured at the branch level.
4. **Source Map scope:** source columns, UTF-16 precision, and multi-source maps remain unimplemented; tested single-source line-level output is a limited capability.
5. **Embedded runtime:** no consumer application or end-to-end embedded protocol verification exists.
6. **Coverage depth:** enforced floors are 78% line and 59% branch; current measured results are 78.21% and 65.66%. Passing a floor does not establish feature completeness or the absence of defects in uncovered paths.
7. **Portability/runtime installation:** Linux GNU and musl builds are verified on this PR head, but minimum-glibc compatibility and downloaded-release installation/runtime behavior on every declared target remain unverified.
8. **Sass compatibility scope:** VASS is Sass-inspired and is not a drop-in Sass replacement. This is a product-scope limitation, not a feature that may be silently implied by marketing copy.
9. **Performance regression controls:** the benchmark workflow runs, but no stable, versioned regression baseline is enforced.

## Release gates still required

- Complete the queued macOS ARM64 build and require a successful conclusion for the full CI matrix.
- Review and merge PR #7 only after every required check and review requirement is satisfied.
- Run and verify CI on the resulting `main` merge commit.
- Configure npm publishing access using either a package-scoped `NPM_TOKEN` for the initial/bootstrap publish or a correctly configured npm Trusted Publisher (GitHub Actions OIDC) for tokenless publishing.
- Create a version tag that exactly matches the package version only after the release candidate has been approved.
- Verify the GitHub Release archives, SHA-256 checksums, provenance attestations, and package contents.
- Install the published distribution and execute `vass --version`, `vass --help`, compile, and LSP smoke tests on every declared target. Record OS version, architecture, artifact checksum, and exact result.
- Keep unsupported Source Map and Sass-compatibility limits explicit, or implement and test the broader behavior before claiming parity.
- Add an embedded consumer integration and benchmark regression baseline before claiming those areas are production-verified.

**Conclusion:** VASS has a strong, substantially passing remediation branch, but it is still **NOT PRODUCTION READY**. The remaining evidence gates and scope limitations above must be cleared before a production-ready claim is justified.
