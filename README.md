<div align="center">
  <img src="editors/vscode/icon.png" alt="VASS logo" width="96" height="96">
  <h1>VASS</h1>
  <p><strong>A modern CSS preprocessor written in Rust</strong></p>
  <p>Indented <code>.vass</code> and braced <code>.vcss</code> stylesheets, compiled to CSS.</p>
  <p>
    <a href="https://github.com/vass-css/vass/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/vass-css/vass/ci.yml?branch=main&label=CI" alt="CI status"></a>
    <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-8A2BE2?logo=apache&logoColor=white" alt="Apache-2.0 license"></a>
    <img src="https://img.shields.io/badge/Rust-1.99%2B-orange?logo=rust&logoColor=white" alt="Rust 1.99 or newer">
  </p>
  <p>
    <a href="#quick-start">Quick start</a> ·
    <a href="#features">Features</a> ·
    <a href="#documentation">Documentation</a> ·
    <a href="CONTRIBUTING.md">Contribute</a>
  </p>
</div>

> [!NOTE]
> VASS is under active development and is **not a drop-in replacement for Sass**.
> Crates.io and npm packages are not currently published; build the CLI from source.
> Known gaps include source maps, a working REPL, plugin execution, and a published
> package/release channel.

## What is VASS?

VASS is a Rust workspace for authoring stylesheets with a Sass-inspired language
and compiling them to CSS. Use `.vass` for indentation-based syntax or `.vcss`
for braces and semicolons. The repository also contains the CLI, language server,
formatter, linter, and WebAssembly crates.

## Features

| Area | What is available |
| --- | --- |
| Language | Variables, nested selectors, mixins, functions, control flow, modules, and `@extend` |
| CSS colors | CSS Color 4 spaces and functions, including `lab()`, `lch()`, `oklab()`, `oklch()`, `hwb()`, and wide-gamut `color()` |
| CLI | Compile, directory build, error checking, formatting, watch mode, and inline evaluation |
| Editor tooling | Language server for diagnostics, completions, hover, navigation, and formatting |
| Workspace tools | Dedicated parser, evaluator, formatter, linter, embedded, and WebAssembly crates |

VASS aims for a familiar Sass-style authoring experience, but its syntax and
built-in behavior are not fully Sass-compatible. Check the [migration guide](docs/src/migrating.md)
before moving an existing Sass project.

## Quick start

### Build the CLI from source

Requirements: Git and the Rust toolchain specified by [`rust-toolchain.toml`](rust-toolchain.toml).

```sh
git clone https://github.com/vass-css/vass.git
cd vass
cargo build --release --locked -p vass
./target/release/vass --version
```

On Windows, run `target\release\vass.exe --version`.

### Compile a stylesheet

Create `styles.vass`:

```vass
$accent: oklch(65% 0.18 255)
$space: 1rem

.button
  color: white
  background: $accent
  padding: $space

  &:hover
    background: color-mix(in oklch, $accent, black 12%)
```

Compile it:

```sh
./target/release/vass compile styles.vass --output styles.css
```

For `.vcss`, use the braced syntax and pass that file to the same `compile`
command.

### Useful commands

```sh
vass compile input.vass --output output.css
vass build src/ --out-dir dist/
vass check src/
vass fmt --check src/
vass watch input.vass --output output.css
vass lsp
```

Run `vass --help` or `vass <command> --help` for the current options. The `repl`
and plugin-management commands are not implemented yet; they return an explicit
unsupported-feature error.

## Documentation

- [Getting started](docs/src/getting-started.md)
- [Migration guide](docs/src/migrating.md)
- [Architecture](docs/architecture.md)
- [Development setup](docs/development/development-setup.md)
- [Build-performance report](docs/development/build-performance.md)
- [Production-readiness report](docs/development/production-readiness.md)

There is no published API reference or separate documentation website yet.

## Development

The workspace declares Rust 1.99 as its minimum supported version. From the
repository root:

```sh
# Fast, package-targeted checks
./scripts/dev-check.sh parser
./scripts/dev-check.sh evaluator
./scripts/dev-check.sh cli

# Focused tests
cargo test -p vass-parser --locked
cargo test -p vass-evaluator --locked
cargo test -p vass --locked

# Full verification
./scripts/verify.sh
```

`scripts/verify.sh` runs formatting, Clippy, workspace checking, and the complete
workspace test suite. See [CONTRIBUTING.md](CONTRIBUTING.md) for the contribution
workflow and validation details.

## Project status

VASS is actively developed, but it does not yet provide source maps, a functional
REPL, plugin execution, or published crates.io/npm packages and GitHub releases.
Those limitations are intentional to state plainly; consult the
[production-readiness report](docs/development/production-readiness.md) for the
current assessment.

## Community

- [Report a bug or request a feature](https://github.com/vass-css/vass/issues)
- [Contributing guide](CONTRIBUTING.md)
- [Code of Conduct](CODE_OF_CONDUCT.md)
- [Security policy](SECURITY.md)

## License

VASS is licensed under the [Apache License 2.0](LICENSE).
