# Production Readiness Remediation

**Status: IN PROGRESS — NOT YET VERIFIED FOR PRODUCTION**

This document tracks implementation work and evidence required to clear the previously reported production-readiness blockers. It does not convert unverified work into a PASS.

## Implementation changes in this branch

| Area | Change | Evidence state |
| --- | --- | --- |
| Source maps | Added Source Map v3 sidecar generation and the `--source-map` compiler path. Mappings are line-level and single-source; file-backed `@use`/`@forward` and all `@import` inputs are rejected. Independent `source-map-js` validation passed for a nested Unicode fixture. | PASS for documented scope; column and multi-source parity remain unimplemented |
| Interactive REPL | Added braced and indented input modes, persistent session source, prelude loading, reset/help/quit commands, and error recovery. CLI subprocess tests pass. | PASS for tested flows |
| Plugin scope | Removed the non-functional plugin-management CLI surface. The reserved prototype crate is not linked into the CLI and is outside VASS 1.x scope. | SCOPE DECISION — no plugin runtime is claimed |
| Coverage | LCOV thresholds: 78% line and 59% branch. Exact-head results: 78.21% line (9,759/12,478) and 65.66% branch (2,633/4,010). | PASS — CI run 50400319346 |
| WASM browser runtime | Browser-target wasm-bindgen tests run in headless Chrome. | PASS — CI run 50400319346 |
| VS Code runtime | Extension-host tests verify activation, language registration, real-server diagnostics, and formatting. Corrected the extension identifier used by format-on-save. | PASS — CI run 50400319346 |
| npm distribution | Added a tag-triggered npm publish job with provenance. It requires the repository secret `NPM_TOKEN` and npm package publishing rights. | BLOCKED — secret/ownership required |
| GitHub Release | Existing tag-triggered release workflow builds platform artifacts, checksums, and provenance. | BLOCKED — a verified version tag and successful workflow run required |

## Verification gates

Before production use, all of the following must be true:

1. Stable formatting, Clippy, workspace check, full tests, documentation build, and Security Audit pass on PR head `d9f53318`.
2. 78% line and 59% branch coverage floors pass on PR head `d9f53318`.
3. Linux, Windows x64, macOS x64, and macOS ARM64 builds pass on PR head `d9f53318`.
4. Headless Chrome WASM runtime tests pass.
5. VS Code extension-host tests start the real VASS LSP process and verify diagnostics and formatting.
6. The npm tag workflow must publish the exact matching version and the package must be installed and executed on every declared npm target.
7. A GitHub Release must exist for the same tag, with verified SHA-256 checksums and build provenance.
8. Remaining unsupported Source Map precision/platform cases and all other feature limits must be implemented or formally accepted in the supported product scope.

## External actions still required

- Configure the GitHub repository secret `NPM_TOKEN` with publish access to the `vass-css` npm package.
- After the remediation branch is reviewed, merge it and create the matching version tag. The release workflow then creates the GitHub Release and invokes npm publication.
- Verify the release artifacts and install the published npm package on Linux x64, Windows x64, macOS x64, and macOS ARM64.

**CI remediation gates 1–5 pass on PR head `d9f53318`. Publication and verification gates 6–8 remain open; the project remains NOT PRODUCTION READY.**
