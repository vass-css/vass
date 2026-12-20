# Historical Production Readiness Remediation — PR #7

> **Historical record.** This document records four remediation targets implemented and tested on PR #7 commit
> `24657ee199c47782167a39f8a68d9fcc04b0522a` and CI run
> [50411517890](https://github.com/vass-css/vass/actions/runs/50411517890).
> It is not the current repository status and must not be used as evidence for `main`,
> PR #13, PR #14, or any published release.
>
> For current evidence, use [production-readiness.md](production-readiness.md).

## Historical implementation snapshot

| Area | Historical result on PR #7 | Evidence scope |
|---|---|---|
| Source Map UTF-16 columns | **PASS** | Unit tests and independent `source-map-js` consumer for tested selector/declaration locations. |
| Multi-source Source Maps | **PASS** | Independent consumer resolved the documented four-source `@use`, `@forward`, `@import`, and entry fixture. |
| Embedded compiler integration | **PASS** | Three library tests and five external-consumer tests for string/file compilation, both syntaxes, relative imports, compressed output, and missing files. |
| Benchmark regression guard | **PASS** | Same-runner base/candidate comparison; all three measured workloads stayed within the 25% regression budget. |

Historical CI run [50411517890](https://github.com/vass-css/vass/actions/runs/50411517890) completed 17/17 jobs successfully on PR #7 head `24657ee`. Its line coverage was 78.16% and branch coverage was 65.50% under the then-current thresholds.

## Historical benchmark values

| Workload | Base median | Candidate median | Change |
|---|---:|---:|---:|
| Parser / braced / small | 3,592 ns | 3,537 ns | -1.5% |
| Evaluate + render / expanded / small | 1,695 ns | 1,744 ns | +2.9% |
| Full pipeline / compressed / small | 6,249 ns | 6,443 ns | +3.1% |

These values are a dated same-runner regression check, not a current performance claim or cross-machine guarantee.

## Historical release limitations

At the time of this snapshot, no public GitHub Release or npm package was verified. PR #7 remained unmerged at that time. Those statements are historical and have since been superseded for source integration by PR #13's merge; current publication status is tracked in [production-readiness.md](production-readiness.md).

**Do not interpret this historical remediation record as a current release-readiness certificate.**
