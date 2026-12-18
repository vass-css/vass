# Windows / Linux Evidence Comparison

**Comparison status:** **UNVERIFIED** for independent Windows reproduction.
Windows evidence below is user-provided; Linux evidence is independently
verified against the official downloaded artifact.

## Evidence provenance

- **Windows:** User-provided Windows 10 Pro x64 output, build
  `19045.6456`, VASS `1.0.0`, target `x86_64-pc-windows-msvc`. No Windows
  execution was possible in this Linux environment.
- **Linux:** Official Actions artifact for commit
  `502ad32e49e3803de4f22e40ea2af4c80bfd6d5d`, target
  `x86_64-unknown-linux-gnu`; provenance and checksums are in
  [the artifact report](./VASS_LINUX_ARTIFACT_REPORT.md).

## Feature comparison

| Feature | Windows | Linux | Overall |
| --- | --- | --- | --- |
| CLI startup, version, help, doctor | PASS — user-provided | PASS — artifact run and doctor passed | PASS for reported environments |
| Compile: expanded/compressed/minified | PASS — user-provided corrected fixture | PASS — `.vcss`, `.vass`, expanded, compressed, minified, stdout/file output | PASS for tested features |
| Invalid source diagnostics | Expected failure on malformed `main.vcss`; corrected fixture passed — user-provided | Expected nonzero and diagnostics for missing brace/parenthesis | PASS — rejection is correct |
| Build | PASS on corrected test source — user-provided | PASS for nested/multiple/duplicate-name and partial-failure scenarios | PASS for tested behavior |
| Check / lint | PASS on corrected source — user-provided | PASS for valid input; invalid input produced expected diagnostics | PASS for tested behavior |
| Watch | PASS — user-provided | PASS — two changes detected and clean shutdown | PASS for reported evidence |
| LSP | Startup, initialize, shutdown, clean exit PASS — user-provided | Full JSON-RPC lifecycle including diagnostics, completion, and hover PASS | PASS for tested operations |
| Statistics | PASS — user-provided | PASS | PASS |
| Source maps | NOT IMPLEMENTED; Windows probe exited 1 and created no files | NOT IMPLEMENTED; Linux probe exited 1 and created no file | NOT IMPLEMENTED |

## Windows fixture failure reconciliation

The first Windows script's `src/main.vcss` ended at
`background: var(--surface` and also omitted the closing `}` for `body`.
The reported `Expected ')'` and unclosed-block diagnostics were therefore
correct. The separate `components.vcss` built successfully, and the user's
later corrected fixture passed compile, compressed/minified output, check,
and stats. These observations do not indicate a Windows parser regression.

The Windows output showed mojibake in Unicode diagnostic decorations, while
the underlying error codes and messages were present. This is a console
encoding presentation issue in the supplied transcript; it was not
independently reproduced.

## Conclusion

No unexpected Linux failure corresponds to the reported Windows failures.
Normal compilation, directory builds, checking, watching, and LSP operations
have evidence on both platforms, but only Linux was independently run here.
Source maps are an expected cross-platform feature gap, not a platform
compatibility defect.
