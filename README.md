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

## 🧭 Project Status & Development Roadmap

> [!IMPORTANT]
> **VASS is under active development and is not production-ready.** This dashboard describes the current `main` branch and the verification evidence recorded for it. Work available only in an unmerged pull request is not counted as completed on `main`.

### 📊 Development Status

| Area | Status | Current Evidence & Remaining Work |
|---|---|---|
| **Core compiler & language** | ✅ Implemented | Parser, evaluator, transpiler, and CSS output are implemented. The documented workspace, all-feature, MSRV, and release-build checks have passed. |
| **CLI & developer tooling** | 🟡 Partial | Core compile, build, check, lint, format, and watch workflows are available. Some command paths remain unsupported, and the complete initialization workflow still needs end-to-end validation. |
| **Language Server (LSP)** | 🟡 Partial | The server implementation and standalone protocol startup/shutdown checks are present. Full editor-side behavior is not yet verified. |
| **VS Code extension** | 🟡 Partial | Extension source, language definitions, and metadata are present. A full VS Code extension-host run against the language server remains to be verified on `main`. |
| **WebAssembly (WASM)** | 🟡 Partial | The `wasm32-unknown-unknown` build and Node.js runtime smoke tests are documented as passing. Browser runtime behavior remains unverified on `main`. |
| **Project initialization (`vass init`)** | 🟡 Partial | The command exists. Generated project configuration, scaffold quality, and the complete first-run workflow need further validation. |
| **Source Map v3** | ❌ Not implemented | The current `main` branch does not generate source maps; `--source-map` is explicitly reported as unsupported. An implementation is proposed in [PR #7](https://github.com/vass-css/vass/pull/7), but is not merged. |
| **Interactive REPL** | ❌ Not implemented | The current `main` branch returns a clear unsupported-feature result. REPL work in [PR #7](https://github.com/vass-css/vass/pull/7) is not part of `main`. |
| **Plugin execution** | ❌ Not implemented | Plugin execution and management are not supported functionality in the current VASS 1.x branch. |
| **Cross-platform builds** | 🟡 Partial | An earlier CI run built Linux x64, Windows x64, macOS x64, and macOS ARM64 targets. In the latest reviewed run, Linux and Windows passed while both macOS jobs were cancelled; repeat macOS verification is needed. |
| **Package publication** | ❌ Not published | No verified public crates.io or npm package is currently available. Package build/metadata checks do not establish a published package. |
| **GitHub Release downloads** | ❌ Not published | No published GitHub Release is available. GitHub Actions artifacts are not release downloads. |

### 🧪 Quality & Verification Snapshot

| Check | Documented Result |
|---|---|
| Local verification script | ✅ `./scripts/verify.sh` passed (201.16 seconds) |
| Workspace tests | ✅ `cargo test --workspace --locked` and all-feature tests passed |
| Declared MSRV | ✅ Rust 1.99.0 workspace check and test evidence passed |
| Line coverage | **78.11%** — 9,344 / 11,963 lines |
| Branch coverage | **59.19%** — 2,261 / 3,820 branches |
| Latest main CI | ⚠️ **Overall failure** — Linux and Windows build jobs passed; macOS x64 and ARM64 jobs were cancelled |
| Security audit | ✅ Latest reviewed main security-audit workflow passed |
| Documentation workflow | ✅ Latest reviewed main documentation workflow passed |

The latest reviewed main CI result is [run #50363106073](https://github.com/vass-css/vass/actions/runs/50363106073). Its overall conclusion is failure because the two macOS matrix jobs were cancelled. The earlier [run #50339059060](https://github.com/vass-css/vass/actions/runs/50339059060) completed all four release-target builds; a previous successful run does not replace verification of the latest commit.

Coverage values are reported independently. They are not a combined quality score and do not establish feature completeness or production correctness.

### 🗺️ Development Roadmap

| Priority | Milestone | Current State / Exit Criteria |
|---|---|---|
| **P0** | Complete production-readiness remediation | [PR #7](https://github.com/vass-css/vass/pull/7) is open and unmerged. Review its complete diff and require all relevant CI jobs to pass before merging. |
| **P0** | Deliver Source Map v3 | Proposed in PR #7. Verify generated sidecar files, mapping correctness, CSS references, edge cases, and documented mapping limitations before treating it as complete. |
| **P0** | Deliver the interactive REPL | Proposed in PR #7. Verify braced and indented input, multiline handling, session commands, errors, and clean exit behavior. |
| **P1** | Verify VS Code runtime integration | Complete extension-host tests for activation, language registration, real diagnostics, and formatting; confirm the tests pass on the reviewed commit. |
| **P1** | Verify browser-based WASM runtime | Run browser tests in addition to the existing Node.js smoke tests and record the tested browser/runtime matrix. |
| **P1** | Restore current macOS CI evidence | Re-run macOS x64 and ARM64 jobs and retain successful logs and artifacts for the current commit. |
| **P1** | Complete initialization and CLI edge-case testing | Validate generated projects from a clean directory and test unsupported commands, malformed input, filesystem errors, and watch-mode recovery. |
| **P1** | Improve and maintain test coverage | Add tests for uncovered critical paths and monitor line and branch coverage separately; do not use coverage as a substitute for functional tests. |
| **P2** | Complete package and release automation | Configure required publication credentials, validate tag/version behavior, and verify registry installation only after an actual publication. |
| **P2** | Publish verified release artifacts | Publish platform archives with checksums and provenance, then test clean installation and upgrade paths from the published assets. |

**Plugin scope:** Plugin execution is not currently part of the supported VASS 1.x feature set. Do not treat the plugin prototype or an unmerged change as a supported plugin system.

### 🏷️ Status Legend

- ✅ **Implemented / verified** — Available on `main` with documented verification evidence.
- 🟡 **Partial** — Implemented in part, or complete runtime verification is still outstanding.
- 🔄 **In progress** — Work is present in an open pull request but is not yet merged into `main`.
- ⬜ **Pending** — Planned work that has not been completed.
- ❌ **Not implemented / not published** — Not available in the current branch or not publicly released.

> [!NOTE]
> P0, P1, and P2 indicate recommended work order, not committed delivery dates. No aggregate completion percentage is shown because the project has no defined, auditable denominator for one.

**Production Readiness: 🔴 NOT READY**

See the [Production Readiness Evidence](docs/development/production-readiness.md) for detailed verification records, limitations, and release blockers.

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
