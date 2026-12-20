<div align="center">
  <img src="https://capsule-render.vercel.app/api?type=waving&color=0:06B6D4,45:6366F1,100:EC4899&height=220&section=header&text=VASS&fontSize=86&fontColor=ffffff&fontAlignY=36&desc=Write%20beautiful%20stylesheets.%20Compile%20them%20to%20CSS.&descAlignY=60&descSize=16&animation=twinkling" width="100%" alt="VASS animated gradient banner">

  <img src="https://readme-typing-svg.demolab.com?font=Fira+Code&weight=600&size=18&pause=1000&color=38BDF8&center=true&vCenter=true&width=720&lines=Modern+CSS+preprocessing%2C+powered+by+Rust.;Indented+%60.vass%60+or+braced+%60.vcss%60+syntax.;One+language.+One+compiler.+Plain+CSS+output." alt="Animated VASS tagline">

  <br>
  <h1>VASS — A Modern CSS Preprocessor</h1>
  <p><strong>Two expressive stylesheet syntaxes. One CSS output.</strong></p>
  <p>Write stylesheets with indentation or braces, use Sass-inspired language features,<br>and compile your source into standard CSS with a Rust-powered toolchain.</p>

  <p>
    <a href="https://github.com/vass-css/vass/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/vass-css/vass/ci.yml?branch=main&style=for-the-badge&logo=githubactions&logoColor=white&label=CI" alt="CI status"></a>
    <a href="https://github.com/vass-css/vass/blob/main/LICENSE"><img src="https://img.shields.io/badge/License-Apache--2.0-8B5CF6?style=for-the-badge&logo=apache&logoColor=white" alt="Apache 2.0 license"></a>
    <img src="https://img.shields.io/badge/Rust-1.99%2B-DEA584?style=for-the-badge&logo=rust&logoColor=white" alt="Rust 1.99 or newer">
    <img src="https://img.shields.io/badge/Edition-2024-2563EB?style=for-the-badge" alt="Rust edition 2024">
  </p>
  <p>
    <a href="https://github.com/vass-css/vass/stargazers"><img src="https://img.shields.io/github/stars/vass-css/vass?style=flat-square&logo=github&color=F59E0B" alt="GitHub stars"></a>
    <a href="https://github.com/vass-css/vass/forks"><img src="https://img.shields.io/github/forks/vass-css/vass?style=flat-square&logo=github&color=0EA5E9" alt="GitHub forks"></a>
    <a href="https://github.com/vass-css/vass/issues"><img src="https://img.shields.io/github/issues/vass-css/vass?style=flat-square&logo=github&color=EC4899" alt="Open issues"></a>
    <a href="https://github.com/vass-css/vass/commits/main"><img src="https://img.shields.io/github/last-commit/vass-css/vass?style=flat-square&logo=git&color=22C55E" alt="Last commit"></a>
  </p>
  <p>
    <a href="#-quick-start">🚀 Quick Start</a> ·
    <a href="#-features">✨ Features</a> ·
    <a href="#-language-at-a-glance">🧩 Language</a> ·
    <a href="#-cli-toolbox">⌨️ CLI</a> ·
    <a href="#-documentation">📚 Documentation</a> ·
    <a href="#-contributing">🤝 Contributing</a>
  </p>
</div>

---

> [!IMPORTANT]
> **VASS is under active development and is not production-ready yet.** It is not a drop-in replacement for Sass. Source Map v3 output supports UTF-16 generated/original columns and multi-source mappings for tested file-backed `@use`, `@forward`, and `@import` flows. The in-process `vass-embedded` compile API and same-runner benchmark regression gate are implemented and verified. Plugin execution is intentionally outside the supported VASS 1.x scope. No public GitHub Release or npm publication is available yet. Read the [production-readiness report](docs/development/production-readiness.md) before adopting VASS in a production workflow.

## 🌌 What is VASS?

**VASS** is a modern CSS preprocessor written in Rust. It provides a Sass-inspired language for authoring maintainable stylesheets and compiles both supported source syntaxes into standard CSS.

| File extension | Syntax | Description |
| --- | --- | --- |
| `.vass` | Indented | Indentation-based, brace-free stylesheet syntax |
| `.vcss` | Braced | Block-based syntax using braces and semicolons |

The repository includes a command-line compiler, language-server implementation, formatter and linter crates, VS Code language support, and Rust/WASM integration crates.

## 📊 Project Status & Development Progress

<p align="center">
  <img src="https://img.shields.io/badge/PROJECT-IN_PROGRESS-0EA5E9?style=for-the-badge&logo=github&logoColor=white" alt="Project in progress">
  <img src="https://img.shields.io/badge/PRODUCTION-NOT_READY-EF4444?style=for-the-badge&logo=stop&logoColor=white" alt="Not production ready">
  <img src="https://img.shields.io/badge/VERSION-1.0.0-6366F1?style=for-the-badge" alt="Version 1.0.0">
  <img src="https://img.shields.io/badge/LAST_AUDIT-2026--12--20-64748B?style=for-the-badge" alt="Last audited December 20, 2026">
</p>

<p align="center">
  <strong>Evidence-driven development · Transparent verification · No unsupported completion claims</strong>
</p>

> [!IMPORTANT]
> **VASS remains under active development and is NOT production-ready.** PR [#13](https://github.com/vass-css/vass/pull/13) was merged at [`9924007`](https://github.com/vass-css/vass/commit/9924007cc5208a5d454abeee31aec0c1d44f3db2); PR [#14](https://github.com/vass-css/vass/pull/14) was merged at the current `main` commit [`131211c`](https://github.com/vass-css/vass/commit/131211cf08b9c3d9bfc661ea88a15c0ed12d7d1d). Post-merge [main CI run 50636805484](https://github.com/vass-css/vass/actions/runs/50636805484) passed **22/22 jobs**. The post-merge Security Audit [50636805511](https://github.com/vass-css/vass/actions/runs/50636805511) and Documentation [50636805525](https://github.com/vass-css/vass/actions/runs/50636805525) also passed. The merged implementation includes span-aware parsing for both syntaxes, the shared formatter, reusable linter APIs, sync/async I/O APIs, explicit WASM syntax selection, and verified platform/LSP runtime tests.
>
> The source changes in PR #14 also passed the eight-target build/install packaging matrix [run 50635381388](https://github.com/vass-css/vass/actions/runs/50635381388). No public GitHub Release, version tag, or npm publication has been verified; the tag-triggered release and npm publish operations remain owner-controlled and were skipped for the pull request.

### ⚡ Project Health at a Glance

<table>
  <tr>
    <td align="center" width="25%">
      <strong>🐧 Linux Artifact</strong><br>
      <img src="https://img.shields.io/badge/10%2F10-VERIFIED-16A34A?style=flat-square" alt="Linux artifact verification"><br>
      <sub>Artifact criteria verified</sub>
    </td>
    <td align="center" width="25%">
      <strong>⌨️ Linux CLI</strong><br>
      <img src="https://img.shields.io/badge/18%2F18-EXERCISED-16A34A?style=flat-square" alt="Linux CLI groups exercised"><br>
      <sub>All command groups exercised</sub>
    </td>
    <td align="center" width="25%">
      <strong>🪟 Windows CLI</strong><br>
      <img src="https://img.shields.io/badge/8%2F18-PARTIAL-F59E0B?style=flat-square" alt="Windows CLI groups partially verified"><br>
      <sub>User-provided manual evidence</sub>
    </td>
    <td align="center" width="25%">
      <strong>🍎 Platform CI</strong><br>
      <img src="https://img.shields.io/badge/4%2F4-PASS-16A34A?style=flat-square" alt="All four target build jobs passed"><br>
      <sub>Linux, Windows, macOS x64 and ARM64</sub>
    </td>
  </tr>
  <tr>
    <td align="center">
      <strong>📈 Line Coverage</strong><br>
      <img src="https://img.shields.io/badge/78.36%25-10109%2F12900-16A34A?style=flat-square" alt="Line coverage 78.36% on main merge commit">
    </td>
    <td align="center">
      <strong>🌿 Branch Coverage</strong><br>
      <img src="https://img.shields.io/badge/65.59%25-2655%2F4048-0D9488?style=flat-square" alt="Branch coverage 65.59% on main merge commit">
    </td>
    <td align="center">
      <strong>🗺️ Source Maps</strong><br>
      <img src="https://img.shields.io/badge/UTF16_MULTI_SOURCE-VERIFIED-0D9488?style=flat-square" alt="UTF-16 columns and multi-source mappings independently verified">
    </td>
    <td align="center">
      <strong>📦 Public Releases</strong><br>
      <img src="https://img.shields.io/badge/0-PUBLISHED-EF4444?style=flat-square" alt="No public releases">
    </td>
  </tr>
</table>

**Overall assessment:** 🔄 `IN PROGRESS` · 🔴 `NOT PRODUCTION READY`

> [!TIP]
> Use the summary above for a quick overview and the detailed sections below for exact test scope, artifact provenance, command-level results, limitations, and acceptance criteria.

---


### 🗃️ Historical Platform Validation (PR #7)

| Platform / target | Exact-head build evidence | Runtime evidence on this commit | Status |
| --- | --- | --- | --- |
| Linux x64 GNU, `x86_64-unknown-linux-gnu` | [CI run 50411517890](https://github.com/vass-css/vass/actions/runs/50411517890) | Linux workspace tests, Source Map consumer, browser, embedded, and editor integration jobs PASS | **BUILD VERIFIED** |
| Linux x64 musl, `x86_64-unknown-linux-musl` | Same exact-head CI run | Release-target build PASS; minimum-glibc/runtime ABI matrix not tested | **BUILD VERIFIED; RUNTIME PARTIAL** |
| Windows x64, `x86_64-pc-windows-msvc` | Same exact-head CI run | Windows native workspace tests and CLI smoke test PASS | **BUILD + NATIVE TEST VERIFIED** |
| macOS x64, `x86_64-apple-darwin` | Same exact-head CI run | macOS native workspace tests and CLI smoke test PASS | **BUILD + NATIVE TEST VERIFIED** |
| macOS ARM64, `aarch64-apple-darwin` | Same exact-head CI run | Cross-target release build PASS; architecture-specific runtime on a physical ARM64 device not separately asserted | **BUILD VERIFIED** |

These are build and test results for PR #7 commit `24657ee...`; they are not proof that published release archives have been installed and tested on every target.

### 🧩 Implementation Status & Evidence

| Feature | Implementation and test evidence | Windows | Linux | Status / remaining work |
| --- | --- | --- | --- | --- |
| `.vass` / `.vcss` parsing, evaluation, CSS output | [Parser](crates/vass-parser/src/), [evaluator](crates/vass-evaluator/src/), [transpiler](crates/vass-transpiler/src/); [language fixtures](tests/vass/) and [integration tests](tests/integration/) | PASS for tested syntax and compilation | PASS for both syntaxes, expanded/compressed/minified output, stdout/file output, empty and Unicode input | Implemented; these results do not establish full Sass compatibility |
| Compile, build, check, lint, formatting, statistics | [CLI commands](bins/vass/src/commands/); [CLI tests](bins/vass/tests/) and [CLI fixtures](tests/cli/) | Compile, build, check, and stats PASS; other commands unverified | Functional probes PASS, including invalid-input diagnostics and formatter idempotency | Implemented and exercised on Linux; Windows coverage remains partial |
| Watch mode | [Watch command](bins/vass/src/commands/watch.rs); [watch tests](tests/watch/) | Initial compile plus 3 successful recompilations | Initial compile, 2 source changes, updated output, clean SIGINT exit | PASS for the observed scenarios; other filesystem edge cases remain unverified |
| Language server | [LSP implementation](crates/vass-lsp/src/); [server tests](crates/vass-lsp/src/server.rs) | Startup, initialize, shutdown, clean exit PASS | JSON-RPC initialize/open/change, diagnostics, completion, hover, shutdown, and exit PASS | Core protocol path verified; definition, document symbols, formatting, and full editor integration need further runtime validation |
| Project scaffolding | [Init command](bins/vass/src/commands/init.rs); CLI tests | Windows runtime not separately exercised | Both templates include a valid compile command and input/output config; tests verify existing user files are not overwritten | **PASS for tested template and overwrite behavior**; config-file consumption by the CLI is not claimed |
| Source maps | [Source-map module](crates/vass-transpiler/src/source_map.rs), source-aware CSS AST, CLI `--source-map`, [single-source consumer](scripts/verify-source-map-consumer.cjs), and [multi-source consumer](scripts/verify-multi-source-map-consumer.cjs) | Exact-head Windows x64 build PASS; source-map CLI consumer hosted on Linux | Independent `source-map-js` checks UTF-16 declaration-value columns and maps `@use`, `@forward`, `@import`, and entry selectors to four original files; empty-entry maps retain source content | **PASS for tested scope:** UTF-16 generated/original columns, multi-source source identity, embedded contents, and empty source maps; untested Sass parity cases remain outside claim |
| REPL and plugin scope | [REPL](bins/vass/src/commands/repl.rs) plus subprocess tests in [repl_runner.rs](bins/vass/tests/repl_runner.rs) | Native build verified | Braced/indented input, retained variables, reset, help, prelude file, and recovery after a parse error are tested | **REPL IMPLEMENTED for tested flows**; plugin runtime is intentionally excluded from VASS 1.x and no plugin CLI is exposed |
| WASM, embedded, and editor integrations | [WASM crate](crates/vass-wasm/src/), [embedded API](crates/vass-embedded/src/lib.rs), and [VS Code extension](editors/vscode/) | Windows/macOS native tests and all five release-target builds PASS | Headless Chrome WASM, VS Code extension-host, and embedded consumer E2E pass in CI run 50411517890 | **PASS for tested scope:** embedded in-process string/file compilation and relative imports are covered by 3 unit + 5 consumer tests; third-party applications remain unverified |
| Performance benchmarks | [Repeated benchmark harness](bench/benches/compiler.rs), [regression checker](bench/scripts/check-regression.cjs), and [25% gate workflow](.github/workflows/benchmark.yml) | Not applicable | [Benchmark run 50411517846](https://github.com/vass-css/vass/actions/runs/50411517846) compares 9-sample medians against the PR base on the same runner | **PASS:** parser -1.5%, evaluate/render +2.9%, full pipeline +3.1%; all below the 25% regression budget |

### ⌨️ Linux CLI Verification Matrix

The command-level results in this table are historical Linux artifact evidence for commit `502ad32`, not the current PR-head executable. Current PR-head build and runtime evidence is summarized above and linked to CI run `50400319346`. “Out of scope” is a product-scope decision, not an implemented feature.

| CLI command | Ubuntu official artifact | Windows manual evidence |
| --- | --- | --- |
| `compile` | PASS: both syntaxes, output styles, minify, stdout/file, invalid input | PASS: normal, compressed, and minified output |
| `run` | PASS: output matched `compile` | ⚪ Unverified |
| `build` | PASS: nested and multiple inputs, duplicate basenames, overwrite, partial failure | ✅ PASS |
| `check` | PASS: valid/invalid input, recursive scan, parse-only, diagnostics | ✅ PASS |
| `lint` | PASS: alias behavior | ⚪ Unverified |
| `fmt` | PASS: print, check, write, idempotency, compile formatted output | ⚪ Unverified |
| `exec` | PASS: inline source, built-in math, invalid input | ⚪ Unverified |
| `explain` | ✅ PASS | ⚪ Unverified |
| `list` | PASS: modules and functions | ⚪ Unverified |
| `stats` | ✅ PASS | PASS |
| `watch` | PASS: initial build, changes, output updates, shutdown | PASS: initial build and 3 recompilations |
| `lsp` | PASS: tested JSON-RPC lifecycle, diagnostics, completion, and hover | PASS: startup, initialize, shutdown, clean exit |
| `init` | PASS: both templates generated and built; see scaffold defect above | ⚪ Unverified |
| `repl` | Historical artifact predates the remediation; PR #7 now tests braced/indented sessions, prelude, reset, help, persistent variables, and error recovery | **Implemented for tested flows** |
| `plugin` | Not exposed by the CLI; plugin execution is intentionally outside VASS 1.x scope | **OUT OF SCOPE** |
| `doctor` | ✅ PASS | PASS |
| `completions` | PASS: Bash, Elvish, Fish, PowerShell, and Zsh | ⚪ Unverified |
| `version` | PASS: version, platform, and release profile | ✅ PASS |

Global `--help` also passed on both reported builds. The standalone `vass-lsp-server --version` passed on Linux and Windows.

### ✅ Completed Validation Checklist

- [x] Linux workflow artifact provenance matched to the audited commit
- [x] Downloaded archive SHA-256 matched the GitHub API checksum
- [x] ZIP integrity, x86-64 ELF architecture, and dynamic dependencies checked
- [x] Linux version, help, doctor, and standalone LSP version tested
- [x] Linux functional CLI suite exercised all 18 command groups (55 cases)
- [x] Linux compile, build, check, formatting, watch, and LSP behaviors exercised
- [x] Windows basic compilation, compressed/minified output, check, build, stats, watch, and LSP lifecycle reported passing by the user
- [x] CI Check, Test, Documentation, both coverage jobs, Linux build, and Windows build passed in run [50363106073](https://github.com/vass-css/vass/actions/runs/50363106073)
- [x] Independently verify the Windows x64 executable's commit, downloaded SHA-256, version, and compile smoke test (PR #14 CI run 50635381471)
- [x] Build Linux x64, Windows x64, macOS x64, and macOS ARM64 on the PR head (CI run 50400319346)
- [x] Run browser WASM, VS Code extension-host, and independent Source Map consumer tests
- [x] Run full workspace tests, docs, Security Audit, and both coverage jobs on the same PR head
- [x] Fix project-init compile command/config template and protect existing files from overwrite
- [x] Add repeated median measurements and a same-runner 25% base-versus-candidate benchmark regression gate
- [x] Execute the Linux musl binary inside Alpine 3.23 and execute the GNU binary on Ubuntu 22.04 / glibc 2.35 (PR #14 CI run 50635381471)
- [x] Verify the tested runtime matrix: Linux GNU/musl and glibc 2.35, Windows and macOS native tests, Neovim built-in LSP, VS Code extension-host, WASM browser, Embedded, and independent Source Map consumer (PR #14 CI run 50635381471). Other untested editors and platform combinations remain unverified.
- [x] Implement UTF-16 column mappings and multi-source mappings for file-backed `@use`, `@forward`, and `@import`; verify with an independent `source-map-js` consumer
- [ ] Publish and install real npm/GitHub release artifacts; verify checksums and provenance

### 📈 Verification Progress

These are separate measures with explicit denominators; none is an overall project-completion score.

```text
VALIDATION
Official Linux artifact criteria     [██████████] 10/10 = 100%
Linux CLI command groups exercised    [██████████] 18/18 = 100%
Windows CLI command groups exercised [████████░░░░░░░░░░]  8/18 = 44%
CI release-target build jobs successful [█████] 5/5 = 100% (main merge commit 9924007)
WASM browser runtime                  PASS
VS Code extension-host runtime        PASS
Independent Source Map consumer       PASS

TEST COVERAGE (post-merge main commit 131211c; CI run 50636805484)
Stable line coverage                  10,341/13,153 = 78.62% (required 78%)
Nightly branch coverage               2,714/4,128   = 65.75% (required 59%)

FEATURE ACCEPTANCE
Source maps                           PASS for tested UTF-16 columns, multi-source `@use`/`@forward`/`@import`, and empty-source mapping
```

The 10 Linux artifact criteria and 55 functional CLI cases above are historical evidence for commit `502ad32`. Both requested implementation PRs are now merged: PR #13 at `9924007`, followed by PR #14 at current `main` commit `131211cf08b9c3d9bfc661ea88a15c0ed12d7d1d`. Post-merge main CI [50636805484](https://github.com/vass-css/vass/actions/runs/50636805484) passed 22/22 jobs, including full workspace tests, AST span regression tests, native Windows/macOS tests, Linux musl and glibc 2.35 runtime, independent Windows binary verification, Neovim and VS Code LSP, WASM browser, Embedded, independent Source Map consumer, five release-target build jobs, and both coverage gates. Post-merge Security Audit [50636805511](https://github.com/vass-css/vass/actions/runs/50636805511) and Documentation [50636805525](https://github.com/vass-css/vass/actions/runs/50636805525) also passed. The eight-target packaging and installer smoke matrix passed in [run 50635381388](https://github.com/vass-css/vass/actions/runs/50635381388). Public release publication and post-publication install verification remain outstanding.

Line and branch coverage are separate measures, as described in the [coverage policy](docs/coverage-policy.md). They do not measure feature completeness. No aggregate roadmap percentage is reported because the project has no single, weighted set of completion criteria.

### ⚙️ Dependency & Performance Status

- `Cargo.lock` is present and the merged main CI built/tested with `--locked`. PR #13's [Security Audit run 50616443045](https://github.com/vass-css/vass/actions/runs/50616443045) passed; the main-branch post-merge [Security Audit run 50630235886](https://github.com/vass-css/vass/actions/runs/50630235886) also passed.
- The custom `vass-bench` harness runs 9 samples of 20,000 iterations after warm-up. PR #13's [Benchmark Regression run 50616442818](https://github.com/vass-css/vass/actions/runs/50616442818) compares base and candidate medians on the same hosted runner and enforces a 25% regression limit. This is a same-runner regression guard, not a cross-machine performance guarantee.

### 🚦 CI & Artifact Provenance

Current main commit [131211c](https://github.com/vass-css/vass/commit/131211cf08b9c3d9bfc661ea88a15c0ed12d7d1d) passed 22/22 jobs in post-merge [CI run 50636805484](https://github.com/vass-css/vass/actions/runs/50636805484). Post-merge Security Audit and Documentation passed in runs [50636805511](https://github.com/vass-css/vass/actions/runs/50636805511) and [50636805525](https://github.com/vass-css/vass/actions/runs/50636805525). The PR #14 release packaging matrix [50635381388](https://github.com/vass-css/vass/actions/runs/50635381388) validated and built/tested all eight target packages. Public release and npm publication remain tag/credential-gated owner actions; no public artifacts have been released.

| Linux artifact property | Verified value |
| --- | --- |
| Artifact | `vass-x86_64-unknown-linux-gnu` (GitHub Actions artifact, not a GitHub Release asset) |
| Artifact ID / size | `17256276788` / 1,795,068 bytes |
| Target / profile | `x86_64-unknown-linux-gnu` / Release |
| Runtime environment | Ubuntu 24.04.5 LTS, x86_64 |
| Archive SHA-256 | `761281c893d2b21826ec74da09962491015aa3eb4d59101aa86589f4f434a93b` |
| `vass` SHA-256 | `a964c9872abdead8e0ee2a42af83372a1e625cdc61e7043b714dbedf46c75bb1` |
| `vass-lsp-server` SHA-256 | `79a484643f98734b20cd6e0cf01326ce20d1c597ac278a290fc041d72beba2df` |

The archive passed `unzip -t`; its independently downloaded SHA-256 matched the GitHub API checksum. Both binaries are dynamically linked x86-64 ELF executables; `libgcc_s.so.1`, `libm.so.6`, and `libc.so.6` resolved on the recorded Ubuntu host. This evidence does not establish musl support, minimum glibc, or compatibility with every Linux distribution. The repository has no published GitHub Release assets.

### 🗺️ Confirmed Limitations & Development Roadmap

| Priority | Work | Current evidence / acceptance |
| --- | --- | --- |
| P0 — baseline reliability | Keep generated project templates safe and explicit about currently supported options | Init tests verify executable compile commands and do not overwrite existing user-owned files; CLI config-file loading is not claimed |
| P0 — platform evidence | Maintain repeatable release-target build and native test coverage | PR #14 head passes Linux musl/Alpine, glibc 2.35, Windows/macOS native tests, and independent Windows binary verification; untested OS versions and hardware remain unverified |
| P1 — source maps | Preserve source origins and precise locations through tested file-backed module compilation | UTF-16 columns, multi-source `@use`/`@forward`/`@import`, source contents and empty-map handling PASS; full Sass/Dart Sass parity and untested transformations remain unclaimed |
| P2 — LSP/editor | Expand end-to-end coverage across editors and platform/workspace combinations | VS Code extension-host and Neovim built-in LSP client both pass tested runtime checks; other editors and client configurations remain unverified |
| P3 — cross-platform reliability | Extend beyond the verified CI matrix | Current PR head covers tested Windows/Linux/macOS native, musl, and glibc runtime cases; additional OS releases, filesystems, architectures, and hardware need separate evidence |
| P4 — release readiness | Publish and verify release/package artifacts, checksums, and provenance | Benchmark regression control now passes; no public GitHub Release or npm publication is available for this PR head |

<details>
<summary>Source-map implementation acceptance criteria (22)</summary>

- [x] Source location tracking (source-file identity, original line, and tested UTF-16 columns)
- [x] AST source spans for statements, nested statements, complete expression productions, interpolations, parenthesized and bracketed expressions (UTF-8 source ranges; `.vass` and `.vcss`)
- [x] Source Map v3 JSON structure
- [x] Base64 VLQ mappings
- [x] Correct generated-to-original mapping for tested selectors and declaration-value positions
- [x] `.vcss` support
- [x] `.vass` support
- [x] Expanded CSS output support
- [x] Compressed CSS mapping unit-test support
- [x] Minified CSS support (compressed-output end-to-end source-map test)
- [x] Correct `sourceMappingURL` (compiled sidecar integration test)
- [x] Relative source path handling for the tested multi-file fixture
- [x] UTF-16 generated/original column indexing
- [x] Bengali and Unicode source content (independent consumer fixture)
- [x] Windows path compatibility (Windows native workspace test matrix)
- [x] Directory Build integration (nested-entry source-map test)
- [x] Watch Mode integration (watch source-map sidecar test)
- [x] Safe output handling (paired CSS/map rollback and non-file target tests)
- [x] Independent `source-map-js` consumer validation
- [x] Source Map unit and integration tests
- [x] Cross-platform regression tests (Linux, Windows, and macOS native CI)
- [x] Source Map usage and limitations documented

</details>

### 🔍 Evidence & Reproducibility

- The [CI workflow](.github/workflows/ci.yml) and [run 50363106073](https://github.com/vass-css/vass/actions/runs/50363106073) establish the hosted job outcomes; the [release workflow](.github/workflows/release.yml) defines packaging but does not indicate a published release.
- The [CLI source](bins/vass/src/commands/), [LSP source](crates/vass-lsp/src/), [transpiler source](crates/vass-transpiler/src/), [CLI tests](bins/vass/tests/), and [test fixtures](tests/) show the implementation and repository test coverage. They do not replace runtime evidence.
- Linux artifact hashes and runtime observations above refer to the downloaded artifact for the stated workflow run. Windows observations are explicitly user-provided; the tested executable's provenance was not confirmed.
- Repository test organization and repeatable commands are documented in the [testing strategy](docs/testing-strategy.md). Run `./scripts/verify.sh` to repeat the Rust formatting, Clippy, workspace-check, and test gates locally.

### 🎯 Why VASS?

- ✍️ **Choose your syntax** — write indented `.vass` or braced `.vcss` files.
- 🧩 **Organize styles** — use variables, nesting, mixins, functions, modules, and control flow.
- 🎨 **Work with modern colors** — use CSS Color 4 color spaces and functions.
- ⚡ **Build from the command line** — compile files, build directories, check source, format, and watch for changes.
- 💡 **Use editor tooling** — connect through the Language Server Protocol and the VS Code extension.
- 🦀 **Explore a Rust workspace** — reuse dedicated crates and inspect the compilation pipeline.

VASS takes inspiration from Sass-like authoring workflows, but it has its own syntax and behavior. Review the [migration guide](docs/src/migrating.md) before moving an existing Sass project.

## ✨ Features

### 🧩 Language features
- Variables and nested selectors
- Mixins and functions
- Conditional directives and loops
- Module directives such as `@use` and `@forward`
- Selector extension with `@extend`
- Indented `.vass` and braced `.vcss` syntaxes

### 🎨 Modern CSS color support
The project includes support for modern CSS color spaces and functions, including:
- `lab()` and `lch()`
- `oklab()` and `oklch()`
- `hwb()`
- Wide-gamut `color()`
- Color expressions such as `color-mix()`

### ⚡ CLI and workflow
- Compile a single stylesheet
- Build entry stylesheets from a directory tree
- Check source files for errors
- Format source files and check formatting
- Watch files and recompile after changes
- Inspect diagnostic explanations and compilation statistics
- Start the language server
- Generate shell completions

### 🛠️ Editor and integration tooling
- Language Server Protocol implementation
- VS Code syntax highlighting and snippets
- IntelliSense, diagnostics, hover, and navigation support
- Rust embedded integration crate
- WebAssembly crate and bindings

The exact supported behavior is tied to the current source revision. See the [architecture guide](docs/architecture.md) and [production-readiness report](docs/development/production-readiness.md).

## 🚀 Quick Start

### 1. Prerequisites

| Requirement | Version / detail |
| --- | --- |
| Rust | **1.99 or newer** (declared workspace MSRV) |
| Rust components | `rustfmt` and `clippy` |
| Git | Required to clone the repository |

The repository's [`rust-toolchain.toml`](rust-toolchain.toml) selects the stable Rust channel and the required components.

### 2. Clone the repository

```bash
git clone https://github.com/vass-css/vass.git
cd vass
```

### 3. Build the CLI

```bash
cargo build --release --locked -p vass
```

The executable is created at:

| Operating system | Executable path |
| --- | --- |
| Linux / macOS | `target/release/vass` |
| Windows | `target\release\vass.exe` |

Verify the executable:

**Linux / macOS**
```bash
./target/release/vass --version
./target/release/vass --help
```

**Windows Command Prompt**
```cmd
target\release\vass.exe --version
target\release\vass.exe --help
```

> [!TIP]
> VASS does not currently publish a crates.io package, npm package, or GitHub Release. Building the CLI from this repository is the available way to try it.

## 🧩 Language at a Glance

### ✍️ Indented syntax — `.vass`

Create `main.vass`:

```vass
$brand: oklch(65% 0.18 255)
$space: 1rem

.card
  padding: $space
  color: white
  background: $brand

  &:hover
    background: color-mix(in oklch, $brand, black 12%)
```

Compile it:

```bash
vass compile main.vass --output main.css
```

### 🧱 Braced syntax — `.vcss`

Create `main.vcss`:

```scss
$brand: oklch(65% 0.18 255);
$space: 1rem;

.card {
  padding: $space;
  color: white;
  background: $brand;

  &:hover {
    background: color-mix(in oklch, $brand, black 12%);
  }
}
```

Compile it with the same command:

```bash
vass compile main.vcss --output main.css
```

### 🧠 Language concepts

| Concept | Example |
| --- | --- |
| Variables | `$primary: oklch(65% 0.18 255)` |
| Nesting | `&:hover` inside a selector |
| Mixins | `@mixin` and `@include` |
| Functions | `@function` and `@return` |
| Conditions | `@if`, `@else if`, `@else` |
| Loops | `@for`, `@each`, `@while` |
| Modules | `@use` and `@forward` |
| Extension | `@extend` |

This is a feature overview, not a claim of full Sass compatibility. Consult the [migration guide](docs/src/migrating.md) for syntax differences and migration notes.

## ⌨️ CLI Toolbox

The `vass` executable exposes the following command groups:

| Command | Purpose | Example |
| --- | --- | --- |
| `compile` | Compile one source file to CSS | `vass compile main.vass --output main.css` |
| `run` | Alias for `compile` | `vass run main.vass` |
| `build` | Build entry stylesheets in a directory | `vass build src/ --out-dir dist/` |
| `check` | Check files for errors without writing CSS | `vass check src/` |
| `lint` | Alias of the check command | `vass lint main.vass` |
| `fmt` | Format VASS source files | `vass fmt --write main.vass` |
| `exec` | Evaluate inline VASS code | `vass exec --help` |
| `explain` | Explain a diagnostic code | `vass explain E0001` |
| `list` | List built-in modules and members | `vass list --help` |
| `stats` | Print compilation statistics | `vass stats main.vass` |
| `watch` | Watch a file and recompile changes | `vass watch main.vass --output main.css` |
| `lsp` | Start the language server over stdio | `vass lsp --stdio` |
| `init` | Initialize a new project | `vass init --help` |
| `repl` | Start an interactive stylesheet session | `vass repl` |

| `doctor` | Diagnose the VASS installation | `vass doctor` |
| `completions` | Generate shell completions | `vass completions --help` |
| `version` | Print detailed version information | `vass version` |

### 🎛️ Common compiler options

```bash
# Compile to a CSS file
vass compile main.vass --output dist/main.css

# Print CSS to standard output
vass compile main.vass

# Compile with compressed output
vass compile main.vass --minify

# Select an output style
vass compile main.vass --style expanded
vass compile main.vass --style compressed

# Generate a Source Map v3 sidecar (UTF-16 columns and multi-source file mappings)
vass compile main.vass --output dist/main.css --source-map

# Build entry stylesheets into a directory
vass build src/ --out-dir dist/

# Check source without writing CSS
vass check src/

# Check formatting without changing files
vass fmt --check main.vass components.vcss

# Format files in place
vass fmt --write main.vass components.vcss

# Watch and recompile a stylesheet
vass watch main.vass --output dist/main.css
```

Run `vass --help` or `vass <command> --help` to see the options supported by your build.

> [!WARNING]
> **Source maps:** `--source-map` writes a Source Map v3 sidecar next to the CSS output with UTF-16 generated/original columns and source-aware mappings for tested file-backed modules. An independent consumer verifies a four-source `@use`/`@forward`/`@import` fixture. Full Sass source-map parity is not claimed. The interactive `repl` is available; plugin execution is intentionally outside VASS 1.x scope.

## 🖥️ Editor Experience

### Visual Studio Code

VASS includes a VS Code language-support extension in [`editors/vscode/`](editors/vscode/).

| Capability | Description |
| --- | --- |
| 📄 File support | Registers `.vass` and `.vcss` languages |
| 🎨 Syntax highlighting | Dedicated TextMate grammars for both syntaxes |
| 🧩 Snippets | Syntax-aware snippets for indented and braced files |
| 💡 IntelliSense | Language and CSS completions |
| 🩺 Diagnostics | Errors and warnings in the Problems panel |
| 💬 Hover | Contextual documentation |
| 🧭 Navigation | Go to definition and outline symbols |
| 🪄 Formatting | Document formatting through the language server |
| ⚙️ Settings | Server path, arguments, and trace level |

The extension starts the language server using `vass lsp --stdio`. Build the CLI first, then make the executable available on your `PATH` or set `vass.server.path` to its full path.

| Setting | Purpose |
| --- | --- |
| `vass.server.path` | Path to `vass` or `vass.exe` |
| `vass.server.args` | Server arguments; default is `["lsp", "--stdio"]` |
| `vass.trace.server` | LSP trace level: `off`, `messages`, or `verbose` |

See the [VS Code extension README](editors/vscode/README.md) for detailed extension behavior.

> [!NOTE]
> CI run 50400319346 launched the real VASS language server inside a VS Code extension host and verified extension activation, language registration, diagnostics, and document formatting. This is a focused runtime suite, not complete verification of every editor capability.

### 🔌 Other editors

Any editor with an LSP client may be able to connect through standard input/output:

```bash
vass lsp --stdio
```

Client setup varies by editor. The current server transport is stdio.

## 🏗️ Architecture

VASS is organized as a **15-member Cargo workspace**. Source passes through the parser, evaluator, and transpiler, while the CLI and integration crates expose functionality to different consumers.

```mermaid
flowchart TD
    A[".vass / .vcss source"] --> B["vass-parser"]
    B --> C["vass-evaluator"]
    C --> D["vass-transpiler"]
    D --> E["CSS output"]
    C --> F["vass-io"]
    F --> G["CLI: vass"]
    C --> H["vass-lsp"]
    C --> I["vass-embedded"]
    C --> J["vass-wasm"]
    H --> K["Editors / LSP clients"]
```

### 🧱 Workspace components

| Component | Responsibility |
| --- | --- |
| `vass-core` | Shared syntax trees, values, diagnostics, and common types |
| `vass-parser` | Lexing, syntax detection, and parsing |
| `vass-evaluator` | Evaluation, values, modules, and built-ins |
| `vass-transpiler` | CSS serialization and output generation |
| `vass-io` | File loading and compilation orchestration |
| `vass-linter` | Stylesheet linting library |
| `vass-fmt` | Source formatting library |
| `vass-lsp` | Language Server Protocol implementation |
| `vass-embedded` | Embedded Rust integration layer |
| `vass-wasm` | WebAssembly interface |
| `vass-plugins` | Reserved internal prototype; not exposed by the CLI or supported in VASS 1.x |
| `vass` | Main command-line application |
| `vass-lsp-server` | Standalone language-server executable |
| `bench` | Custom parser and compiler-pipeline timing harness |
| `xtask` | Repository maintenance tasks |

### 🔄 Compilation pipeline

1. **Parse** — detect the source syntax and build syntax structures.
2. **Evaluate** — resolve values, expressions, modules, and language constructs.
3. **Transpile** — serialize the evaluated stylesheet into CSS.
4. **Expose** — make functionality available through the CLI, LSP, embedded, or WASM layer.

Read the [architecture overview](docs/architecture.md), [codebase map](docs/architecture/codebase-map.md), and [crate dependency guide](docs/architecture/crate-dependencies.md).

## 🧪 Testing & Quality

The project uses Cargo workspace tooling for formatting, static analysis, compilation checks, and tests.

### ✅ Full local verification

Run from the repository root:

```bash
./scripts/verify.sh
```

The verification script runs the core quality gates:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo check --workspace --all-targets --locked
cargo test --workspace --locked
```

### 🎯 Focused development checks

```bash
# Check selected packages
./scripts/dev-check.sh parser
./scripts/dev-check.sh evaluator
./scripts/dev-check.sh cli

# Run all workspace tests
cargo test --workspace --locked

# Run tests for one crate
cargo test -p vass-parser --locked

# Stable line coverage
./scripts/coverage-line.sh

# Nightly branch coverage
./scripts/coverage-branch.sh
```

Line and branch coverage are measured separately and must not be combined into one percentage. Read the [testing strategy](docs/testing-strategy.md) and [coverage policy](docs/coverage-policy.md).

### 🌍 Continuous Integration

The configured CI workflow includes checking, tests, documentation builds, coverage jobs, and release-target builds.

| Target | Runner |
| --- | --- |
| Linux x86_64 | Ubuntu |
| Windows x86_64 (MSVC) | Windows |
| macOS x86_64 | macOS |
| macOS ARM64 | macOS |

Explore the [CI workflow](.github/workflows/ci.yml) and [release workflow](.github/workflows/release.yml). A configured release workflow is not proof that a release has been published; check the [current release list](https://github.com/vass-css/vass/releases) and the [readiness assessment](docs/development/production-readiness.md).

## 📚 Documentation

| Guide | What you will find |
| --- | --- |
| 🚀 [Getting started](docs/src/getting-started.md) | Build the CLI and compile your first stylesheet |
| 🔁 [Migration guide](docs/src/migrating.md) | Syntax differences and migration considerations |
| 🏛️ [Architecture](docs/architecture.md) | How source becomes CSS |
| 🗺️ [Codebase map](docs/architecture/codebase-map.md) | Workspace crates and directory layout |
| 🔗 [Crate dependencies](docs/architecture/crate-dependencies.md) | Internal package boundaries |
| 🧰 [Development setup](docs/development/development-setup.md) | Configure a local development environment |
| ⚡ [Build performance](docs/development/build-performance.md) | Measured Rust build timings |
| 🧪 [Testing strategy](docs/testing-strategy.md) | Test organization and commands |
| 📊 [Coverage policy](docs/coverage-policy.md) | Line and branch coverage policy |
| 📏 [Quality standards](docs/quality-standards.md) | Formatting, Clippy, checks, and tests |
| 🚦 [Production readiness](docs/development/production-readiness.md) | Verification evidence and remaining blockers |

## 🗂️ Repository Structure

```text
vass/
├── .github/workflows/       # CI, docs, release, security, benchmarks
├── bench/                   # Timed parser and compiler-pipeline benchmarks
├── bins/
│   ├── vass/                # Main CLI
│   └── vass-lsp-server/     # Standalone LSP server
├── crates/                  # Language and integration crates
├── docs/                    # User and engineering documentation
├── editors/vscode/          # VS Code language-support extension
├── examples/                # Example stylesheets
├── packaging/               # Packaging and distribution support
├── scripts/                 # Development, verification, coverage
├── tests/                   # Fixtures and integration tests
├── tools/xtask/             # Repository maintenance tasks
├── Cargo.toml               # Workspace configuration
├── Cargo.lock
├── rust-toolchain.toml
└── README.md
```

## 🤝 Contributing

Contributions, bug reports, documentation fixes, and carefully scoped feature proposals are welcome! 💜

1. Read the [contribution guide](CONTRIBUTING.md).
2. Review [AGENTS.md](AGENTS.md) for workspace and toolchain conventions.
3. Open an [issue](https://github.com/vass-css/vass/issues) to discuss a bug or proposal.
4. Add or update tests when changing behavior.
5. Run `./scripts/verify.sh` before submitting a pull request.

Please preserve the declared MSRV, avoid unnecessary dependencies, and do not weaken existing tests or quality gates.

### Community & project policies
- 🐛 [Report a bug / request a feature](https://github.com/vass-css/vass/issues)
- 💬 [GitHub Discussions](https://github.com/vass-css/vass/discussions)
- 🧑‍💻 [Contributing guide](CONTRIBUTING.md)
- 🤝 [Code of Conduct](CODE_OF_CONDUCT.md)
- 🔐 [Security policy](SECURITY.md)

## 🔐 Security

Follow [SECURITY.md](SECURITY.md) to report a potential vulnerability. Avoid posting sensitive vulnerability details in public issues.

## 📄 License

VASS is licensed under the **Apache License 2.0**. See [LICENSE](LICENSE) for the complete license text.

---

<div align="center">
  <h3>💜 Write less repetitive CSS. Build with VASS.</h3>
  <p>
    <a href="https://github.com/vass-css/vass/stargazers">⭐ Star the project</a>
    &nbsp;·&nbsp;
    <a href="https://github.com/vass-css/vass/issues">🐛 Report an issue</a>
    &nbsp;·&nbsp;
    <a href="CONTRIBUTING.md">🤝 Contribute</a>
  </p>
  <img src="https://capsule-render.vercel.app/api?type=waving&color=0:EC4899,50:6366F1,100:06B6D4&height=100&section=footer&animation=twinkling" width="100%" alt="Animated VASS footer">
</div>
