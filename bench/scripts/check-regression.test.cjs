"use strict";

const assert = require("node:assert/strict");
const test = require("node:test");

const { compareResults, parseResults } = require("./check-regression.cjs");

function record(name, medianNs) {
  return `VASS_BENCH_RESULT name=${name} median_ns=${medianNs} samples=9 iterations=20000`;
}

test("parses all repeated benchmark records", () => {
  const parsed = parseResults(
    [record("parse_braced_small", 100), record("full_pipeline_compressed_small", 200)].join("\n"),
    "fixture",
  );
  assert.equal(parsed.size, 2);
  assert.equal(parsed.get("parse_braced_small").medianNs, 100);
});

test("accepts improvements and regressions within the configured budget", () => {
  const baseline = parseResults(record("parse_braced_small", 100), "base");
  const candidate = parseResults(record("parse_braced_small", 140), "candidate");
  const [comparison] = compareResults(baseline, candidate, 25);
  assert.equal(comparison.passed, true);
  assert.equal(comparison.changePercent, 20);
});

test("rejects regressions above the configured budget", () => {
  const baseline = parseResults(record("parse_braced_small", 100), "base");
  const candidate = parseResults(record("parse_braced_small", 151), "candidate");
  const [comparison] = compareResults(baseline, candidate, 50);
  assert.equal(comparison.passed, false);
});

test("rejects mismatched benchmark cases", () => {
  const baseline = parseResults(record("parse_braced_small", 100), "base");
  const candidate = parseResults(record("full_pipeline_compressed_small", 100), "candidate");
  assert.throws(() => compareResults(baseline, candidate), /benchmark cases differ/);
});

test("rejects empty and malformed measurements", () => {
  assert.throws(() => parseResults("benchmark did not run", "fixture"), /no VASS_BENCH_RESULT/);
  assert.throws(
    () => parseResults("VASS_BENCH_RESULT name=bad median_ns=0 samples=9 iterations=20000", "fixture"),
    /invalid median/,
  );
});
