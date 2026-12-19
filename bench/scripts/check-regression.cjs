#!/usr/bin/env node
"use strict";

const fs = require("node:fs");

const RESULT_PATTERN =
  /^VASS_BENCH_RESULT name=([a-z0-9_]+) median_ns=(\d+) samples=(\d+) iterations=(\d+)$/gm;

function parseResults(text, label) {
  const results = new Map();
  for (const match of text.matchAll(RESULT_PATTERN)) {
    const [, name, medianText, samplesText, iterationsText] = match;
    const medianNs = Number(medianText);
    const samples = Number(samplesText);
    const iterations = Number(iterationsText);
    if (!Number.isSafeInteger(medianNs) || medianNs <= 0) {
      throw new Error(`${label}: invalid median for ${name}`);
    }
    if (samples < 3 || iterations < 1) {
      throw new Error(`${label}: insufficient measurement samples for ${name}`);
    }
    if (results.has(name)) {
      throw new Error(`${label}: duplicate benchmark result ${name}`);
    }
    results.set(name, { medianNs, samples, iterations });
  }
  if (results.size === 0) {
    throw new Error(`${label}: no VASS_BENCH_RESULT records were found`);
  }
  return results;
}

function compareResults(baseline, candidate, maxRegressionPercent = 25) {
  if (!Number.isFinite(maxRegressionPercent) || maxRegressionPercent < 0) {
    throw new Error("MAX_REGRESSION_PERCENT must be a non-negative number");
  }
  const baselineNames = [...baseline.keys()].sort();
  const candidateNames = [...candidate.keys()].sort();
  if (baselineNames.join("\n") !== candidateNames.join("\n")) {
    throw new Error(
      `benchmark cases differ; baseline=[${baselineNames.join(", ")}], candidate=[${candidateNames.join(", ")}]`,
    );
  }

  return baselineNames.map((name) => {
    const before = baseline.get(name).medianNs;
    const after = candidate.get(name).medianNs;
    const changePercent = ((after - before) / before) * 100;
    return {
      name,
      baselineNs: before,
      candidateNs: after,
      changePercent,
      passed: changePercent <= maxRegressionPercent,
    };
  });
}

function main() {
  const [baselinePath, candidatePath] = process.argv.slice(2);
  if (!baselinePath || !candidatePath) {
    throw new Error(
      "Usage: node check-regression.cjs <baseline-output> <candidate-output>",
    );
  }
  const maxRegressionPercent = Number(process.env.MAX_REGRESSION_PERCENT || "25");
  const baseline = parseResults(
    fs.readFileSync(baselinePath, "utf8"),
    "base revision",
  );
  const candidate = parseResults(
    fs.readFileSync(candidatePath, "utf8"),
    "candidate revision",
  );
  const comparisons = compareResults(baseline, candidate, maxRegressionPercent);

  console.log(`Benchmark regression budget: ${maxRegressionPercent}%`);
  for (const item of comparisons) {
    const change = item.changePercent >= 0
      ? `+${item.changePercent.toFixed(1)}%`
      : `${item.changePercent.toFixed(1)}%`;
    const status = item.passed ? "PASS" : "FAIL";
    console.log(
      `${status} ${item.name}: base=${item.baselineNs}ns candidate=${item.candidateNs}ns change=${change}`,
    );
  }
  if (comparisons.some((item) => !item.passed)) {
    process.exitCode = 1;
  }
}

if (require.main === module) {
  try {
    main();
  } catch (error) {
    console.error(`benchmark check: ${error.message}`);
    process.exitCode = 1;
  }
}

module.exports = { compareResults, parseResults };
