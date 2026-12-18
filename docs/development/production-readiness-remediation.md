# Production Readiness Remediation

**Status: IN PROGRESS — NOT YET VERIFIED FOR PRODUCTION**

This document tracks implementation work and evidence required to clear the previously reported production-readiness blockers. It does not convert unverified work into a PASS.

## Implementation changes in this branch

| Area | Change | Evidence state |
| --- | --- | --- |
| Source maps | Added Source Map v3 sidecar generation and the `--source-map` compiler path. Mappings are line-level and single-source: file-backed `@use`/`@forward` and all `@import` inputs are rejected until the CSS AST retains source-file origins and columns. | IN PROGRESS — CI required |
| Interactive REPL | Added braced and indented input modes, persistent session source, prelude loading, and REPL commands. | IN PROGRESS — CI required |
| Plugin scope | Removed the non-functional plugin-management CLI surface. The reserved prototype crate is not linked into the CLI and is outside VASS 1.x scope. | SCOPE DECISION — no plugin runtime is claimed |
| Coverage | Added LCOV threshold enforcement: 78% line and 59% branch coverage. | IN PROGRESS — coverage jobs required |
| WASM browser runtime | Added browser-target wasm-bindgen tests and a headless Chrome CI job. | IN PROGRESS — browser CI required |
| VS Code runtime | Added extension-host tests for activation, language registration, LSP diagnostics, and formatting. Corrected the extension identifier used by format-on-save. | IN PROGRESS — VS Code CI required |
| npm distribution | Added a tag-triggered npm publish job with provenance. It requires the repository secret `NPM_TOKEN` and npm package publishing rights. | BLOCKED — secret/ownership required |
| GitHub Release | Existing tag-triggered release workflow builds platform artifacts, checksums, and provenance. | BLOCKED — a verified version tag and successful workflow run required |

## Verification gates

Before production use, all of the following must be true:

1. Stable formatting, Clippy, workspace check, full tests, and documentation build pass.
2. 78% line and 59% branch coverage floors pass on the exact release commit.
3. Linux, Windows x64, macOS x64, and macOS ARM64 release builds pass.
4. Headless Chrome WASM runtime tests pass.
5. VS Code extension-host tests start the real VASS LSP process and verify diagnostics and formatting.
6. The npm tag workflow publishes the exact matching version and the package can be installed and executed on every declared npm target.
7. A GitHub Release exists for the same tag, with verified SHA-256 checksums and build provenance.
8. Unsupported features are either implemented and tested or explicitly excluded from the supported product scope.

## External actions still required

- Configure the GitHub repository secret `NPM_TOKEN` with publish access to the `vass-css` npm package.
- After the remediation branch is reviewed, merge it and create the matching version tag. The release workflow then creates the GitHub Release and invokes npm publication.
- Verify the release artifacts and install the published npm package on Linux x64, Windows x64, macOS x64, and macOS ARM64.

**Until all gates above have successful evidence, the project remains NOT PRODUCTION READY.**
