# VASS Linux Language Server Audit

**Audit date:** 2026-12-18

**Result:** **PARTIAL — core language-server behavior is functional, but protocol and Unicode-position defects were reproduced.**

**Scope:** Runtime tests of the downloaded official Linux artifact only. No local Cargo build or production-code change was used for this audit.

## Artifact and environment

| Property | Verified value |
|---|---|
| Repository / workflow | [`vass-css/vass`, run 50363106073](https://github.com/vass-css/vass/actions/runs/50363106073) |
| Commit | `502ad32e49e3803de4f22e40ea2af4c80bfd6d5d` |
| Artifact | `vass-x86_64-unknown-linux-gnu`, ID `17256276788` |
| Archive size / SHA-256 | 1,795,068 bytes / `761281c893d2b21826ec74da09962491015aa3eb4d59101aa86589f4f434a93b` |
| LSP executable SHA-256 | `79a484643f98734b20cd6e0cf01326ce20d1c597ac278a290fc041d72beba2df` |
| CLI executable SHA-256 | `a964c9872abdead8e0ee2a42af83372a1e625cdc61e7043b714dbedf46c75bb1` |
| Runtime | Ubuntu 24.04.5 LTS, x86_64; dynamically linked x86-64 ELF |
| Resolved runtime libraries | `libgcc_s.so.1`, `libm.so.6`, `libc.so.6` |
| Artifact integrity | Downloaded archive hash matched the GitHub API checksum; `unzip -t` passed |

This is a GitHub Actions workflow artifact, not a GitHub Release asset. The Linux build job succeeded in this run; both macOS matrix jobs were cancelled, so the overall workflow did not succeed. Results below establish behavior only for this GNU/Linux x86_64 artifact and do not establish Windows, macOS, musl, or other-distribution compatibility.

## Test method and reports

The reusable [Python harness](../tests/lsp/scripts/linux-lsp-test.py) drives the standalone executable over stdio using JSON-RPC `Content-Length` framing. It verifies the archive, CLI, and server hashes before testing; reads and records raw frames and stderr; uses request timeouts; and writes structured results. The test corpus is in [tests/lsp/fixtures](../tests/lsp/fixtures).

Reproduction command from the repository root:

```bash
python3 tests/lsp/scripts/linux-lsp-test.py \
  --server /tmp/vass-audit/artifacts/linux/vass-lsp-server \
  --cli /tmp/vass-audit/artifacts/linux/vass \
  --archive /tmp/vass-audit/linux-artifact-api.zip \
  --output reports \
  --timeout 5
```

The output contains 28 recorded result rows: **17 PASS, 3 PARTIAL, 7 FAIL, and 1 UNVERIFIED**. Some rows are focused assertions plus aggregate rows, so this is a test-result tally—not a feature-completion percentage. Six distinct behavior categories failed; one aggregate negative-test row also fails because it includes two of those failures.

- [Captured capabilities and matrix](./VASS_LINUX_LSP_CAPABILITIES.json)
- [Structured results and evidence](./VASS_LINUX_LSP_TEST_RESULTS.json)
- [Raw request/response frames, stderr, and environment commands](./VASS_LINUX_LSP_RAW_LOG.txt)
- [Remaining work and acceptance criteria](./VASS_LINUX_LSP_REMAINING_WORK.md)

## Initialize response and advertised surface

The artifact returned server name/version `vass-lsp-server` / `1.0.0`, `positionEncoding: "utf-16"`, and these capabilities:

```json
{
  "codeActionProvider": true,
  "completionProvider": {
    "resolveProvider": false,
    "triggerCharacters": ["$", ".", "@", "-"]
  },
  "definitionProvider": true,
  "documentFormattingProvider": true,
  "documentSymbolProvider": true,
  "hoverProvider": true,
  "positionEncoding": "utf-16",
  "textDocumentSync": {
    "change": 1,
    "openClose": true
  }
}
```

No protocol-version field is returned. `textDocumentSync.change: 1` advertises full-document synchronization. The server does not advertise save notifications, pull diagnostics, references, workspace symbols, range formatting, rename, signature help, document highlights, folding/selection ranges, semantic tokens, or workspace capabilities. The complete matrix also records source-dispatch inspection for unadvertised methods; those methods were not sent as if they were supported.

The extension manifest identifies the language IDs as `vass` and `vcss` and launches `vass lsp --stdio` ([VS Code manifest](../editors/vscode/package.json)). This audit exercised the standalone server directly; it is not a VS Code extension-host end-to-end test.

## Verified behavior

| Area | Result and boundary |
|---|---|
| Startup/version | Standalone `--version` passed. Standalone `--help` is not supported and prints usage with exit code 2; `vass lsp --help` passed. |
| Lifecycle | `initialize` → `initialized` → `shutdown` → `exit` returned valid responses and exited 0. A request before initialization returned `-32002`; exit without shutdown returned 1. |
| Diagnostics | Valid and invalid `.vcss` and `.vass` documents were opened. Invalid documents published an error diagnostic; correcting the contents and closing the document cleared diagnostics. |
| Synchronization | Full-text changes, two open documents, a 128,024-byte document, an empty document, three rapid changes, and percent-encoded paths containing spaces and Bengali characters were processed. |
| VASS completion | Local variables, at-rules, built-in module members, and `@use` module names were returned in the tested `.vcss` and `.vass` contexts. |
| Hover / definition | VASS variable and built-in function hovers returned content; VASS variable definitions resolved to the declaration in both syntax modes. |
| Document symbols | `.card` document symbols were returned for both syntax modes. |
| Formatting | Full-document formatting returned edits for both `.vcss` and `.vass`; formatting was idempotent in the tested inputs. |
| Code actions | A real missing-module diagnostic produced a quick-fix action and workspace edit. |
| JSON-RPC unknown method | Returned `-32601` as expected. |
| Invalid transport header | Invalid `Content-Length` terminated the server with non-zero status. |

Relevant implementation for comparison: [server dispatch and capabilities](../crates/vass-lsp/src/server.rs), [diagnostics](../crates/vass-lsp/src/diag.rs), [completion and hover](../crates/vass-lsp/src/completion.rs), [analysis and symbol index](../crates/vass-lsp/src/analysis.rs), and [JSON-RPC framing](../crates/vass-lsp/src/rpc.rs).

## Confirmed failures and partial results

| Finding | Runtime evidence | Impact |
|---|---|---|
| UTF-16 diagnostic columns are wrong after a non-BMP character | The server advertises UTF-16. For an undefined variable after Bengali text and `😀`, expected start was line 0, character 33; diagnostic reported character 32. | Editor diagnostic underline can be misplaced for Unicode text containing surrogate-pair characters. |
| UTF-16 hover and definition positions fail after Bengali and `😀` | Requests at the correctly computed UTF-16 position returned `null` for both hover and definition. | Symbol navigation is unreliable in affected Unicode positions. |
| Stale document versions are applied | Version 7 contained valid source; a later-arriving version 4 full-text change was accepted and published an undefined-variable diagnostic. | Older client updates can overwrite newer editor contents. |
| Invalid parameters return `null` rather than an error | Hover requests with `params: null` and `{}` each received a successful `result: null`, not JSON-RPC `-32602`. | Malformed request parameters are indistinguishable from a valid no-result response. |
| Repeated `initialize` is accepted | A second initialize request after initialization returned a fresh successful capability response, not an invalid-request error. | Lifecycle state does not enforce one-time initialization. |
| Malformed JSON is logged and ignored | Malformed JSON produced a stderr parse log; the process stayed alive and answered a subsequent initialize. No parse-error response was emitted. | Client receives no JSON-RPC error for malformed request payloads. |
| CSS-context completion is incomplete / not context-filtered | VASS symbols and at-rules were returned in property, value, and custom-property probes. The expected CSS value `block` and custom property `--brand` were absent; the same 99-item candidate set was returned across those contexts. | Completion is useful for VASS symbols but incomplete for ordinary CSS context completion. |
| Multiple-error coverage is partial | One document containing two undefined variables published one diagnostic. | The test does not establish multi-error aggregation; whether a broader diagnostic strategy is intended remains to be decided. |
| CSS custom-property definition lookup is not verified | A definition request on `var(--brand)` returned `null`; VASS variable navigation passed. | Keep this separate from VASS variable definition support. |

The Unicode behavior is consistent with the tested paths in [analysis](../crates/vass-lsp/src/analysis.rs) and [diagnostic span conversion](../crates/vass-lsp/src/diag.rs) not converting all source positions to UTF-16 code units. The parameter and malformed-message observations are reflected in [request dispatch](../crates/vass-lsp/src/server.rs) and [transport parsing](../crates/vass-lsp/src/rpc.rs). No production files were changed as part of this audit.

## Unsupported and unverified scope

- **Not advertised / no matching request handler found:** references, workspace symbols, range formatting, rename, signature help, highlights, folding/selection ranges, declaration/type-definition/implementation, semantic tokens, pull diagnostics, execute-command, and workspace capabilities. These are not test failures for advertised capabilities; they are absent from this artifact's reported surface.
- **Unverified:** EOF immediately after shutdown without `exit` returned 0. The audit records the observation but assigns no normative pass/fail expectation.
- **Not tested here:** Windows/macOS runtime parity, musl, minimum glibc, full VS Code integration, advanced editor workflows, incremental synchronization (the server advertises full sync), broad filesystem/path edge cases, and performance under realistic editing loads.
- **Save:** `didSave` was sent as a probe and produced no message; it is not advertised and the handler is a no-op.

For protocol expectations, consult the [Language Server Protocol specification](https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/) and [JSON-RPC 2.0 specification](https://www.jsonrpc.org/specification). A successful server start or initialize response alone does not establish completion of every advertised handler.

## Conclusion

The official Linux binary provides working baseline LSP startup, document diagnostics, VASS-oriented completion/hover/definition, symbols, formatting, and a quick fix in the tested cases. It is **not fully protocol- or Unicode-position-validated**: stale versions, UTF-16 source positions, malformed/missing parameters, duplicate initialization, and malformed JSON need remediation and regression tests before claiming robust editor compatibility. See the [prioritized remaining-work report](./VASS_LINUX_LSP_REMAINING_WORK.md).
