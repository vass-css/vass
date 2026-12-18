# VASS Completed Feature Evidence

**Evidence revision:** `502ad32e49e3803de4f22e40ea2af4c80bfd6d5d`
**Status:** The features below have positive evidence at the stated scope;
this is not a production-readiness declaration.

## Independently exercised on the official Linux artifact

- **CLI distribution/runtime:** Linux x86_64 release artifact starts, reports
  version/platform/profile, and passes `doctor`.
- **Stylesheet compilation:** `.vcss` and indented `.vass` compile to expanded
  CSS; compressed and minified output work; stdout and file output work;
  empty and Unicode source cases pass.
- **Aliases and directory builds:** `run` matches `compile`; `build` handles
  one and many entries, nested paths and same basenames in separate folders,
  overwrites prior outputs, and reports partial failures without suppressing
  successful siblings.
- **Validation and diagnostics:** `check` and `lint` handle valid/invalid
  inputs, recursive directories, parse-only operation, and simple/crisp
  diagnostics. Expected malformed-source errors return nonzero.
- **Formatting:** stdout formatting, in-place writing, check mode, repeated
  write idempotency, and compilation of the result pass.
- **Inline evaluation:** ordinary CSS and a `sass:math` function expression
  evaluate; invalid input fails explicitly.
- **Inspection tools:** `explain`, `list` for modules/functions, and
  `stats` return usable output.
- **Watching:** initial compilation and two successive changes update the CSS
  output; SIGINT exits cleanly.
- **Language server:** an actual JSON-RPC exchange completed initialize,
  document open/change, diagnostics, completion, hover, shutdown, and exit.
- **Project scaffolding:** both default `.vass` and `--vcss` projects are
  generated, and their source directories build.
- **Shell completion generation:** Bash, Elvish, Fish, PowerShell, and Zsh
  outputs are non-empty.

Machine-readable results and exact output evidence are linked from the
[Linux test report](./VASS_LINUX_CLI_TEST_REPORT.md).

## User-provided Windows evidence

The user supplied successful Windows 10 x64 results for CLI startup/version/
doctor, corrected `.vcss` compilation, compressed/minified output, check,
stats, directory build, watch, and LSP startup/initialize/shutdown/clean exit.
These are retained as user-provided observations and are not represented as
independent Windows verification.

## Boundaries: present in the repository, not fully runtime-verified here

The workspace also contains embedded and WASM integration crates, a linter,
formatter, editor support, and extensive Rust tests. The current Linux
artifact exercise did not independently verify browser runtime behavior,
VS Code extension-host behavior, npm publication/install, every crate's
public API, or every supported operating system. Passing the hosted workspace
Test job is separate evidence from those end-to-end integration paths.

## Explicitly incomplete

- Source-map generation.
- Interactive REPL.
- Plugin installation/execution/management.
- Published GitHub Release assets and public package installation.

The first three are confirmed by explicit CLI errors and documentation; they
must not be treated as completed merely because their command names appear
in `--help`.
