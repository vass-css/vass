# VASS Production Readiness and Verification Status

Assessment date: 2026-12-20  
Current branch: `main` plus open follow-up PR #14  
Merged baseline: `9924007cc5208a5d454abeee31aec0c1d44f3db2`  
Follow-up PR: [#14 — Complete AST source spans and platform verification](https://github.com/vass-css/vass/pull/14)  
PR #14 current working head at the time of this document update: `8a48b8acb8a27b5503e2a953b7271a3ed9a1963d`

## Decision

**VASS is still NOT PRODUCTION READY.** The shared formatter, linter, I/O, and WASM API work has been merged and verified on `main`. PR #14 extends source-span indexing and adds runtime evidence for musl, minimum glibc, Windows binary provenance, and a second LSP client. The final PR #14 code head still requires its own complete CI and packaging matrix to pass before it can be merged.

No public GitHub Release or npm publication has been verified. Build artifacts produced by pull-request CI are not a public release.

## 1. Main-branch evidence after PR #13

PR [#13](https://github.com/vass-css/vass/pull/13) was squash-merged into `main` at commit `9924007cc5208a5d454abeee31aec0c1d44f3db2`.

| Workflow | Run | Result |
|---|---:|---|
| Main CI | [50630235843](https://github.com/vass-css/vass/actions/runs/50630235843) | **17/17 jobs PASS** |
| Security Audit | [50630235886](https://github.com/vass-css/vass/actions/runs/50630235886) | **PASS** |
| Documentation | [50630235829](https://github.com/vass-css/vass/actions/runs/50630235829) | **PASS** |

The merged baseline includes:
- `vass-fmt` as the shared formatter implementation, used by CLI and LSP.
- Reusable `vass-linter` source/file validation APIs, used by `vass check`.
- Sync/async `vass-io` read and compile APIs, file output, relative module loading, and input/output collision protection.
- Explicit WASM syntax selection while preserving the existing compile exports.

Coverage from main CI run `50630235843`:
- Stable line coverage: **78.36% (10,109 / 12,900)**; threshold 78%.
- Nightly branch coverage: **65.59% (2,655 / 4,048)**; threshold 59%.

Coverage is a test metric, not a feature-completion percentage.

## 2. PR #14 implementation

PR #14 adds a span-aware parse result while preserving the existing parse APIs and their normal fast path.

Current implementation design:
- `ParsedStylesheet` contains the normal `Stylesheet` and an ordered `node_spans` index.
- Every recorded span has a stable preorder node ID, optional parent ID, node category, and source `Span`.
- Statement spans are captured in both indented `.vass` and braced `.vcss` parsers, including nested statements.
- Complete value-expression spans and nested expression grammar productions are captured for value lists, boolean/comparison/arithmetic expressions, unary/primary expressions, brackets, and parenthesized forms.
- Spans use UTF-8 byte offsets and the parser's one-based source line/column positions.
- Legacy parse APIs disable span collection so ordinary parsing does not build the optional span index.

The parser tests validate contiguous node IDs, parent resolution, nested statement hierarchy, nested expression hierarchy, and valid UTF-8 source ranges for both syntaxes.

**Important:** PR #14's expanded span implementation is not considered verified until the latest PR head passes formatting, Clippy, workspace checks, tests, and the platform matrix. Do not infer success from a prior commit's CI.

## 3. Runtime and platform verification

The following jobs passed in CI run [50631173353](https://github.com/vass-css/vass/actions/runs/50631173353), head `828c42013715b878d2218293f59f52f68d66d902`. All **22/22 jobs** completed successfully on that tested head. Later changes to expression-span collection and parser fast paths require a fresh run on the latest PR #14 head.

| Verification | Evidence on head `828c420` | Status for that tested head |
|---|---|---|
| Linux musl runtime | Built musl CLI and executed it in Alpine 3.23; version and compile smoke tests | **PASS** |
| Minimum glibc runtime | Built and executed on Ubuntu 22.04 / glibc 2.35 | **PASS** |
| Windows x64 binary provenance | Build commit matched workflow SHA; SHA-256 manifest generated | **PASS** |
| Independent Windows executable check | Separate job downloaded artifact, compared commit and SHA-256, ran version and compile smoke tests | **PASS** |
| Windows native workspace and CLI tests | Native workspace tests, CLI smoke, both syntax compile tests | **PASS** |
| macOS native workspace and CLI tests | Native workspace tests, CLI smoke, both syntax compile tests | **PASS** |
| Neovim built-in LSP client | Real Neovim client initialized, attached, queried document symbols, and requested formatting | **PASS** |
| VS Code extension-host E2E | Extension activation/runtime checks | **PASS** |
| WASM browser runtime | Headless browser tests | **PASS** |
| Embedded compiler consumer | External consumer E2E | **PASS** |
| Independent Source Map consumer | Single-source and multi-source mapping fixtures | **PASS** |
| Stable line and nightly branch coverage | Both coverage jobs and threshold policy | **PASS** |
| Five target release builds in CI | Linux GNU, Linux musl, Windows x64, macOS x64, macOS ARM64 | **PASS** |

These results are tied to the exact `828c420` PR head. They are not evidence that the later source changes in PR #14 passed. Check the current [PR #14 checks](https://github.com/vass-css/vass/pull/14) for the final head.

## 4. Release and packaging

The repository's Release and Packaging workflow defines an eight-target packaging matrix:

- Linux x64/ARM64 GNU.
- Linux x64/ARM64 musl, including DEB/RPM/APK and portable archive install smoke tests.
- Windows x64/ARM64 EXE and MSI install/uninstall smoke tests.
- macOS x64/ARM64 PKG and DMG install/mount smoke tests.

It also defines SHA-256 manifests, checksum re-download verification, GitHub build-provenance attestation, and publication of a GitHub Release when a version tag is pushed.

PR #14 expands the workflow's pull-request path filters so changes under `crates/**`, `bins/**`, packaging, and the relevant workflows trigger the packaging validation/build matrix.

A successful PR packaging run proves build and install-test behavior for its generated artifacts; it does not create a public release. The actual release job is gated on a version tag.

## 5. npm publication requirements

The npm package is configured as `vass-css@1.0.0`. Its postinstall script:
- detects the host target and Linux libc;
- downloads the corresponding GitHub Release executable;
- validates HTTPS download hosts and bounded downloads;
- verifies the release `SHA256SUMS.txt` entry against the downloaded binary before installation.

The publish workflow requires:
- an approved `v1.0.0` tag matching the workspace and npm package versions;
- a successful GitHub Release workflow;
- owner-controlled npm publish rights and a configured repository `NPM_TOKEN` (or a separately verified Trusted Publisher setup);
- explicit workflow dispatch with npm publication enabled.

The GitHub Release API returned an empty release list during this assessment. No npm publication was verified. Never mark publication or post-publication installation as PASS until the package exists in the public registry and a clean install has been exercised.

## 6. Remaining acceptance gates

| # | Acceptance gate | Latest verified state |
|---:|---|---|
| 1 | PR #13 merged into main | **PASS** — merge commit `9924007` |
| 2 | Complete source spans for statements and nested expression productions | **IMPLEMENTED IN PR #14; final-head CI pending** |
| 3 | Linux musl and minimum-glibc runtime | **PASS on tested head `828c420`; rerun on final PR #14 head** |
| 4 | Windows executable commit and SHA-256 independent verification | **PASS on tested head `828c420`; rerun on final PR #14 head** |
| 5 | Windows/Linux/macOS runtime feature matrix | **Expanded tests PASS on tested head `828c420`; final-head matrix pending** |
| 6 | LSP runtime outside VS Code | **Neovim PASS on tested head `828c420`; final-head rerun pending** |
| 7 | Public GitHub Release and npm publication/install | **NOT PUBLISHED / NOT VERIFIED** |
| 8 | Public release checksum, provenance, and platform artifact verification | **Workflow implementation exists; public release verification pending** |
| 9 | README and readiness documentation synchronized | **IN PROGRESS** — this report and the README are being updated with current branch evidence |

## 7. Product-scope limitations

These are deliberate VASS 1.x scope decisions, not hidden implementation successes:
- Plugin execution remains outside supported VASS 1.x scope.
- VASS is Sass-inspired and is not a drop-in Sass replacement.
- The current linter provides syntax and semantic checks; a full stylistic rule engine and autofix system are not claimed.
- Untested platforms, third-party editor integrations, and runtime combinations must remain marked unverified.

## Final status

The PR #13 shared-library work is merged and main CI is green. PR #14 has added substantial source-span and runtime-verification work. Its latest code head still needs fresh CI and packaging verification. Actual GitHub Release and npm publication remain external release operations requiring a version tag and repository-owner publishing credentials.

**Project status: IN PROGRESS — NOT PRODUCTION READY.**
