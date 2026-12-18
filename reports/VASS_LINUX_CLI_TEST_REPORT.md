# Linux CLI Functional Test Report

**Status:** **PASS** for implemented CLI behavior tested against the official
Linux artifact; **NOT IMPLEMENTED** for source maps, REPL, and plugin
management.

## Test method and totals

All commands ran against the downloaded same-commit release binary in a
disposable directory under `/tmp`; no user project files were used. Every
listed CLI command was queried with `--help` before functional testing.

The 55 functional cases resulted in:

| Result | Count |
| --- | ---: |
| PASS | 47 |
| PASS — expected diagnostics for intentionally invalid input | 1 |
| NOT IMPLEMENTED — explicit error, expected gap | 7 |
| Unexpected failures | 0 |

The machine-readable records preserve exact commands, exit codes, stdout, and
stderr in [the test results JSON](./evidence/official-linux-cli-results.json).
The targeted recheck resolving initial test-harness assertion mistakes is in
[the recheck log](./evidence/official-linux-cli-recheck.txt).

## Functional coverage

| Area | Result and evidence |
| --- | --- |
| CLI inventory/help | All 18 advertised command groups returned help successfully; options are recorded in the help log. |
| Compile / `run` alias | `.vcss` and indented `.vass`; expanded, compressed, minified, stdout and file output passed. `run` output matched `compile`. |
| Edge inputs | Empty input produced an empty CSS file; Unicode content survived compilation; malformed braces and parentheses returned nonzero with diagnostics. |
| Build | Single-entry directory, multiple/nested sources, duplicate basenames in separate directories, output overwrite, and partial failure all behaved as expected. A failed file did not prevent successful siblings from being emitted. |
| Check / lint | Valid `.vcss` and `.vass`, recursive scan, `--parse-only`, simple/crisp formats, invalid braces/parentheses, and `lint` alias were exercised. Invalid fixtures correctly returned nonzero and diagnostics. |
| Formatter | Printed output, `--check`, `--write`, second-write idempotency, and compilation of formatted output passed. |
| Exec / diagnostics | Valid stylesheet and `sass:math` built-in evaluation passed; invalid input returned nonzero; `explain E0001`, module/function listing, and `stats` passed. |
| Watch | Initial compile, two successive source mutations, output content updates, and clean SIGINT shutdown passed. See [watch log](./evidence/official-linux-watch.log). |
| LSP | Actual framed JSON-RPC `initialize`, `initialized`, `didOpen`, `didChange`, `publishDiagnostics`, completion, hover, `shutdown`, and `exit` passed. Completion returned `math.div`; hover returned the local variable detail. |
| Init | Both default `.vass` and `--vcss` projects were generated; each generated source tree built successfully. |
| Completions | Bash, Elvish, Fish, PowerShell, and Zsh generation returned non-empty output. |
| Doctor / version | Version and doctor passed; doctor ended with `all checks passed`. |

Generated CSS samples are preserved in
[the evidence output directory](./evidence/linux-css-outputs/).

## Expected unsupported behavior

Seven cases confirmed explicit, non-success-shaped failures:

- `compile --source-map`: exit 1, reports unsupported, and creates no CSS
  output.
- `repl` with and without piped input: exit 1, reports not implemented.
- `plugin list`, `install`, `remove`, and `update`: each exits 1 and reports
  plugin management is not implemented.

These are feature gaps, not unexpected Linux regressions. The help text now
labels source maps unsupported.

## Scaffold discrepancy found

`vass init` prints `vass compile` without the required input argument; running
that exact next-step command exits 2. Its generated `vass.toml` also sets
`source-map = true` despite source-map generation being unavailable. The
generated source itself builds when invoked with `vass build src --out-dir
dist`. Record this as a CLI scaffold/documentation issue, not a compiler
failure. The exact no-input error and generated config are preserved in
[the scaffold probe](./evidence/official-linux-init-scaffold-probe.txt).
