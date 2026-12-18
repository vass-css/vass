#!/usr/bin/env bash
# Fast, package-targeted development validation.
set -euo pipefail

package="${1:-vass}"

case "$package" in
  parser)
    cargo check -p vass-parser --locked
    ;;
  evaluator)
    cargo check -p vass-evaluator --locked
    ;;
  cli)
    cargo check -p vass --locked
    ;;
  *)
    cargo check -p "$package" --locked
    ;;
esac
