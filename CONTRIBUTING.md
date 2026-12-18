# Contributing to VASS

Thanks for helping improve VASS. Bug reports, focused fixes, tests, and clear
documentation are all welcome.

## Set up the project

Install Git and the Rust toolchain selected by [`rust-toolchain.toml`](rust-toolchain.toml).
The workspace declares Rust 1.99 as its minimum supported version and uses
`rustfmt` and `clippy`.

```sh
git clone https://github.com/vass-css/vass.git
cd vass
cargo check -p vass --locked
cargo run -p vass -- --help
```

## Make a change

- Keep changes focused and preserve existing compiler behavior unless the
  change explicitly addresses a behavior bug.
- Add or update a focused regression test for behavior changes.
- Update user-facing documentation when behavior, commands, or supported
  features change.
- Do not add dependencies without a concrete need; avoid unrelated lockfile
  changes.
- Never commit credentials, private data, or generated build artifacts.

For a quick compile check, validate only the affected crate and its dependency
graph:

```sh
./scripts/dev-check.sh parser
./scripts/dev-check.sh evaluator
./scripts/dev-check.sh cli
```

Run the relevant crate tests before submitting:

```sh
cargo test -p vass-parser --locked
cargo test -p vass-evaluator --locked
cargo test -p vass --locked
```

## Validate before submitting

The complete project verification command is:

```sh
./scripts/verify.sh
```

It runs `cargo fmt --all -- --check`, workspace Clippy with warnings denied,
workspace checking, and `cargo test --workspace --locked`. Include the exact
commands you ran and their results in your pull request description; if a check
could not be run, say why.

## Open a pull request

Describe the problem, the approach, and any behavior or compatibility impact.
Link related issues, summarize the tests and documentation updated, and keep the
pull request focused enough to review. Follow the [Code of Conduct](CODE_OF_CONDUCT.md).

For security-sensitive reports, follow [SECURITY.md](SECURITY.md) rather than
posting details in a public issue.
