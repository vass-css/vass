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
> **VASS is under active development and is not production-ready yet.** It is not a drop-in replacement for Sass. Source maps are generated as Source Map v3 sidecars with line-level mappings, and an interactive REPL is implemented. Plugin execution is intentionally outside the supported VASS 1.x scope. There are currently no published crates.io/npm packages or GitHub Releases. Build the CLI from source and read the [production-readiness report](docs/development/production-readiness.md) before adopting VASS in a production workflow.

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
  <img src="https://img.shields.io/badge/LAST_AUDIT-2026--12--18-64748B?style=for-the-badge" alt="Last audited December 18, 2026">
</p>

<p align="center">
  <strong>Evidence-driven development · Transparent verification · No unsupported completion claims</strong>
</p>

> [!IMPORTANT]
> **VASS is actively developed but is NOT production-ready.** This dashboard summarizes the audit of revision [`502ad32`](https://github.com/vass-css/vass/commit/502ad32e49e3803de4f22e40ea2af4c80bfd6d5d). The detailed evidence below is tied to that audited revision, not automatically to later commits. Implementation and verification are tracked separately.
>
> A command appearing in help, source code, or a test does not by itself prove the feature works. Work in an unmerged pull request is not counted as completed on `main`.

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
      <img src="https://img.shields.io/badge/2%2F4-PARTIAL-F59E0B?style=flat-square" alt="Two of four target build jobs passed"><br>
      <sub>Two macOS jobs cancelled</sub>
    </td>
  </tr>
  <tr>
    <td align="center">
      <strong>📈 Line Coverage</strong><br>
      <img src="https://img.shields.io/badge/78.11%25-9344%2F11963-16A34A?style=flat-square" alt="Line coverage 78.11%">
    </td>
    <td align="center">
      <strong>🌿 Branch Coverage</strong><br>
      <img src="https://img.shields.io/badge/59.19%25-2261%2F3820-0D9488?style=flat-square" alt="Branch coverage 59.19%">
    </td>
    <td align="center">
      <strong>🗺️ Source Maps</strong><br>
      <img src="https://img.shields.io/badge/0%2F22-NOT_IMPLEMENTED-EF4444?style=flat-square" alt="Source map requirements not implemented">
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


### 🖥️ Platform Validation

| Platform / target | Artifact and evidence | Smoke tests | Functional tests | Status |
| --- | --- | --- | --- | --- |
| Ubuntu 24.04.5 x64, `x86_64-unknown-linux-gnu` | Official workflow artifact from this revision; checksum and executable hashes verified | ✅ PASS | 55 CLI cases across all 18 command groups; 47 pass, 1 expected diagnostic, 7 explicitly unsupported, 0 unexpected failures | **VERIFIED FOR TESTED SCOPE** |
| Windows 10 Pro x64, `x86_64-pc-windows-msvc` | User-provided manual test evidence; tested executable's commit and hash were not independently verified | ✅ PASS | 8 of 18 CLI command groups exercised; compilation, build, check, stats, watch, and LSP lifecycle evidence supplied | **PARTIALLY VERIFIED** |
| macOS x64 and ARM64 | Both build jobs in the linked CI run were cancelled | ⏸️ Not run | ⚪ Unverified | **BLOCKED IN THIS RUN / UNVERIFIED** |
| Linux musl | No musl artifact or runtime evidence | ⚪ Unverified | Unverified | **UNVERIFIED** |

The Windows results below are **user-provided manual evidence**, not independent reproduction. They must not be assumed to come from the same commit as the verified Linux artifact.

### 🧩 Implementation Status & Evidence

| Feature | Implementation and test evidence | Windows | Linux | Status / remaining work |
| --- | --- | --- | --- | --- |
| `.vass` / `.vcss` parsing, evaluation, CSS output | [Parser](crates/vass-parser/src/), [evaluator](crates/vass-evaluator/src/), [transpiler](crates/vass-transpiler/src/); [language fixtures](tests/vass/) and [integration tests](tests/integration/) | PASS for tested syntax and compilation | PASS for both syntaxes, expanded/compressed/minified output, stdout/file output, empty and Unicode input | Implemented; these results do not establish full Sass compatibility |
| Compile, build, check, lint, formatting, statistics | [CLI commands](bins/vass/src/commands/); [CLI tests](bins/vass/tests/) and [CLI fixtures](tests/cli/) | Compile, build, check, and stats PASS; other commands unverified | Functional probes PASS, including invalid-input diagnostics and formatter idempotency | Implemented and exercised on Linux; Windows coverage remains partial |
| Watch mode | [Watch command](bins/vass/src/commands/watch.rs); [watch tests](tests/watch/) | Initial compile plus 3 successful recompilations | Initial compile, 2 source changes, updated output, clean SIGINT exit | PASS for the observed scenarios; other filesystem edge cases remain unverified |
| Language server | [LSP implementation](crates/vass-lsp/src/); [server tests](crates/vass-lsp/src/server.rs) | Startup, initialize, shutdown, clean exit PASS | JSON-RPC initialize/open/change, diagnostics, completion, hover, shutdown, and exit PASS | Core protocol path verified; definition, document symbols, formatting, and full editor integration need further runtime validation |
| Project scaffolding | [Init command](bins/vass/src/commands/init.rs); CLI tests | ⚪ Unverified | Both syntax templates generated and their source directories built | **Needs improvement:** printed `vass compile` omits its required input; generated `vass.toml` enables unsupported source maps, and CLI config loading is not evidenced |
| Source maps | [Source-map module](crates/vass-transpiler/src/source_map.rs) returns `None`; [compile command](bins/vass/src/commands/compile.rs) rejects `--source-map` | Not implemented in tested binary | Not implemented in official Linux artifact; command exits 1 and creates no output | ❌ **NOT IMPLEMENTED** |
| REPL and plugin management | [REPL](bins/vass/src/commands/repl.rs) and [plugin command](bins/vass/src/commands/plugin.rs) return explicit not-implemented errors | ⚪ Unverified | REPL and all four plugin actions return exit 1 | ❌ **NOT IMPLEMENTED** |
| WASM, embedded, and editor integrations | [WASM crate](crates/vass-wasm/src/), [embedded crate](crates/vass-embedded/src/), and [VS Code extension](editors/vscode/) exist | Full VS Code runtime unverified | Node/WASM smoke evidence is recorded in the [readiness report](docs/development/production-readiness.md); browser and VS Code end-to-end sessions unverified | Partial integration evidence; not release-validated |
| Performance benchmarks | [Benchmark package](bench/Cargo.toml) currently has no benchmark functions or Criterion dependency | Not applicable | The [benchmark workflow](.github/workflows/benchmark.yml) only runs `cargo bench --package vass-bench --no-run` | ❌ **INCOMPLETE:** no runtime benchmark cases or current performance baseline |

### ⌨️ Linux CLI Verification Matrix

The Linux results are from the downloaded official artifact for the audited commit, not a locally rebuilt substitute. “Not implemented” is an expected product gap, not an unexpected test failure. Windows results in this table are user-provided.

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
| `repl` | **NOT IMPLEMENTED**: explicit error, exit 1 | ⚪ Unverified |
| `plugin` | **NOT IMPLEMENTED**: list/install/remove/update each error, exit 1 | ⚪ Unverified |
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
- [ ] Independently verify the Windows executable's commit and hash
- [ ] Complete macOS x64 and ARM64 validation (the jobs above were cancelled)
- [ ] Verify musl and minimum-glibc compatibility
- [ ] Validate remaining LSP features and a real VS Code extension-host session
- [ ] Implement and independently validate source maps
- [ ] Fix and test the project-init next-step/configuration behavior
- [ ] Add timed benchmark cases and repeatable performance baselines

### 📈 Verification Progress

These are separate measures with explicit denominators; none is an overall project-completion score.

```text
VALIDATION
Official Linux artifact criteria     [██████████] 10/10 = 100%
Linux CLI command groups exercised    [██████████] 18/18 = 100%
Windows CLI command groups exercised [████████░░░░░░░░░░]  8/18 = 44%
CI platform build jobs successful     [██░░]  2/4  = 50%

TEST COVERAGE (CI run 50363106073)
Stable line coverage                  [████████░░]  9,344/11,963 = 78.11%
Nightly branch coverage               [██████░░░░]  2,261/3,820  = 59.19%

FEATURE ACCEPTANCE
Source-map requirements verified      [░░░░░░░░░░]  0/22 = 0% (NOT IMPLEMENTED)
```

The 10 Linux artifact criteria are: run/commit identity; artifact name, ID, and size; matching API/downloaded archive hashes; archive integrity; both executables present; executable hashes recorded; Ubuntu version and architecture; ELF architecture; resolved runtime dependencies; and target/profile plus runtime smoke tests. The 55 Linux functional cases had expected recorded outcomes: 47 PASS, 1 expected diagnostic, 7 explicit unsupported-feature results, and 0 unexpected failures. Thus, 55/55 means the cases were executed and classified—not that every advertised feature works. The Windows 8/18 figure counts command groups with supplied functional evidence. The 2/4 CI figure counts successful target-build jobs; the two macOS jobs were cancelled.

Line and branch coverage are separate measures, as described in the [coverage policy](docs/coverage-policy.md). They do not measure feature completeness. No aggregate roadmap percentage is reported because the project has no single, weighted set of completion criteria.

### ⚙️ Dependency & Performance Status

- `Cargo.lock` is present and the audited CI run built and tested with `--locked`. The [security workflow](.github/workflows/security.yml) runs `cargo audit` separately, but run 50363106073 did not include that workflow; no dependency-audit result for this exact revision is asserted here.
- The `vass-bench` package currently contains only a shared stylesheet input and defines no timed benchmark functions. The benchmark workflow compiles with `--no-run`, so it does not measure performance. Historical build/profile experiments are documented in [build performance](docs/development/build-performance.md), but they are not current benchmark results.

### 🚦 CI & Artifact Provenance

Workflow run [50363106073](https://github.com/vass-css/vass/actions/runs/50363106073) used commit `502ad32e49e3803de4f22e40ea2af4c80bfd6d5d`. Its Check, Test, Documentation, Stable Line Coverage, Nightly Branch Coverage, Linux x64 build, and Windows x64 build jobs succeeded. Both macOS matrix builds were **cancelled**, so the **overall workflow conclusion is failure**, not success.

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
| P0 — baseline reliability | Fix `vass init`'s invalid `vass compile` next step and generated `source-map = true`; decide whether `vass.toml` is supported and test its behavior | The generated next-step command exits 2 because `<INPUT>` is required; no CLI config reader was evidenced |
| P0 — platform evidence | Independently identify the Windows binary; rerun both macOS targets; investigate musl and minimum glibc | Current Windows evidence is user-provided; macOS jobs were cancelled; musl is untested |
| P1 — source maps | Implement the 22 acceptance criteria below, test both source syntaxes and output modes, and validate with an independent consumer | `generate()` currently returns `None`; CLI rejects the option |
| P2 — LSP/editor | Validate definition, symbols, formatting, document synchronization edge cases, and VS Code end-to-end behavior | Linux LSP protocol subset passes; Windows evidence covers lifecycle only; editor-host runtime remains unverified |
| P3 — cross-platform reliability | Add repeatable Windows/macOS/Linux tests for paths, Unicode, filesystem events, and supported libc targets | Current evidence covers one Ubuntu GNU runtime and user-provided Windows observations |
| P4 — release readiness | Complete regression testing, add timed performance baselines, publish and verify release/package artifacts, checksums, and provenance | No public GitHub Release is available; the benchmark workflow does not time workloads; configured release workflows are not proof of publication |

<details>
<summary>Source-map implementation acceptance criteria (22)</summary>

- [ ] Source location tracking
- [ ] AST source spans
- [ ] Source Map v3 / [ECMA-426](https://tc39.es/ecma426/)-compliant JSON
- [ ] Base64 VLQ mappings
- [ ] Correct generated-to-original location mapping
- [ ] `.vcss` support
- [ ] `.vass` support
- [ ] Expanded CSS support
- [ ] Compressed CSS support
- [ ] Minified CSS support
- [ ] Correct `sourceMappingURL`
- [ ] Correct source path handling
- [ ] UTF-16 column indexing
- [ ] Bengali and Unicode support
- [ ] Windows path compatibility
- [ ] Directory Build integration
- [ ] Watch Mode integration
- [ ] Safe output handling
- [ ] Independent source-map consumer validation
- [ ] Unit and integration tests
- [ ] Cross-platform regression tests
- [ ] Documentation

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

# Generate a Source Map v3 sidecar (line-level mappings)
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
> **Source maps:** `--source-map` writes a Source Map v3 sidecar next to the CSS output. Mappings are line-level because the current syntax tree does not preserve source columns. The interactive `repl` is available. Plugin execution is intentionally outside the supported VASS 1.x scope; no plugin command is exposed.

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
> The extension source and metadata are present in this repository. The current readiness report says a complete interactive VS Code runtime session has not yet been verified.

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
| `bench` | Criterion benchmarks |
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
├── bench/                   # Criterion benchmarks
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
