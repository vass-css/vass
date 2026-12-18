#!/usr/bin/env bash
# Enforce independent LCOV coverage floors for VASS.
set -euo pipefail

mode="$1"
report="$2"

case "$mode" in
  line)
    minimum="$(printenv VASS_MIN_LINE_COVERAGE || printf '78')"
    ;;
  branch)
    minimum="$(printenv VASS_MIN_BRANCH_COVERAGE || printf '59')"
    ;;
  *)
    echo "usage: $0 {line|branch} <lcov-report>" >&2
    exit 2
    ;;
esac

if [[ -z "$report" || ! -f "$report" ]]; then
  echo "coverage report not found: $report" >&2
  exit 2
fi

if ! [[ "$minimum" =~ ^([0-9]|[1-9][0-9]|100)$ ]]; then
  echo "coverage threshold must be an integer from 0 to 100 (received: $minimum)" >&2
  exit 2
fi

awk -F '[:,]' -v mode="$mode" -v minimum="$minimum" '
  mode == "line" && $1 == "DA" {
    total++
    if (($3 + 0) > 0) covered++
  }
  mode == "branch" && $1 == "BRDA" {
    total++
    if ($5 != "-" && ($5 + 0) > 0) covered++
  }
  END {
    if (total == 0) {
      print "FAIL: report contains no " mode " coverage records" > "/dev/stderr"
      exit 2
    }
    percent = (covered * 100.0) / total
    printf "%s coverage: %.2f%% (%d/%d); required: %d%%\n", mode, percent, covered, total, minimum
    if ((covered * 100.0) + 0.000001 < (total * minimum)) {
      print "FAIL: coverage is below the configured threshold" > "/dev/stderr"
      exit 1
    }
  }
' "$report"
