# Production Readiness Evidence

Assessment date: 2026-12-19  
Verified PR head: `24657ee199c47782167a39f8a68d9fcc04b0522a`  
Pull request: [#7 — production-readiness remediation](https://github.com/vass-css/vass/pull/7)  
CI run: [50411517890](https://github.com/vass-css/vass/actions/runs/50411517890)  
Security run: [50411517868](https://github.com/vass-css/vass/actions/runs/50411517868)  
Benchmark regression run: [50411517846](https://github.com/vass-css/vass/actions/runs/50411517846)  
Documentation run: [50411517863](https://github.com/vass-css/vass/actions/runs/50411517863)

## Decision

**The four remediation targets tracked in this update are implemented and verified on the PR head. The VASS project as a whole is still NOT PRODUCTION READY.**

The evidence below applies to PR #7 commit `24657ee`; it is not evidence for `main` until the PR is merged and main-branch CI passes. The CI workflow completed successfully with **17/17 jobs passing**. The security, benchmark-regression, and documentation workflows also completed successfully.

## Requested remediation targets

| Target | Implementation | Verification | Status |
| --- | --- | --- | --- |
| Source Map column precision | Source Map v3 mappings now include generated and original UTF-16 columns for emitted selectors, declaration properties, and declaration value starts. Base64 VLQ segments encode generated column, source index, original line, and original column deltas. | Unit tests cover UTF-16 columns including an astral Unicode character. Independent `source-map-js` consumer resolves generated declaration value positions to original source line/column. | **PASS** |
| Multi-source Source Maps | CSS AST nodes and children retain source-file identity. Evaluator propagates origins through file-backed `@use`, `@forward`, and `@import`; CLI normalizes paths relative to the output CSS. Empty outputs retain root `sources` and `sourcesContent`. | Independent `source-map-js` consumer decodes the four-source fixture and resolves selectors from the `@use` module, `@forward` module, `@import` file, and entry stylesheet to their original files and lines. Empty stylesheet CLI regression test passes. | **PASS** |
| Embedded integration E2E | `vass-embedded` now exposes in-process `compile_string` and `compile_file` APIs with syntax/output options and entry-relative module resolution. | `cargo test --locked -p vass-embedded`: 3 library tests and 5 external-consumer integration tests pass, including both syntaxes, compressed output, relative import, and missing-file handling. | **PASS** |
| Benchmark regression baseline | Benchmark harness performs 2,000 warm-up iterations and 9 independent samples of 20,000 iterations, reports median ns/op, and compares base/candidate on the same hosted runner. A 25% regression budget is enforced. | Unit tests validate parser/checker behavior. Benchmark workflow passes all three workloads against the PR base revision. | **PASS** |

### Source Map evidence details

The independent consumer job [50411517890](https://github.com/vass-css/vass/actions/runs/50411517890) used `source-map-js@1.3.0` and passed both fixtures:

- Single-source nested Unicode fixture: independent decoder resolved six mapping segments, including generated declaration value columns.
- Multi-source fixture: independent decoder resolved `.token`, `.forwarded`, `.legacy`, and `.main` selectors to four distinct original files: the `@use` module, `@forward` module, `@import` file, and root entry file.
- Empty source file: CLI regression test confirms the map retains the entry source name and empty `sourcesContent` even when no CSS mappings are emitted.
- Evaluator regression: imported source wrappers preserve `@extend` selector collection and placeholder removal.

These tests verify the documented fixtures and transformations. They do not claim complete Dart Sass or every possible source-map edge-case parity.

### Embedded API evidence details

The crate now compiles source in-process and does not spawn the CLI. Its integration tests import the public crate as a separate consumer would. The verified scope includes:
- braced `.vcss` and indented `.vass` input;
- expanded and compressed output;
- file-based relative import resolution from the entry file; and
- structured I/O errors for missing entry files.

This does not by itself certify every embedding use case or a third-party production consumer.

### Benchmark regression evidence details

Benchmark run [50411517846](https://github.com/vass-css/vass/actions/runs/50411517846) compared the base revision and candidate revision on the same hosted runner using the same benchmark harness:

| Workload | Base median | Candidate median | Change | 25% gate |
| --- | ---: | ---: | ---: | --- |
| Parser / braced / small | 3,592 ns | 3,537 ns | -1.5% | PASS |
| Evaluate + render / expanded / small | 1,695 ns | 1,744 ns | +2.9% | PASS |
| Full pipeline / compressed / small | 6,249 ns | 6,443 ns | +3.1% | PASS |

These are comparative measurements on one hosted runner, not a cross-machine performance guarantee or statistical confidence interval. The CI gate is the same-runner base-versus-candidate comparison with a 25% maximum regression threshold.

## Exact-head CI evidence

CI run [50411517890](https://github.com/vass-css/vass/actions/runs/50411517890), head `24657ee199c47782167a39f8a68d9fcc04b0522a`:

| Job | Result |
| --- | --- |
| Check: npm metadata, rustfmt, Clippy, workspace check | PASS |
| Full Rust workspace tests | PASS |
| Windows native workspace tests and CLI smoke test | PASS |
| macOS native workspace tests and CLI smoke test | PASS |
| Independent Source Map consumer | PASS |
| Headless Chrome WASM runtime | PASS |
| VS Code extension-host runtime E2E | PASS |
| Embedded compiler consumer E2E | PASS |
| Documentation build | PASS |
| Coverage threshold policy | PASS |
| Stable line coverage | PASS — **78.16% (10,008/12,804)**; required 78% |
| Nightly branch coverage | PASS — **65.50% (2,649/4,044)**; required 59% |
| Linux GNU x64 build | PASS — `x86_64-unknown-linux-gnu` |
| Linux musl x64 build | PASS — `x86_64-unknown-linux-musl` |
| Windows x64 build | PASS — `x86_64-pc-windows-msvc` |
| macOS x64 build | PASS — `x86_64-apple-darwin` |
| macOS ARM64 build | PASS — `aarch64-apple-darwin` |

**Overall CI: 17/17 jobs PASS; conclusion: success.**

The separate security workflow [50411517868](https://github.com/vass-css/vass/actions/runs/50411517868) passed. The benchmark regression workflow [50411517846](https://github.com/vass-css/vass/actions/runs/50411517846) passed. The documentation workflow [50411517863](https://github.com/vass-css/vass/actions/runs/50411517863) passed.

## Remaining production blockers outside these four targets

1. **No published distribution:** the repository has no verified public GitHub Release or public npm publication for this PR head. Workflow build artifacts are not the same as a published release.
2. **Release credentials/ownership:** npm publishing still requires package publishing rights and a configured repository `NPM_TOKEN` or a verified npm Trusted Publisher setup. These account-level credentials cannot be inferred or fabricated.
3. **PR integration:** PR #7 remains open and unmerged. Its evidence is not yet main-branch evidence.
4. **Release installation verification:** the published archives, checksums, provenance attestations, npm install, and executable smoke tests must be verified after an approved release is created.
5. **Product compatibility scope:** VASS is Sass-inspired, not a drop-in Sass replacement. Unsupported Sass language features must remain documented as limitations unless separately implemented and tested.
6. **Additional platform/runtime scope:** minimum-glibc runtime compatibility, broader cross-editor behavior, and a real third-party embedded consumer application remain outside the current verified test matrix.

## Release gates still required

- Review and merge PR #7 only after repository review policy is satisfied.
- Verify CI on the resulting `main` merge commit.
- Configure npm publishing rights using an owner-controlled secret or trusted-publisher setup.
- Create a matching version tag only after approving the release candidate.
- Verify release archives, SHA-256 checksums, provenance, npm installation, and executable smoke tests on each declared target.
- Keep Sass-compatibility and all untested edge cases explicit.

**Conclusion:** the four requested code targets are implemented and verified on PR head `24657ee`. VASS itself must still be labelled **NOT PRODUCTION READY** until the external release and integration gates above are completed and verified.
