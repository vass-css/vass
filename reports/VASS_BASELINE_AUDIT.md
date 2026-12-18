# VASS Repository Baseline Audit

**Audit date:** 2026-12-18
**Repository:** `vass-css/vass`
**Audited revision:** `502ad32e49e3803de4f22e40ea2af4c80bfd6d5d`
**Audit status:** **PASS** for repository inventory; **FAIL** for production readiness

## Repository state

At audit start, the repository was on `main`, at the revision above, with no
uncommitted changes. The repository has 15 Cargo workspace members:

- 11 libraries in `crates/`: core, parser, evaluator, transpiler, embedded,
  io, plugins, lsp, wasm, linter, and fmt.
- 2 executables in `bins/`: `vass` and `vass-lsp-server`.
- `bench` and `tools/xtask`.

The root manifest uses resolver 2, Rust edition 2024, and declares Rust 1.99.
The documented compilation pipeline is parser → evaluator → transpiler, with
`vass-core` shared across those stages. `vass-io` composes filesystem
compilation; CLI, LSP, embedded, and WASM crates are consumer interfaces.

The `vass` binary directly depends on seven workspace libraries
(`vass-core`, `vass-evaluator`, `vass-io`, `vass-lsp`, `vass-parser`,
`vass-plugins`, and `vass-transpiler`), plus its CLI/runtime dependencies.
`cargo tree -p vass --depth 1 --locked` completed successfully.

## Profiles and CI

Current root Cargo profiles:

| Profile | Configuration |
| --- | --- |
| `dev` | `opt-level = 0`, `debug = true` |
| `test` | `opt-level = 0` |
| `release` | `opt-level = "s"`, LTO enabled, one codegen unit, stripped, `panic = "abort"`, overflow checks disabled |

CI caches the Cargo registry, git dependencies, and `target/`. Target cache
keys include runner OS, job, lockfile/toolchain fingerprints, and commit SHA;
restore keys permit reuse from earlier commits. No `sccache` setup is present.
The release workflow builds locked release binaries for Linux x86_64, Windows
x64, macOS x64, and macOS ARM64, and defines checksum/provenance steps for
tagged releases.

For commit `502ad32e49e3803de4f22e40ea2af4c80bfd6d5d`, CI run
[50363106073](https://github.com/vass-css/vass/actions/runs/50363106073)
reported Check, Test, Documentation, both coverage jobs, Linux x64 build, and
Windows x64 build as successful. Both macOS build jobs were cancelled, so the
overall workflow concluded **failure**; this is not evidence of a macOS build
failure or a fully successful matrix.

## Docs, tests, artifacts, and known work

- The repository includes architecture, development, testing, coverage,
  quality, migration, and getting-started documentation.
- Tests are organized across Rust crate tests and repository fixtures; the CI
  Test job runs `cargo test --workspace --locked`.
- No release binaries or archives are tracked in Git. The same-commit Linux
  Actions artifact was downloaded and tested; details are in
  [the artifact report](./VASS_LINUX_ARTIFACT_REPORT.md).
- `gh release list` returned no published releases, and the repository had no
  open issues at audit time.
- Open PR [#7](https://github.com/vass-css/vass/pull/7) proposes production
  readiness work, including source maps and REPL work. It is not merged and
  was not treated as implemented evidence.
- The source-map module is a placeholder. The CLI reports source-map
  generation as unsupported. REPL and plugin management also report explicit
  not-implemented errors.
- The `vass init` template writes `source-map = true` even though source maps
  are unsupported. Its printed next step is `vass compile`, but compile
  requires an input path; running the printed command exits with code 2.
  CLI-source search found no `vass.toml` reader; the clean-install fixture
  checks that the file exists and compiles the generated stylesheet by
  explicit path. Treat config loading as unverified/unsupported.
- The README and existing production-readiness report explicitly state that
  VASS is not production-ready and that no public package/release is available.

## Audit conclusion

**PASS —** repository structure, profiles, workflows, artifacts, and known
gaps were inventoried.
**FAIL —** production readiness is not established: source maps, REPL, and
plugin management are incomplete; releases are unpublished; macOS jobs in the
current CI run were cancelled; and editor/browser distribution paths remain
outside this Linux CLI audit.

See the
[Linux CLI test report](./VASS_LINUX_CLI_TEST_REPORT.md),
[Windows/Linux comparison](./VASS_WINDOWS_LINUX_COMPARISON.md), and
[remaining-work roadmap](./VASS_REMAINING_ROADMAP.md).
