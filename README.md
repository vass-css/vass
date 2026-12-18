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
> **VASS is under active development and is not production-ready yet.** It is not a drop-in replacement for Sass. Source-map generation, a working interactive REPL, and plugin execution are not implemented. There are currently no published crates.io/npm packages or GitHub Releases. Build the CLI from source and read the [production-readiness report](docs/development/production-readiness.md) before adopting VASS in a production workflow.

## 🌌 What is VASS?

**VASS** is a modern CSS preprocessor written in Rust. It provides a Sass-inspired language for authoring maintainable stylesheets and compiles both supported source syntaxes into standard CSS.

| File extension | Syntax | Description |
| --- | --- | --- |
| `.vass` | Indented | Indentation-based, brace-free stylesheet syntax |
| `.vcss` | Braced | Block-based syntax using braces and semicolons |

The repository includes a command-line compiler, language-server implementation, formatter and linter crates, VS Code language support, and Rust/WASM integration crates.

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
> **Not implemented:** `--source-map` currently returns an unsupported-feature error. The interactive `repl` and plugin-management command paths are also not implemented; the presence of a command name does not mean the feature is available.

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
| `vass-plugins` | Placeholder crate; plugin execution is not implemented |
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
> **VASS is actively developed but is NOT production-ready.** This dashboard describes audited revision `502ad32` (December 18, 2026). Implementation status and verification status are tracked separately. A command appearing in help, source code, or a test does not, by itself, prove that the feature works.
>
> Work available only in an unmerged pull request is not counted as completed functionality in this audit.

### ⚡ Project Health at a Glance

<table>
  <tr>
    <td align="center" width="25%">
      <strong>🐧 Linux Artifact</strong><br>
      <img src="https://img.shields.io/badge/10%2F10-VERIFIED-16A34A?style=flat-square" alt="Linux artifact verification"><br>
      <sub>Artifact verification criteria</sub>
    </td>
    <td align="center" width="25%">
      <strong>⌨️ Linux CLI</strong><br>
      <img src="https://img.shields.io/badge/18%2F18-EXERCISED-16A34A?style=flat-square" alt="Linux CLI groups exercised"><br>
      <sub>All command groups exercised</sub>
    </td>
    <td align="center" width="25%">
      <strong>🪟 Windows CLI</strong><br>
      <img src="https://img.shields.io/badge/8%2F18-PARTIAL-F59E0B?style=flat-square" alt="Windows CLI groups with evidence"><br>
      <sub>User-provided manual evidence</sub>
    </td>
    <td align="center" width="25%">
      <strong>🍎 CI Platform Builds</strong><br>
      <img src="https://img.shields.io/badge/2%2F4-PARTIAL-F59E0B?style=flat-square" alt="Two of four platform builds passed"><br>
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
      <strong>🗺️ Source Map</strong><br>
      <img src="https://img.shields.io/badge/0%2F22-NOT_IMPLEMENTED-EF4444?style=flat-square" alt="Source map acceptance not implemented">
    </td>
    <td align="center">
      <strong>📦 Public Releases</strong><br>
      <img src="https://img.shields.io/badge/0-PUBLISHED-EF4444?style=flat-square" alt="No public release published">
    </td>
  </tr>
</table>

**Overall assessment:** 🔄 `IN PROGRESS` · 🔴 `NOT PRODUCTION READY`

---

### 🖥️ Platform Verification

Platform results apply only to the exact artifact, executable, and test scenarios identified below.

| Platform | Artifact & Evidence | Smoke Tests | Functional Tests | Assessment |
|---|---|---|---|---|
| 🐧 **Ubuntu 24.04.5 x64** | Official workflow artifact from audited revision; archive and executable hashes verified | ✅ PASS | 55 cases across 18 CLI groups: 47 pass, 1 expected diagnostic, 7 explicitly unsupported, 0 unexpected failures | 🟢 **Verified for tested scope** |
| 🪟 **Windows 10 Pro x64** | User-provided manual evidence; executable commit and hash not independently verified | ✅ PASS | 8 of 18 CLI command groups exercised | 🟡 **Partially verified** |
| 🍎 **macOS x64** | CI build job cancelled | ⏸️ Not run | Unverified | 🟠 **Blocked in this run** |
| 🍎 **macOS ARM64** | CI build job cancelled | ⏸️ Not run | Unverified | 🟠 **Blocked in this run** |
| 🐧 **Linux musl** | No verified musl artifact or runtime evidence | Unverified | Unverified | ⚪ **Unverified** |

> [!NOTE]
> Windows results are user-provided manual evidence. They have not been independently reproduced, and the tested executable has not been matched to the official Linux artifact's audited commit.

---

### 🧩 Implementation Status

| Area | Status | Implementation & Verification Evidence |
|---|---|---|
| **Core compiler & language** | ✅ Implemented | Parser, evaluator, transpiler, and CSS output. Language fixtures and integration tests cover both supported syntaxes. |
| **CLI & developer tooling** | 🟡 Partial | Compile, build, check, lint, formatter, statistics, and watch commands are implemented. Linux functional probes passed; Windows evidence is incomplete. |
| **Watch mode** | ✅ Verified for tested scenarios | Initial compilation, source changes, output updates, and clean shutdown were exercised on Linux and Windows. |
| **Language Server (LSP)** | 🟡 Partial | Initialize, document synchronization, diagnostics, completion, hover, and shutdown paths were exercised on Linux. Further protocol features and full editor integration remain open. |
| **Project initialization** | 🟡 Partial | Both syntax templates can be generated. The generated next-step command and configuration contain defects requiring correction. |
| **WebAssembly & embedded integration** | 🟡 Partial | WASM compilation and Node.js smoke evidence are available. Browser runtime and complete embedded/editor integration remain unverified. |
| **VS Code extension** | 🟡 Partial | Extension source and metadata exist. A complete extension-host session against the real language server has not been verified in this audit. |
| **Source Map v3** | ❌ Not implemented | The source-map module returns `None`; the compile command rejects `--source-map` on the audited revision. |
| **Interactive REPL** | ❌ Not implemented | The command returns an explicit unsupported-feature error. |
| **Plugin management** | ❌ Not implemented | All four plugin actions return explicit errors. Plugin execution is not supported in the audited version. |
| **Performance benchmarks** | ❌ Incomplete | The benchmark package has no timed benchmark functions or current performance baseline. |
| **Package publication** | ❌ Not published | No verified public crates.io or npm package is available. |
| **GitHub Releases** | ❌ Not published | No published release downloads are available. |

---

### ⌨️ Linux CLI Verification Matrix

The following results come from the downloaded official Linux artifact for the audited revision, not from a locally rebuilt substitute.

| CLI Command | Linux Official Artifact | Windows Manual Evidence |
|---|---|---|
| `compile` | ✅ Both syntaxes, output styles, minify, stdout/file, invalid input | ✅ Normal, compressed, minified |
| `run` | ✅ Output matched compile | ⚪ Unverified |
| `build` | ✅ Nested inputs, duplicate basenames, overwrite, partial failure | ✅ PASS |
| `check` | ✅ Valid/invalid input, recursive scan, diagnostics | ✅ PASS |
| `lint` | ✅ Alias behavior | ⚪ Unverified |
| `fmt` | ✅ Print, check, write, idempotency | ⚪ Unverified |
| `exec` | ✅ Inline source, built-in math, invalid input | ⚪ Unverified |
| `explain` | ✅ PASS | ⚪ Unverified |
| `list` | ✅ Modules and functions | ⚪ Unverified |
| `stats` | ✅ PASS | ✅ PASS |
| `watch` | ✅ Compilation, source changes, output updates, shutdown | ✅ Initial compile and 3 recompilations |
| `lsp` | ✅ JSON-RPC lifecycle, diagnostics, completion, hover | ✅ Startup, initialize, shutdown |
| `init` | 🟡 Both templates generated and built; scaffold defects remain | ⚪ Unverified |
| `repl` | ❌ Explicit unsupported-feature error | ⚪ Unverified |
| `plugin` | ❌ All four actions return exit code 1 | ⚪ Unverified |
| `doctor` | ✅ PASS | ✅ PASS |
| `completions` | ✅ Bash, Elvish, Fish, PowerShell, Zsh | ⚪ Unverified |
| `version` | ✅ Version, platform, and release profile | ⚪ Unverified |

Additional smoke tests:
- ✅ Global `--help` on both reported builds.
- ✅ Standalone `vass-lsp-server --version` on Linux and Windows.

**Interpretation:** 18/18 command groups exercised does not mean all 18 commands are fully implemented. The Linux functional suite recorded 47 successful results, one expected diagnostic, seven explicitly unsupported outcomes, and zero unexpected failures.

---

### 📈 Verification Progress

These are independent measurements, not an overall project-completion score.

#### Artifact & Platform Validation

| Verification Metric | Progress | Result |
|---|---|---:|
| 🐧 Official Linux artifact criteria | 🟩🟩🟩🟩🟩🟩🟩🟩🟩🟩 | **10/10 · 100%** |
| ⌨️ Linux CLI command groups exercised | 🟩🟩🟩🟩🟩🟩🟩🟩🟩🟩 | **18/18 · 100%** |
| 🪟 Windows CLI groups with evidence | 🟨🟨🟨🟨⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜ | **8/18 · 44%** |
| 🍎 CI platform build jobs successful | 🟩🟩🟨🟨 | **2/4 · 50%** |

#### Test Coverage

| Coverage Metric | Progress | Result |
|---|---|---:|
| Stable line coverage | 🟩🟩🟩🟩🟩🟩🟩🟩⬜⬜ | **9,344 / 11,963 · 78.11%** |
| Nightly branch coverage | 🟩🟩🟩🟩🟩🟨⬜⬜⬜⬜ | **2,261 / 3,820 · 59.19%** |

#### Feature Acceptance

| Feature | Verification Progress | Status |
|---|---|---|
| Source Map v3 acceptance criteria | ⬜⬜⬜⬜⬜⬜⬜⬜⬜⬜ | **0/22 verified · Not implemented** |

<sub>Coverage is measured independently for lines and branches. Coverage does not prove feature completeness or production correctness.</sub>

---

### ✅ Completed Validation Checklist

- [x] Linux workflow artifact provenance matched to the audited commit.
- [x] Downloaded archive SHA-256 matched the GitHub API checksum.
- [x] ZIP integrity, x86-64 ELF architecture, and runtime dependencies checked.
- [x] Linux version, help, doctor, and standalone LSP version tested.
- [x] Linux functional CLI suite exercised all 18 command groups.
- [x] Linux compile, build, check, formatting, watch, and LSP behaviors exercised.
- [x] Windows manual compilation, build, check, stats, watch, and LSP evidence supplied.
- [x] CI Check, Test, Documentation, both coverage jobs, Linux build, and Windows build passed in the audited run.

### ⏳ Remaining Verification Checklist

- [ ] Independently verify the Windows executable's commit and hash.
- [ ] Complete macOS x64 and ARM64 validation.
- [ ] Verify Linux musl and minimum-glibc compatibility.
- [ ] Validate remaining LSP features and a real VS Code extension-host session.
- [ ] Implement and independently validate Source Map v3.
- [ ] Fix and test the project-init next-step and configuration behavior.
- [ ] Add timed benchmark workloads and repeatable performance baselines.

---

### 🔍 Linux Artifact Provenance

| Property | Verified Value |
|---|---|
| Artifact | `vass-x86_64-unknown-linux-gnu` |
| Artifact ID | `17256276788` |
| Artifact size | `1,795,068 bytes` |
| Audited revision | `502ad32e49e3803de4f22e40ea2af4c80bfd6d5d` |
| Target / profile | `x86_64-unknown-linux-gnu` / Release |
| Runtime environment | Ubuntu 24.04.5 LTS · x86_64 |
| Archive SHA-256 | `761281c893d2b21826ec74da09962491015aa3eb4d59101aa86589f4f434a93b` |
| `vass` SHA-256 | `a964c9872abdead8e0ee2a42af83372a1e625cdc61e7043b714dbedf46c75bb1` |
| `vass-lsp-server` SHA-256 | `79a484643f98734b20cd6e0cf01326ce20d1c597ac278a290fc041d72beba2df` |

**Verified artifact properties:**
- Archive passed `unzip -t`.
- Independently downloaded archive checksum matched the GitHub API checksum.
- Both binaries are dynamically linked x86-64 ELF executables.
- `libgcc_s.so.1`, `libm.so.6`, and `libc.so.6` resolved on the recorded Ubuntu system.

> [!WARNING]
> This evidence does not establish Linux musl support, minimum glibc compatibility, or compatibility with every Linux distribution. This is a GitHub Actions artifact, not a published GitHub Release asset.

---

### ⚙️ Dependency & Performance Status

| Area | Current Evidence | Remaining Work |
|---|---|---|
| Cargo lockfile | `Cargo.lock` is present; audited CI used `--locked` | Keep dependency resolution reproducible |
| Security audit | Security workflow runs `cargo audit` separately | No dependency-audit result for this exact revision is asserted here |
| Benchmark package | Contains shared stylesheet input but no timed benchmark functions | Add real Criterion workloads and performance baselines |
| Benchmark workflow | Runs `cargo bench --package vass-bench --no-run` | Execute timed benchmarks and record reproducible results |

---

### 🚦 CI & Workflow Evidence

**Audited GitHub Actions run:** [50363106073](https://github.com/vass-css/vass/actions/runs/50363106073)

| Workflow Job | Result |
|---|---|
| Check | ✅ PASS |
| Test | ✅ PASS |
| Documentation | ✅ PASS |
| Stable Line Coverage | ✅ PASS |
| Nightly Branch Coverage | ✅ PASS |
| Linux x64 Build | ✅ PASS |
| Windows x64 Build | ✅ PASS |
| macOS x64 Build | ⏸️ CANCELLED |
| macOS ARM64 Build | ⏸️ CANCELLED |
| **Overall CI** | 🔴 **FAILURE** |

The two macOS cancellations mean the overall workflow is not successful, even though the other listed jobs passed.

---

### 🗺️ Prioritized Development Roadmap

| Priority | Milestone | Exit Criteria |
|---|---|---|
| 🔴 **P0** | Fix project initialization | Generated next-step command works; configuration does not enable unsupported options; configuration behavior is tested. |
| 🔴 **P0** | Restore complete platform evidence | Successful current-revision macOS x64 and ARM64 builds; Windows binary provenance established. |
| 🟠 **P1** | Implement Source Map v3 | All 22 acceptance requirements implemented and independently tested, including both source syntaxes and output modes. |
| 🟠 **P1** | Complete LSP and editor integration | Definition, document symbols, formatting, synchronization edge cases, and real VS Code runtime tests verified. |
| 🟠 **P1** | Complete WebAssembly browser verification | Browser runtime tests pass in a documented browser matrix. |
| 🟡 **P2** | Improve cross-platform reliability | Repeatable Linux, Windows, and macOS filesystem, Unicode, path, and watch-mode tests. |
| 🟡 **P2** | Add performance benchmarks | Timed benchmark cases, reproducible baselines, and regression tracking. |
| 🔵 **P3** | Complete release readiness | Verified package publication, release archives, checksums, provenance, and clean-install verification. |

### 🏷️ Status Legend

- ✅ **PASS / VERIFIED** — Successfully tested within the stated scope.
- 🟢 **IMPLEMENTED** — Implementation exists; its verification scope is stated separately.
- 🟡 **PARTIAL** — Implemented or tested in part; more evidence is required.
- 🔄 **IN PROGRESS** — Active development; not yet complete.
- ⏸️ **BLOCKED / CANCELLED** — Verification did not run or could not complete.
- ⚪ **UNVERIFIED** — No sufficient evidence is available.
- ❌ **NOT IMPLEMENTED** — Functionality is not available in the audited revision.
- 📦 **NOT PUBLISHED** — No verified public distribution is available.

---

<p align="center">
  <strong>VASS — Build with confidence, verify with evidence.</strong><br>
  <sub>Production readiness is earned through implementation, repeatable tests, and verified releases—not status labels.</sub>
</p>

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
