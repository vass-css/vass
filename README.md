<div align="center">
  <img src="https://capsule-render.vercel.app/api?type=waving&color=0:06B6D4,45:6366F1,100:EC4899&height=230&section=header&text=VASS&fontSize=82&fontColor=ffffff&fontAlignY=36&desc=Write%20beautiful%20stylesheets.%20Compile%20them%20to%20CSS.&descAlignY=58&descSize=17&animation=twinkling" width="100%" alt="Animated VASS gradient banner">

  <img src="https://readme-typing-svg.demolab.com?font=Fira+Code&weight=600&size=19&pause=900&color=38BDF8&center=true&vCenter=true&width=760&lines=Modern+CSS+preprocessing%2C+powered+by+Rust.;Choose+indented+%60.vass%60+or+braced+%60.vcss%60+syntax.;Build+cleaner+stylesheets.+Ship+plain+CSS." alt="VASS animated tagline">

  <br>

  <img src="editors/vscode/icon.png" alt="VASS logo" width="88" height="88">

  <h1>VASS — A Modern CSS Preprocessor</h1>

  <p>
    <strong>Two expressive stylesheet syntaxes. One CSS output.</strong><br>
    Author with indentation or braces, use familiar Sass-inspired language features,<br>
    and compile your stylesheets with a Rust-powered toolchain.
  </p>

  <p>
    <a href="https://github.com/vass-css/vass/actions/workflows/ci.yml">
      <img src="https://img.shields.io/github/actions/workflow/status/vass-css/vass/ci.yml?branch=main&style=for-the-badge&logo=githubactions&logoColor=white&label=CI" alt="CI status">
    </a>
    <a href="https://github.com/vass-css/vass/blob/main/LICENSE">
      <img src="https://img.shields.io/badge/License-Apache--2.0-8B5CF6?style=for-the-badge&logo=apache&logoColor=white" alt="Apache 2.0 license">
    </a>
    <img src="https://img.shields.io/badge/Rust-1.99%2B-DEA584?style=for-the-badge&logo=rust&logoColor=white" alt="Rust 1.99 or newer">
    <img src="https://img.shields.io/badge/Edition-2024-2563EB?style=for-the-badge" alt="Rust edition 2024">
  </p>

  <p>
    <a href="https://github.com/vass-css/vass/stargazers">
      <img src="https://img.shields.io/github/stars/vass-css/vass?style=flat-square&logo=github&color=F59E0B" alt="GitHub stars">
    </a>
    <a href="https://github.com/vass-css/vass/network/members">
      <img src="https://img.shields.io/github/forks/vass-css/vass?style=flat-square&logo=github&color=0EA5E9" alt="GitHub forks">
    </a>
    <a href="https://github.com/vass-css/vass/issues">
      <img src="https://img.shields.io/github/issues/vass-css/vass?style=flat-square&logo=github&color=EC4899" alt="Open issues">
    </a>
    <a href="https://github.com/vass-css/vass/commits/main">
      <img src="https://img.shields.io/github/last-commit/vass-css/vass?style=flat-square&logo=git&color=22C55E" alt="Last commit">
    </a>
  </p>

  <p>
    <a href="#-quick-start">🚀 Quick Start</a> ·
    <a href="#-features">✨ Features</a> ·
    <a href="#-language-at-a-glance">🧩 Language</a> ·
    <a href="#-cli-toolbox">⌨️ CLI</a> ·
    <a href="#-documentation">📚 Docs</a> ·
    <a href="#-contributing">🤝 Contribute</a>
  </p>
</div>

---

> [!IMPORTANT]
> **Development status: not production-ready yet.** VASS is actively developed, but it is not a drop-in Sass replacement. Source-map generation, an interactive REPL, and plugin execution are not implemented. The project does not currently have published crates.io/npm packages or a published GitHub Release. Build the CLI from source and review the [production-readiness assessment](docs/development/production-readiness.md) before depending on it in a production workflow.

## 🌌 What is VASS?

**VASS** is a modern CSS preprocessor and Rust workspace for writing maintainable stylesheets with a Sass-inspired language. It accepts two source formats:

| Extension | Syntax style | What it feels like |
| --- | --- | --- |
| \`.vass\` | Indentation-based | Clean, compact, brace-free authoring |
| \`.vcss\` | Braced | Familiar blocks with braces and semicolons |

Both formats are parsed, evaluated, and compiled into standard CSS. VASS includes a command-line compiler, a language server, formatter and linter components, plus dedicated embedded and WebAssembly crates.

### 🎯 The idea

- **Write naturally** with the syntax style that fits your project.
- **Organize styles** with variables, nesting, mixins, functions, modules, and control flow.
- **Use modern color** with CSS Color 4 spaces and functions.
- **Stay in your editor** with language-server-powered developer tools.
- **Keep the output portable**: the compiler emits CSS for browsers to consume.

VASS takes inspiration from Sass-like workflows, but its language behavior and compatibility are its own. Read the [migration guide](docs/src/migrating.md) before moving an existing Sass codebase.

## ✨ Features

<table>
  <tr>
    <td width="50%">
      <h3>🧩 Expressive language</h3>
      <ul>
        <li>Variables and nested selectors</li>
        <li>Mixins and functions</li>
        <li>Conditional and looping control flow</li>
        <li>Module directives and <code>@extend</code></li>
        <li>Indented <code>.vass</code> and braced <code>.vcss</code></li>
      </ul>
    </td>
    <td width="50%">
      <h3>🎨 Modern color support</h3>
      <ul>
        <li><code>lab()</code> and <code>lch()</code></li>
        <li><code>oklab()</code> and <code>oklch()</code></li>
        <li><code>hwb()</code> and wide-gamut <code>color()</code></li>
        <li>Color operations and CSS color expressions</li>
      </ul>
    </td>
  </tr>
  <tr>
    <td width="50%">
      <h3>⚡ Command-line workflow</h3>
      <ul>
        <li>Compile one file or build a directory</li>
        <li>Check and lint source files</li>
        <li>Format files and validate formatting</li>
        <li>Watch files and recompile on changes</li>
        <li>Inspect diagnostics and compile statistics</li>
      </ul>
    </td>
    <td width="50%">
      <h3>🛠️ Developer tooling</h3>
      <ul>
        <li>Language Server Protocol (LSP)</li>
        <li>VS Code language support</li>
        <li>Embedded Rust and WebAssembly crates</li>
        <li>Workspace tests, benchmarks, and CI builds</li>
      </ul>
    </td>
  </tr>
</table>

### 🧰 Built-in language areas

The repository's language tooling recognizes module namespaces including:

- \`math\` — mathematical helpers
- \`color\` — color manipulation and color-space functions
- \`string\` — string helpers
- \`list\` — list operations
- \`map\` — map operations
- \`selector\` — selector helpers
- \`meta\` — language and metadata helpers

The supported built-in surface is evolving. Use the CLI and editor tooling from the same checkout, and consult the source/docs for the exact functions available in a given revision.

## 🚀 Quick Start

### 1. Prerequisites

| Requirement | Version / detail |
| --- | --- |
| Rust | **1.99 or newer** (workspace MSRV) |
| Rust components | \`rustfmt\` and \`clippy\` |
| Git | Required to clone the repository |

The repository's [\`rust-toolchain.toml\`](rust-toolchain.toml) selects the stable Rust channel and the required components.

### 2. Clone the repository

\`\`\`bash
git clone https://github.com/vass-css/vass.git
cd vass
\`\`\`

### 3. Build the CLI

\`\`\`bash
cargo build --release --locked -p vass
\`\`\`

The executable is created at:

| Operating system | Executable |
| --- | --- |
| Linux / macOS | \`target/release/vass\` |
| Windows | \`target\\release\\vass.exe\` |

Check the build:

\`\`\`bash
./target/release/vass --version
./target/release/vass --help
\`\`\`

On Windows Command Prompt:

\`\`\`cmd
target\\release\\vass.exe --version
target\\release\\vass.exe --help
\`\`\`

> [!TIP]
> There is no published crates.io package, npm package, or GitHub Release to install from at this time. Building from source is the supported way to try the current CLI.

## 🧩 Language at a Glance

### ✍️ Indented syntax — \`.vass\`

Create a file named \`main.vass\`:

\`\`\`vass
$brand: oklch(65% 0.18 255)
$space: 1rem

.card
  padding: $space
  color: white
  background: $brand

  &:hover
    background: color-mix(in oklch, $brand, black 12%)
\`\`\`

Compile it:

\`\`\`bash
vass compile main.vass --output main.css
\`\`\`

### 🧱 Braced syntax — \`.vcss\`

Create a file named \`main.vcss\`:

\`\`\`scss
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
\`\`\`

Compile it with the same command:

\`\`\`bash
vass compile main.vcss --output main.css
\`\`\`

### 🧠 More language concepts

VASS supports a growing set of Sass-inspired constructs:

| Concept | Example |
| --- | --- |
| Variables | \`$primary: oklch(65% 0.18 255)\` |
| Nesting | \`&:hover\` inside a selector |
| Mixins | \`@mixin\` and \`@include\` |
| Functions | \`@function\` and \`@return\` |
| Conditions | \`@if\`, \`@else if\`, \`@else\` |
| Loops | \`@for\`, \`@each\`, \`@while\` |
| Modules | \`@use\` and \`@forward\` |
| Extension | \`@extend\` |

This is a feature overview, not a promise of complete Sass compatibility. Check the [migration notes](docs/src/migrating.md) for differences and compatibility guidance.

## ⌨️ CLI Toolbox

The \`vass\` command provides focused tools for everyday stylesheet work.

| Command | Purpose | Example |
| --- | --- | --- |
| \`compile\` | Compile one source file to CSS | \`vass compile main.vass --output main.css\` |
| \`run\` | Alias for \`compile\` | \`vass run main.vass\` |
| \`build\` | Build entry stylesheets in a directory | \`vass build src/ --out-dir dist/\` |
| \`check\` | Check source for errors without writing CSS | \`vass check src/\` |
| \`lint\` | Lint command (currently an alias of \`check\`) | \`vass lint main.vass\` |
| \`fmt\` | Format source files | \`vass fmt --write main.vass\` |
| \`exec\` | Evaluate inline VASS code | \`vass exec --help\` |
| \`explain\` | Explain a diagnostic code | \`vass explain E0001\` |
| \`list\` | List built-in modules, functions, and variables | \`vass list\` |
| \`stats\` | Print compilation statistics | \`vass stats main.vass\` |
| \`watch\` | Recompile when a file changes | \`vass watch main.vass --output main.css\` |
| \`lsp\` | Start the language server over stdio | \`vass lsp --stdio\` |
| \`init\` | Initialize a VASS project | \`vass init --help\` |
| \`doctor\` | Diagnose the VASS installation | \`vass doctor\` |
| \`completions\` | Generate shell completions | \`vass completions --help\` |
| \`version\` | Print detailed version information | \`vass version\` |

### 🎛️ Useful compiler options

\`\`\`bash
# Write compiled CSS to a file
vass compile main.vass --output dist/main.css

# Print CSS to stdout
vass compile main.vass

# Produce compressed CSS
vass compile main.vass --minify

# Choose an output style
vass compile main.vass --style expanded
vass compile main.vass --style compressed

# Build all entry stylesheets in a directory
vass build src/ --out-dir dist/

# Check source without generating output
vass check src/

# Check whether files are already formatted
vass fmt --check main.vass components.vcss

# Format files in place
vass fmt --write main.vass components.vcss

# Recompile when a stylesheet changes
vass watch main.vass --output dist/main.css
\`\`\`

Run \`vass --help\` or \`vass <command> --help\` for the options supported by the exact CLI build you are using.

> [!WARNING]
> \`--source-map\` is not implemented yet. The \`repl\` and plugin-management command groups are also present as explicit unsupported paths; they do not provide a working interactive REPL or plugin runtime.

## 🖥️ Editor Experience

### Visual Studio Code

VASS includes a VS Code language-support extension in [\`editors/vscode/\`](editors/vscode/).

| Capability | What it provides |
| --- | --- |
| 📄 File support | \`.vass\` and \`.vcss\` language registrations |
| 🎨 Syntax highlighting | Dedicated TextMate grammars for both syntaxes |
| 🧩 Snippets | Syntax-aware snippets for indented and braced files |
| 💡 IntelliSense | Completions for language features and CSS |
| 🩺 Diagnostics | Errors and warnings in the Problems panel |
| 💬 Hover | Contextual documentation |
| 🧭 Navigation | Go to definition and outline symbols |
| 🪄 Formatting | Document formatting through the language server |
| 🛠️ Settings | Server path, server arguments, and trace level |

The extension launches \`vass lsp --stdio\`. Build the CLI first, make sure the executable is available on your \`PATH\`, or configure \`vass.server.path\` to point to its full path.

Useful extension settings:

- \`vass.server.path\` — path to \`vass\` or \`vass.exe\`.
- \`vass.server.args\` — language-server arguments (default: \`["lsp", "--stdio"]\`).
- \`vass.trace.server\` — LSP trace level: \`off\`, \`messages\`, or \`verbose\`.

See the [VS Code extension guide](editors/vscode/README.md) for setup details and editor-specific behavior.

> [!NOTE]
> The extension source and metadata are included in this repository. The current production-readiness report records that a full interactive VS Code runtime session has not yet been verified.

### 🔌 Other editors

The language server uses the Language Server Protocol over standard input/output. An editor with an LSP client can launch:

\`\`\`bash
vass lsp --stdio
\`\`\`

Editor configuration varies by client. The server currently supports stdio transport.

## 🏗️ Architecture

VASS is a **15-member Cargo workspace** with separate crates for language processing, editor support, integration layers, and tooling.

\`\`\`mermaid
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
\`\`\`

### 🧱 Workspace components

| Component | Responsibility |
| --- | --- |
| \`vass-core\` | Shared syntax trees, values, diagnostics, and common types |
| \`vass-parser\` | Lexing, syntax detection, and parsing |
| \`vass-evaluator\` | Evaluation, values, modules, and built-ins |
| \`vass-transpiler\` | CSS serialization and output generation |
| \`vass-io\` | File loading and compilation orchestration |
| \`vass-linter\` | Stylesheet linting library |
| \`vass-fmt\` | Source formatting library |
| \`vass-lsp\` | Language Server Protocol implementation |
| \`vass-embedded\` | Embedded Rust integration layer |
| \`vass-wasm\` | WebAssembly interface |
| \`vass-plugins\` | Placeholder crate; plugin execution is not implemented |
| \`vass\` | Main command-line application |
| \`vass-lsp-server\` | Standalone language-server executable |
| \`bench\` | Criterion benchmarks |
| \`xtask\` | Repository maintenance tasks |

### 🔄 Compilation pipeline

1. **Parse** — source text is detected as indented or braced syntax and converted into syntax structures.
2. **Evaluate** — variables, expressions, modules, and language constructs are evaluated.
3. **Transpile** — the evaluated stylesheet is serialized as CSS.
4. **Deliver** — the CLI, LSP, embedded interface, or WASM interface exposes the relevant functionality to its consumer.

Learn more in the [architecture overview](docs/architecture.md), [codebase map](docs/architecture/codebase-map.md), and [crate dependency guide](docs/architecture/crate-dependencies.md).

## 🧪 Testing & Quality

VASS uses Rust's workspace tooling for formatting, static analysis, compilation checks, tests, and coverage.

### ✅ Full local verification

From the repository root:

\`\`\`bash
./scripts/verify.sh
\`\`\`

The verification script runs the repository's core quality gates:

\`\`\`bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo check --workspace --all-targets --locked
cargo test --workspace --locked
\`\`\`

### 🎯 Focused development checks

\`\`\`bash
# Targeted package checks
./scripts/dev-check.sh parser
./scripts/dev-check.sh evaluator
./scripts/dev-check.sh cli

# Run the complete test suite
cargo test --workspace --locked

# Test one package
cargo test -p vass-parser --locked

# Stable line coverage
./scripts/coverage-line.sh

# Nightly branch coverage
./scripts/coverage-branch.sh
\`\`\`

Line coverage and branch coverage are measured separately. The project does not combine them into one score. See the [testing strategy](docs/testing-strategy.md) and [coverage policy](docs/coverage-policy.md).

### 🌍 Continuous Integration

The CI workflow is configured to run checks, tests, documentation builds, and release-mode builds. Its build matrix includes:

| Target | CI runner |
| --- | --- |
| Linux x86_64 | Ubuntu |
| Windows x86_64 (MSVC) | Windows |
| macOS x86_64 | macOS |
| macOS ARM64 | macOS |

Explore the [CI workflow](.github/workflows/ci.yml) and the [release workflow](.github/workflows/release.yml). A configured workflow is not the same as a published release; see the current [readiness report](docs/development/production-readiness.md) for verified evidence and remaining gaps.

## 📚 Documentation

Start with the guide that matches what you want to do:

| Guide | Description |
| --- | --- |
| 🚀 [Getting started](docs/src/getting-started.md) | Build the CLI and compile your first stylesheet |
| 🔁 [Migration guide](docs/src/migrating.md) | Understand syntax differences and migration considerations |
| 🏛️ [Architecture](docs/architecture.md) | Learn how source becomes CSS |
| 🗺️ [Codebase map](docs/architecture/codebase-map.md) | Navigate workspace crates and directories |
| 🔗 [Crate dependencies](docs/architecture/crate-dependencies.md) | Understand internal package boundaries |
| 🧰 [Development setup](docs/development/development-setup.md) | Configure a local development environment |
| ⚡ [Build performance](docs/development/build-performance.md) | Read measured Rust build timings and workflow notes |
| 🧪 [Testing strategy](docs/testing-strategy.md) | Find test locations and commands |
| 📊 [Coverage policy](docs/coverage-policy.md) | Understand line and branch coverage |
| 📏 [Quality standards](docs/quality-standards.md) | Formatting, Clippy, compilation, and test requirements |
| 🚦 [Production-readiness report](docs/development/production-readiness.md) | Review verified checks and known blockers |

## 🗂️ Repository Structure

\`\`\`text
vass/
├── .github/
│   └── workflows/       # CI, docs, release, security, benchmarks
├── bench/               # Criterion benchmarks
├── bins/
│   ├── vass/            # Main CLI
│   └── vass-lsp-server/ # Standalone LSP server
├── crates/
│   ├── vass-core/
│   ├── vass-parser/
│   ├── vass-evaluator/
│   ├── vass-transpiler/
│   ├── vass-io/
│   ├── vass-linter/
│   ├── vass-fmt/
│   ├── vass-lsp/
│   ├── vass-embedded/
│   ├── vass-wasm/
│   └── vass-plugins/
├── docs/                # User and engineering documentation
├── editors/
│   └── vscode/          # VS Code language-support extension
├── examples/            # Example stylesheets
├── packaging/           # Packaging and distribution support
├── scripts/             # Development, verification, and coverage scripts
├── tests/               # Fixtures and integration tests
├── tools/
│   └── xtask/           # Repository maintenance tasks
├── Cargo.toml           # Workspace configuration
├── Cargo.lock
├── rust-toolchain.toml
└── README.md
\`\`\`

## 🧭 Project Status & Roadmap

VASS is under active development. The following table separates implemented workflows from known gaps.

| Area | Current status |
| --- | --- |
| Core parser, evaluator, and CSS output | Implemented and covered by workspace tests |
| CLI compile/build/check/format/watch commands | Implemented |
| LSP implementation and VS Code extension source | Present; full VS Code runtime verification remains open |
| WebAssembly crate | Build and Node.js smoke-test evidence documented; browser runtime remains unverified |
| Source-map generation | Not implemented |
| Interactive REPL | Not implemented |
| Plugin execution and management | Not implemented |
| crates.io / npm publication | Not currently published |
| GitHub Release downloads | No published release currently available |

The [production-readiness report](docs/development/production-readiness.md) is the source of truth for verification scope, test evidence, platform checks, and outstanding blockers. Passing a local build or a CI job does not automatically mean every interface is production-ready.

## 🤝 Contributing

Contributions, bug reports, documentation improvements, and thoughtful feature proposals are welcome! 💜

1. Read the [contribution guide](CONTRIBUTING.md).
2. Review [AGENTS.md](AGENTS.md) for workspace and toolchain conventions.
3. Open an [issue](https://github.com/vass-css/vass/issues) to discuss bugs or proposals.
4. Keep changes focused and include tests for behavior changes.
5. Run \`./scripts/verify.sh\` before submitting a pull request.

Please preserve the declared MSRV, avoid unnecessary dependencies, and do not weaken existing tests or quality gates.

### Community & project policies

- 🐛 [Report a bug / request a feature](https://github.com/vass-css/vass/issues)
- 💬 [GitHub Discussions](https://github.com/vass-css/vass/discussions)
- 🧑‍💻 [Contributing guide](CONTRIBUTING.md)
- 🤝 [Code of Conduct](CODE_OF_CONDUCT.md)
- 🔐 [Security policy](SECURITY.md)

## 🔐 Security

Please follow the instructions in [SECURITY.md](SECURITY.md) when reporting a potential security vulnerability. Avoid posting sensitive vulnerability details in public issues.

## 📄 License

VASS is licensed under the **Apache License 2.0**. See the [LICENSE](LICENSE) file for the full license text.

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
  <img src="https://capsule-render.vercel.app/api?type=waving&color=0:EC4899,50:6366F1,100:06B6D4&height=110&section=footer&animation=twinkling" width="100%" alt="Animated VASS footer">
</div>
