# VASS Remaining Work Roadmap

**Roadmap status:** **BLOCKED** from declaring production readiness.
The repository audit is complete; feature implementation is intentionally
separate from this evidence report.

## Priority 0 — Correct the project scaffold

1. Change the `vass init` printed next step to include the generated input
   path (and output path if appropriate). Today it prints `vass compile`,
   which exits 2 because `<INPUT>` is required.
2. Remove or accurately gate `source-map = true` in generated `vass.toml`
   while source maps are unsupported.
3. Decide whether `vass.toml` is a supported CLI configuration file. The
   template writes it, but repository search found no CLI reader; either
   implement and test configuration loading or stop presenting it as active
   configuration.
4. Validate both generated project templates from the exact printed next
   steps, not only by manually invoking `vass build`.

## Priority 1 — Resolve incomplete CLI features

1. **Source maps:** implement the documented source-map behavior only after
   confirming output format, mapping granularity, path handling, and
   validation requirements. Current `--source-map` exits 1 and emits no map.
2. **REPL:** implement interactive input, error recovery, EOF/exit handling,
   and tests, or remove/defer the advertised command.
3. **Plugins:** establish the supported plugin scope and security model, then
   implement it; otherwise keep the command explicitly unsupported or remove
   it from the advertised CLI.
4. Review the open remediation proposal [#7](https://github.com/vass-css/vass/pull/7)
   before duplicating its work; it is open and not merged at this audit
   revision.

## Priority 2 — Complete distribution and platform evidence

1. Re-run the current commit's macOS x64 and ARM64 build jobs; both were
   cancelled in run 50363106073. Require a fully successful platform matrix
   before claiming cross-platform release verification.
2. Publish a tagged GitHub Release, then test downloaded archives,
   checksums, and provenance on each target.
3. If npm distribution is in scope, configure publication credentials and
   test real registry installation and post-install binary selection; package
   packing alone is not publication evidence.
4. Independently run the Windows functional suite and preserve the exact
   Windows artifact hash, command logs, and corrected fixtures.
5. Add or run browser/WASM and VS Code extension-host tests against real
   runtime environments; current evidence does not establish those paths.

## Priority 3 — Keep correctness evidence current

- Preserve strict formatting, Clippy, workspace checks, and
  `cargo test --workspace --locked`.
- Review coverage results and decide whether to establish explicit coverage
  floors; current documentation says no project threshold is declared.
- Maintain pinned GitHub Actions revisions and periodically review updates.
- Track artifact provenance and runtime dependencies for every release target.

## Exit criteria

Production readiness remains **FAIL** until incomplete advertised features
are implemented or removed from the supported scope, scaffold instructions
are valid, releases are published and verified, and the missing platform/
integration paths have passing evidence. Source-map implementation has not
been performed as part of this audit.
