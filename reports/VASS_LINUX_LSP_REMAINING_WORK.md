# VASS Linux LSP Audit — Remaining Work

This report tracks work identified by runtime testing of the checksum-verified Linux artifact from commit `502ad32e49e3803de4f22e40ea2af4c80bfd6d5d`. These findings are scoped to that artifact. No compiler/server source code was modified during the audit.

## P0 — Correctness and protocol behavior

### 1. Make LSP positions conform to UTF-16

**Status:** Confirmed failure. The server advertises `positionEncoding: "utf-16"` but reports a diagnostic start at character 32 where the expected UTF-16 position is 33 after Bengali text and `😀`. Hover and definition at the expected UTF-16 position also return `null`.

**Acceptance criteria**

- Convert between LSP UTF-16 code-unit positions and source byte offsets consistently at every boundary.
- Check diagnostics, completion, hover, and definition before and after Bengali, emoji/non-BMP characters, and mixed Unicode.
- Test positions on both sides of surrogate-pair characters and at line boundaries.
- Pass the regression cases captured in [test results](./VASS_LINUX_LSP_TEST_RESULTS.json) and retain them in focused unit/integration tests.

### 2. Reject stale document versions

**Status:** Confirmed failure. A version 4 full-text update sent after version 7 was applied and diagnosed.

**Acceptance criteria**

- Track each open document's version.
- Ignore or reject out-of-order `didChange` notifications without replacing the latest text or publishing diagnostics for stale content.
- Verify increasing versions still update diagnostics, multiple documents remain isolated, and close still clears diagnostics.

### 3. Validate request parameters and lifecycle

**Status:** Confirmed protocol failures.

- Hover with `params: null` or `{}` returned `result: null` instead of `-32602`.
- A second `initialize` after initialization succeeded instead of being rejected.

**Acceptance criteria**

- Validate required parameter object/field types before dispatch; return JSON-RPC `Invalid params` (`-32602`) for invalid values.
- Enforce the one-time initialize lifecycle and return `Invalid Request` (`-32600`) for a repeated initialize.
- Add tests for missing, null, wrong-type, and malformed nested fields across advertised handlers.

### 4. Handle malformed JSON according to the protocol

**Status:** Confirmed failure. Malformed JSON was logged and ignored; the process stayed alive and answered a subsequent request without returning a parse error.

**Acceptance criteria**

- Return a JSON-RPC parse-error response (`-32700`) when the framing allows a response, or explicitly document and test any required transport-close behavior.
- Ensure one malformed message does not corrupt framing or response IDs for following valid requests.
- Test invalid JSON values, truncated bodies, invalid UTF-8, and malformed headers separately.

## P1 — Improve advertised language features

### 5. Make completion context-aware

**Status:** Partial. VASS variable/module/at-rule candidates were returned, but property/value/custom-property probes received the same 99-entry VASS-oriented candidate list. `block` and `--brand` were absent.

**Acceptance criteria**

- Separate VASS symbols and at-rules from CSS property, value, and custom-property candidates.
- Filter candidates by syntactic context and typed prefix.
- Test valid candidates and ensure unrelated categories are not returned for property, value, custom-property, and module-member positions.

### 6. Decide CSS custom-property navigation scope

**Status:** Partial / scope decision needed. VASS variable definitions resolved in both syntaxes; `var(--brand)` returned no definition.

**Acceptance criteria**

- Decide whether CSS custom-property definition lookup is a supported goal.
- If supported, index declarations and resolve references with correct ranges, including Unicode.
- If not supported, keep it out of advertised claims and document the limitation.

### 7. Determine multi-diagnostic expectations

**Status:** Partial. The document with two undefined variables published one diagnostic.

**Acceptance criteria**

- Decide whether analysis is intentionally fail-fast or should aggregate independent errors.
- Add a test with multiple independent errors and assert the chosen behavior.
- If aggregating, report stable codes/ranges for all independent errors without emitting cascaded duplicates.

## P2 — Define and validate LSP product scope

The artifact does not advertise or implement matching handlers for references, workspace symbols, range formatting, rename, signature help, document highlights, folding/selection ranges, declaration/type-definition/implementation, semantic tokens, pull diagnostics, execute-command, or workspace capabilities.

**Status:** Not advertised; not automatically a defect.

**Acceptance criteria**

- Product owners decide which capabilities are in scope.
- For selected capabilities, implement the handler, advertise it only when usable, and add request/response tests.
- Keep unimplemented capabilities absent from the initialize response.

Other useful follow-up validation:

- Test formatting on larger documents, line endings, Unicode ranges, and repeated application; this audit verified idempotency only for small representative `.vcss` and `.vass` inputs.
- Add an end-to-end VS Code extension-host test for launch configuration, document sync, diagnostics, completion, hover, formatting, and shutdown.
- Decide whether save notifications should remain unadvertised/no-op or become a supported synchronization feature.
- Preserve the full raw exchange for malformed, stale, and Unicode regression cases.

## P3 — Expand platform evidence

**Status:** Unverified outside the tested official Ubuntu GNU/Linux x86_64 artifact.

**Acceptance criteria**

- Test a Windows artifact with independently verified commit and executable hash.
- Recover and validate macOS x64 and ARM64 build/test jobs.
- Investigate musl and minimum-glibc compatibility separately.
- Repeat the same LSP regression suite on each supported target and report each target independently.

## Baseline and completion reporting

The audit recorded **28 result rows**: 17 PASS, 3 PARTIAL, 7 FAIL, and 1 UNVERIFIED. The rows include both focused assertions and aggregate checks; they are not a single project-progress score. Six distinct behavior categories failed, and the negative-test aggregate is an additional failing row.

The raw, reproducible evidence is linked from the [Linux LSP test report](./VASS_LINUX_LSP_TEST_REPORT.md), with full protocol traffic in [VASS_LINUX_LSP_RAW_LOG.txt](./VASS_LINUX_LSP_RAW_LOG.txt) and machine-readable outcomes in [VASS_LINUX_LSP_TEST_RESULTS.json](./VASS_LINUX_LSP_TEST_RESULTS.json).
