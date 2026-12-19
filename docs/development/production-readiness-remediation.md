# Production Readiness Remediation

**Status: FOUR REQUESTED REMEDIATION TARGETS VERIFIED — PROJECT RELEASE READINESS STILL IN PROGRESS**

Assessment head: `24657ee199c47782167a39f8a68d9fcc04b0522a`  
PR: [#7](https://github.com/vass-css/vass/pull/7)  
Full CI: [50411517890](https://github.com/vass-css/vass/actions/runs/50411517890)  
Security: [50411517868](https://github.com/vass-css/vass/actions/runs/50411517868)  
Benchmark regression: [50411517846](https://github.com/vass-css/vass/actions/runs/50411517846)

## Implemented and verified

| Area | Code changes | Evidence | Status |
| --- | --- | --- | --- |
| Source Map UTF-16 columns | Generated and original UTF-16 columns are encoded as Base64 VLQ segments for selectors, declaration properties, and declaration value starts. | Source Map unit tests plus independent `source-map-js` consumer checks on a nested Unicode fixture. | **PASS** |
| Multi-source Source Maps | Source-origin metadata is propagated through AST nodes/children produced by `@use`, `@forward`, and `@import`; output-relative paths, embedded source text, and empty-entry maps are preserved. | Independent consumer resolves selectors from four contributing source files. CLI regression tests cover empty source, multi-source modules, and root output. | **PASS** |
| Embedded compiler integration | In-process `compile_string` and `compile_file` APIs expose syntax, output style, entry path and load paths; errors are returned as typed results. | 3 library unit tests + 5 external-consumer integration tests pass. Tests cover braced/indented input, compressed output, relative imports, and missing files. | **PASS** |
| Benchmark regression protection | Nine-sample median measurements, 2,000 warm-up iterations, 20,000 iterations per sample, machine-readable output, same-runner PR base comparison, and 25% regression budget. | Checker unit tests and same-runner comparison pass for all three benchmark workloads. | **PASS** |
| Evaluator compatibility | Source metadata wrappers are traversed by `@extend` selector collection, selector rewriting, and placeholder removal. | Regression test verifies imported rules remain extendable and imported placeholders are removed. Full workspace tests pass. | **PASS** |

## Benchmark results

The candidate was measured against the PR base on the same hosted runner and using the same harness:

| Workload | Base median | Candidate median | Change | Result |
| --- | ---: | ---: | ---: | --- |
| Parser / braced / small | 3,592 ns | 3,537 ns | -1.5% | PASS |
| Evaluate + render / expanded / small | 1,695 ns | 1,744 ns | +2.9% | PASS |
| Full pipeline / compressed / small | 6,249 ns | 6,443 ns | +3.1% | PASS |

The enforced maximum regression is 25%. This is a same-runner CI guard, not a cross-machine benchmark guarantee.

## Exact-head CI verification

CI run [50411517890](https://github.com/vass-css/vass/actions/runs/50411517890) completed with **17/17 jobs passing**:

- Check, full Rust workspace tests, documentation, security, and benchmark regression.
- Independent single-source and four-source Source Map consumers.
- Embedded compiler external-consumer integration tests.
- Headless Chrome WASM and VS Code extension-host runtime E2E.
- Windows and macOS native tests.
- Stable line coverage: **78.16% (10,008/12,804)**; required 78%.
- Nightly branch coverage: **65.50% (2,649/4,044)**; required 59%.
- Linux GNU x64, Linux musl x64, Windows x64, macOS x64, and macOS ARM64 release-target builds.

## Remaining external release work

The code and test targets above are verified; these are separate release prerequisites:

1. PR #7 must be reviewed and merged before its changes become part of `main`.
2. Main-branch CI must pass on the merge commit.
3. Public npm publishing requires repository owner-controlled npm publish permission and either `NPM_TOKEN` or a verified Trusted Publisher setup.
4. A matching version tag must trigger the release workflow.
5. Published GitHub Release assets, SHA-256 checksums, provenance, npm package installation, and executable smoke tests must be verified on every declared target.
6. VASS remains Sass-inspired and is not a drop-in Sass replacement; unsupported Sass features must not be implied.

**Do not equate the verified four code targets with a published, production-ready release.**
