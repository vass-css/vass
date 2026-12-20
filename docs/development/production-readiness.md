# VASS Production Readiness and Verification Status

Assessment date: 2026-12-20  
Merged main baseline before PR #14: `9924007cc5208a5d454abeee31aec0c1d44f3db2`  
Follow-up PR: [#14 — Complete AST source spans and platform verification](https://github.com/vass-css/vass/pull/14)  
Verified code head: `fe97c6e38f8427b199b059832fa49e4fce0a7c35`  
PR #14 CI: [50635381471](https://github.com/vass-css/vass/actions/runs/50635381471)  
PR #14 Release and Packaging: [50635381388](https://github.com/vass-css/vass/actions/runs/50635381388)  
Security Audit: [50635381462](https://github.com/vass-css/vass/actions/runs/50635381462)  
Benchmark Regression: [50635381465](https://github.com/vass-css/vass/actions/runs/50635381465)  
Documentation: [50635381427](https://github.com/vass-css/vass/actions/runs/50635381427)

## Decision

**VASS is still NOT PRODUCTION READY.** PR #13 was merged into `main`; PR #14's code head passed the full configured CI and eight-target package/install matrix. PR #14 remains a pull request until merged, so its successful checks are not yet main-branch evidence.

No public GitHub Release or npm publication has been verified. The PR workflow intentionally skipped `release` and `publish-npm`; CI artifacts and packaging jobs are not a public release.

## 1. Main-branch baseline after PR #13

PR [#13](https://github.com/vass-css/vass/pull/13) was squash-merged into `main` at `9924007cc5208a5d454abeee31aec0c1d44f3db2`.

| Workflow | Run | Result |
|---|---:|---|
| Main CI | [50630235843](https://github.com/vass-css/vass/actions/runs/50630235843) | **17/17 jobs PASS** |
| Security Audit | [50630235886](https://github.com/vass-css/vass/actions/runs/50630235886) | **PASS** |
| Documentation | [50630235829](https://github.com/vass-css/vass/actions/runs/50630235829) | **PASS** |

Merged implementation:
- `vass-fmt` is the shared formatter implementation used by CLI and LSP.
- `vass-linter` exposes reusable source/file validation APIs, used by `vass check`.
- `vass-io` exposes sync/async read and compile APIs, file output, relative module loading, and input/output collision protection.
- `vass-wasm` supports explicit syntax selection while preserving existing compile exports.

Main-baseline coverage:
- Stable line coverage: **78.36% (10,109 / 12,900)**; threshold 78%.
- Nightly branch coverage: **65.59% (2,655 / 4,048)**; threshold 59%.

Coverage is a test metric, not a feature-completion percentage.

## 2. PR #14 — AST source-span implementation

PR #14 introduces a span-aware parse result without changing the existing AST enum layout or breaking legacy parse APIs.

Public API shape:
- `ParsedStylesheet` contains the normal `Stylesheet` and an ordered `node_spans` index.
- Each indexed node records a stable preorder ID, optional parent ID, `AstNodeKind`, and source `Span`.
- `parse_with_spans(source, syntax)` provides the span-aware parser entry point.
- `parse_file_with_spans(source, path)` derives syntax from the source path.
- The existing `parse()` APIs retain a span-collection-disabled fast path.

Captured source nodes:
- Every stylesheet statement in braced `.vcss` and indented `.vass` syntax, including nested statements.
- Complete expression productions and nested grammar nodes for value lists, boolean logic, comparisons, arithmetic, unary/primary expressions, brackets, and parentheses.
- Interpolated `#{...}` expressions, rebased to the original stylesheet's UTF-8 byte offsets and one-based line/column positions.
- Trailing loud comments as separate statement spans, with declaration and expression spans ending before the trailing comment.

Regression coverage includes:
- contiguous preorder IDs and valid parent references;
- UTF-8-safe source ranges and one-based line/column positions;
- nested statement and expression hierarchy in both syntaxes;
- equality of the AST payload returned by `parse()` and `parse_with_spans()`;
- correct interpolation source offsets;
- bracket/parenthesis spans including opening and closing delimiters;
- non-overlapping declaration and trailing-comment spans; and
- multiline value-continuation regression tests.

The current span index is a sidecar to the language AST. It does not insert a `Span` field into every existing public enum variant; this preserves compatibility with existing AST consumers.

## 3. Exact-head CI evidence

CI run [50635381471](https://github.com/vass-css/vass/actions/runs/50635381471), head `fe97c6e38f8427b199b059832fa49e4fce0a7c35`:

**22/22 jobs passed.**

| Verification | Result |
|---|---|
| Formatting, Clippy, workspace check | **PASS** |
| Full Cargo workspace test job, including AST-span and multiline regression tests | **PASS** |
| Windows native workspace tests and CLI smoke | **PASS** |
| macOS native workspace tests and CLI smoke | **PASS** |
| Linux musl CLI executed inside Alpine 3.23 | **PASS** |
| GNU CLI built and executed on Ubuntu 22.04 / glibc 2.35 | **PASS** |
| Windows x64 build commit matched workflow SHA; SHA-256 manifest produced | **PASS** |
| Separate job downloaded Windows executable, independently checked commit/SHA-256, then ran version and compile smoke tests | **PASS** |
| Neovim built-in LSP client initialize/attach, document symbols, formatting | **PASS** |
| VS Code extension-host runtime E2E | **PASS** |
| WASM browser runtime | **PASS** |
| Embedded compiler external-consumer E2E | **PASS** |
| Independent Source Map consumer | **PASS** |
| Stable line coverage | **78.62% (10,341 / 13,153)**; threshold 78% |
| Nightly branch coverage | **65.75% (2,714 / 4,128)**; threshold 59% |
| Five additional CI release-target builds | **PASS** |

These results are bound to exact code head `fe97c6e`. Later documentation-only commits in PR #14 require their own checks; they do not change the tested code, but merge must wait for the current PR head's required checks.

## 4. Release and packaging verification

Release and Packaging workflow [50635381388](https://github.com/vass-css/vass/actions/runs/50635381388) completed successfully on the same code head:

**Validation: PASS. Eight of eight target build/install jobs: PASS.**

| Target | Result |
|---|---|
| Linux x64 GNU | **PASS** |
| Linux ARM64 GNU | **PASS** |
| Linux x64 musl (DEB/RPM/APK and archive install smoke) | **PASS** |
| Linux ARM64 musl (DEB/RPM/APK and archive install smoke) | **PASS** |
| Windows x64 (EXE/MSI install/uninstall smoke) | **PASS** |
| Windows ARM64 (EXE/MSI install/uninstall smoke) | **PASS** |
| macOS x64 (PKG/DMG install/mount smoke) | **PASS** |
| macOS ARM64 (PKG/DMG install/mount smoke) | **PASS** |

The workflow also has checksum-manifest generation, re-download verification, and GitHub build-provenance attestation in its actual tag-triggered release path. PR build/install tests establish the generated artifacts' CI behavior; they are not equivalent to verifying public release assets.

The `release` job and `publish-npm` job were **SKIPPED** for this pull request, by design.

## 5. Public release and npm publication blockers

The repository has a configured eight-target release workflow, but:
- No public GitHub Release or version tag was present at the time of this check.
- No public npm package publication was verified.
- The npm workflow requires an approved matching version tag, a successful GitHub Release workflow, and owner-controlled npm publishing rights.
- The required `NPM_TOKEN` secret or a verified Trusted Publisher configuration cannot be inferred or supplied by this automation.
- Publishing requires an explicit release workflow dispatch with npm publication enabled.
- Post-publication install tests and public-asset checksum/provenance verification cannot pass until real public artifacts exist.

The connected GitHub actions available in this session support repository reads and branch/file updates but do not expose create-tag, create-release, or workflow-dispatch operations. Therefore public publication is an **owner-action blocker**, not a code/CI failure.

Never share an npm token in chat. The repository owner should configure the secret or Trusted Publisher in repository settings, create/approve the intended version tag, and run the release workflow with publication enabled.

## 6. Nine acceptance gates

| # | Acceptance gate | Status | Evidence / remaining action |
|---:|---|---|---|
| 1 | Merge PR #13 into main | **PASS** | Merged at `9924007`; main CI passed 17/17. |
| 2 | Complete AST source spans for statements and nested expression productions | **PASS on PR #14 code head** | Span-aware API and regression suite passed in CI run `50635381471`; PR #14 merge still pending. |
| 3 | Linux musl and minimum-glibc runtime | **PASS on PR #14 code head** | Alpine 3.23 and Ubuntu 22.04 / glibc 2.35 execution passed. |
| 4 | Independently verify Windows executable commit and SHA-256 | **PASS on PR #14 code head** | Separate artifact download/verification job and execution smoke passed. |
| 5 | Windows, Linux, and macOS runtime feature matrix | **PASS for tested matrix** | Native Windows/macOS tests, Linux musl/glibc, both syntax CLI smoke tests, plus eight package/install targets. Untested OS versions/devices remain outside the claim. |
| 6 | LSP runtime outside VS Code | **PASS for Neovim** | Real Neovim built-in LSP client tested initialize/attach, symbols, and formatting. Other LSP clients remain unverified. |
| 7 | Publish real GitHub Release and npm package and test installation | **BLOCKED — owner action required** | No tag/release/public npm package; create-tag/release/dispatch and npm publishing credential are unavailable here. |
| 8 | Release checksum, provenance, and all-platform artifact smoke | **PASS for PR build artifacts; public release UNVERIFIED** | All eight packaging smoke jobs passed. Public release checksum/provenance cannot be verified before publication. |
| 9 | Synchronize README and readiness documentation | **IN PROGRESS** | Current PR documentation is being updated to the exact `fe97c6e` evidence and will be CI-checked before merge. |

## 7. Explicit product-scope limitations

These remain intentional VASS 1.x scope decisions, not hidden completion claims:
- Plugin execution is outside the supported VASS 1.x scope.
- VASS is Sass-inspired and is not a drop-in Sass replacement.
- The linter currently provides syntax and semantic checks; a full stylistic rule engine and autofix system are not claimed.
- Only the editors, operating systems, libc versions, architectures, and workflows listed above have current direct runtime evidence.

## Final status

- PR #13 shared-library work: merged into `main`.
- PR #14 implementation at code head `fe97c6e`: 22/22 CI and 8/8 release-target packaging jobs passed.
- PR #14 merge: pending.
- Public GitHub Release and npm publication: **BLOCKED on repository-owner release setup/credentials and an explicit release operation**.
- Production readiness: **NOT READY** until publication, public artifact verification, and post-release installation complete.

**Project status: IMPLEMENTATION VERIFIED FOR TESTED SCOPE — PUBLIC RELEASE PENDING — NOT PRODUCTION READY.**
