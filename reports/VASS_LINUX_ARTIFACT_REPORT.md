# Official Linux Artifact Verification

**Status:** **PASS** for the same-commit Linux x86_64 artifact and its runtime
smoke tests. The enclosing CI run was not wholly successful because its two
macOS matrix jobs were cancelled.

## Provenance

| Property | Verified value |
| --- | --- |
| Repository | `vass-css/vass` |
| Workflow run | [50363106073](https://github.com/vass-css/vass/actions/runs/50363106073) |
| Commit | `502ad32e49e3803de4f22e40ea2af4c80bfd6d5d` |
| Artifact name / target | `vass-x86_64-unknown-linux-gnu` |
| Artifact ID | `17256276788` |
| Artifact size | 1,795,068 bytes |
| Artifact SHA-256 (GitHub API) | `761281c893d2b21826ec74da09962491015aa3eb4d59101aa86589f4f434a93b` |
| Archive SHA-256 (downloaded independently) | Same value; matched exactly |
| Linux build job | Success |
| Overall workflow | Failure because both macOS jobs were cancelled |

The archived artifact passed `unzip -t`. Its contents included `vass`,
`vass-lsp-server`, and their Cargo dependency files. No source build was used
as a substitute for the downloaded artifact.

The captured API metadata, workflow job states, artifact digest, and executable
hashes are preserved in
[the artifact metadata log](./evidence/official-linux-artifact-metadata.txt).

| Executable | SHA-256 |
| --- | --- |
| `vass` | `a964c9872abdead8e0ee2a42af83372a1e625cdc61e7043b714dbedf46c75bb1` |
| `vass-lsp-server` | `79a484643f98734b20cd6e0cf01326ce20d1c597ac278a290fc041d72beba2df` |

The target triple and release profile are established by the successful
workflow job's `cargo build --release --target x86_64-unknown-linux-gnu
--locked` command, the artifact name, the Cargo release profile, and the
binary's own `version` output.

## Runtime environment and dependencies

The artifact was executed on Ubuntu 24.04.5 LTS, x86_64, in the Linux
environment recorded in
[the exact environment log](./evidence/official-linux-environment.txt).
Both executables are stripped, dynamically linked 64-bit x86-64 ELF PIE
binaries using `/lib64/ld-linux-x86-64.so.2`. `ldd` resolved `libgcc_s.so.1`,
`libm.so.6`, and `libc.so.6`; no missing dependencies were reported.

Commands verified on the downloaded `vass` binary:

- `./vass --version` → `vass 1.0.0`
- `./vass version` → `platform: linux/x86_64`, `profile: release`
- `./vass --help` → complete command listing
- `./vass doctor` → `all checks passed`

The standalone LSP executable's version command also passed. Exact command
help and environment output are preserved in
[command help](./evidence/official-linux-command-help.txt) and
[environment evidence](./evidence/official-linux-environment.txt).

## Scope and limits

This verifies the official `x86_64-unknown-linux-gnu` artifact on Ubuntu
24.04.5, not a musl build, every Linux distribution, or the minimum glibc
version. No GitHub Release asset was available; this was a workflow artifact.
The current workflow's Check, Test, Documentation, coverage, Linux, and
Windows jobs succeeded, but the cancelled macOS jobs prevent an overall
successful matrix claim.
