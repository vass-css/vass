# VASS Production Readiness and Verification Status

Assessment date: 2026-12-20  
Current main commit after PR #14: `131211cf08b9c3d9bfc661ea88a15c0ed12d7d1d`  
PR #13 merge: `9924007cc5208a5d454abeee31aec0c1d44f3db2`  
PR #14 merge: `131211cf08b9c3d9bfc661ea88a15c0ed12d7d1d`  
Post-merge main CI: [50636805484](https://github.com/vass-css/vass/actions/runs/50636805484)  
Post-merge Security Audit: [50636805511](https://github.com/vass-css/vass/actions/runs/50636805511)  
Post-merge Documentation: [50636805525](https://github.com/vass-css/vass/actions/runs/50636805525)  
PR #14 Release and Packaging matrix: [50635381388](https://github.com/vass-css/vass/actions/runs/50635381388)  
PR #14 Benchmark Regression: [50636133538](https://github.com/vass-css/vass/actions/runs/50636133538)

## Decision

**VASS is still NOT PRODUCTION READY.** PR #13 and PR #14 are both merged into `main`. The post-merge main commit `131211c` passed 22/22 CI jobs; the post-merge Security Audit and Documentation workflows also passed. The eight-target build/install packaging matrix passed on PR #14's code-bearing head, and the merged main commit re-ran the complete CI/runtime matrix.

No public GitHub Release, version tag, or npm publication has been verified. The pull-request packaging workflow intentionally skipped the tag-triggered `release` and `publish-npm` operations; CI artifacts and install-smoke tests are not public releases.

## 1. Main-branch verification after PR #13 and PR #14

PR [#13](https://github.com/vass-css/vass/pull/13) was squash-merged at `9924007cc5208a5d454abeee31aec0c1d44f3db2`. PR [#14](https://github.com/vass-css/vass/pull/14) was then squash-merged at the current `main` commit `131211cf08b9c3d9bfc661ea88a15c0ed12d7d1d`.

| Workflow | Run | Result |
|---|---:|---|
| Post-merge Main CI | [50636805484](https://github.com/vass-css/vass/actions/runs/50636805484) | **22/22 jobs PASS** |
| Post-merge Security Audit | [50636805511](https://github.com/vass-css/vass/actions/runs/50636805511) | **PASS** |
| Post-merge Documentation | [50636805525](https://github.com/vass-css/vass/actions/runs/50636805525) | **PASS** |
| PR #14 Release and Packaging | [50635381388](https://github.com/vass-css/vass/actions/runs/50635381388) | **Validation + 8/8 target jobs PASS** |

Merged implementation:
- `vass-fmt` is the shared formatter implementation used by CLI and LSP.
- `vass-linter` exposes reusable source/file validation APIs, used by `vass check`.
- `vass-io` exposes sync/async read and compile APIs, file output, relative module loading, and input/output collision protection.
- `vass-wasm` supports explicit syntax selection while preserving existing compile exports.

Post-merge main coverage (CI run `50636805484`):
- Stable line coverage: **78.62% (10,341 / 13,153)**; threshold 78%.
- Nightly branch coverage: **65.75% (2,714 / 4,128)**; threshold 59%.

Coverage is a test metric, not a feature-completion percentage.

## 2. Merged PR #14 — AST source-span implementation

PR #14 has been merged into `main`. It introduces a span-aware parse result without changing the existing AST enum layout or breaking legacy parse APIs.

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

## 3. Post-merge main CI evidence

CI run [50636805484](https://github.com/vass-css/vass/actions/runs/50636805484), current main commit `131211cf08b9c3d9bfc661ea88a15c0ed12d7d1d`:

**22/22 jobs passed on the merged main commit.** The code-bearing PR #14 head also passed all 22 jobs in [run 50635381471](https://github.com/vass-css/vass/actions/runs/50635381471).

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

These results are bound to the merged main commit `131211c`. The same source implementation had already passed the eight-target packaging workflow and PR code-head CI before merge. The post-merge CI rerun confirms that the merged source and documentation remain green on `main`.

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
| 1 | Merge PR #13 and PR #14 into main | **PASS** | PR #13 merged at `9924007`; PR #14 merged at current main commit `131211c`; post-merge CI passed 22/22. |
| 2 | AST source spans for statements and nested expression productions | **PASS on main** | Span-aware API and regression suite passed before and after merge; covers both syntaxes, nested statements/expressions, interpolation, grouping delimiters, and trailing comments. The span index is a backward-compatible sidecar rather than a breaking inline field addition to every public enum variant. |
| 3 | Linux musl and minimum-glibc runtime | **PASS on main** | Alpine 3.23 and Ubuntu 22.04 / glibc 2.35 execution passed in main CI run `50636805484`. |
| 4 | Independent Windows executable commit and SHA-256 verification | **PASS on main** | Separate build, artifact-download, commit/hash comparison, version and compile smoke tests passed in main CI run `50636805484`. |
| 5 | Windows, Linux, and macOS runtime feature matrix | **PASS for tested matrix** | Native Windows/macOS tests, Linux musl/glibc, both syntax CLI smoke tests, and eight package/install targets passed. Untested OS versions/devices remain outside the claim. |
| 6 | LSP runtime outside VS Code | **PASS for Neovim** | Real Neovim built-in LSP client tested initialize/attach, document symbols, and formatting on main. Other LSP clients remain unverified. |
| 7 | Publish real GitHub Release and npm package and test installation | **BLOCKED — owner action required** | No version tag, GitHub Release, or npm publication exists. Owner must configure publishing credentials/Trusted Publisher, approve the version tag, and dispatch the release workflow. |
| 8 | Release checksum, provenance, and all-platform artifact smoke | **PASS for PR package artifacts; public release UNVERIFIED** | Eight target package/install tests passed; tag-triggered checksum/provenance publication and post-release install checks remain pending until actual publication. |
| 9 | Synchronize README and readiness documentation | **PASS** | README and this report now reference merged main `131211c`, post-merge CI `50636805484`, Security Audit `50636805511`, Documentation `50636805525`, and the eight-target packaging run. |

## 7. Explicit product-scope limitations

These remain intentional VASS 1.x scope decisions, not hidden completion claims:
- Plugin execution is outside the supported VASS 1.x scope.
- VASS is Sass-inspired and is not a drop-in Sass replacement.
- The linter currently provides syntax and semantic checks; a full stylistic rule engine and autofix system are not claimed.
- Only the editors, operating systems, libc versions, architectures, and workflows listed above have current direct runtime evidence.

## Final status

- PR #13 and PR #14 implementation work: merged into `main`.
- Current main commit `131211c`: **22/22 CI jobs PASS**.
- Post-merge Security Audit and Documentation: **PASS**.
- Release packaging on PR #14 code head: **8/8 target build/install smoke jobs PASS**.
- Public GitHub Release and npm publication: **BLOCKED on repository-owner release setup/credentials and an explicit tag/dispatch action**.
- Production readiness: **NOT READY** until public publication, public artifact checksum/provenance verification, and post-release installation complete.

**Project status: IMPLEMENTATION VERIFIED FOR TESTED SCOPE — PUBLIC RELEASE PENDING — NOT PRODUCTION READY.**
