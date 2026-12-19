#!/usr/bin/env node
"use strict";

const assert = require("node:assert/strict");
const fs = require("node:fs");
const { SourceMapConsumer } = require("source-map-js");

function generatedLocation(css, selector) {
  const lines = css.split("\n");
  const lineIndex = lines.findIndex((line) => line.includes(selector));
  assert.notEqual(lineIndex, -1, `generated CSS is missing ${selector}`);
  return { line: lineIndex + 1, column: lines[lineIndex].indexOf(selector) };
}

async function main() {
  const [mapPath, cssPath, tokenPath, forwarderPath, legacyPath, entryPath] = process.argv.slice(2);
  assert.ok(
    mapPath && cssPath && tokenPath && forwarderPath && legacyPath && entryPath,
    "usage: verify-multi-source-map-consumer.cjs <map> <css> <tokens> <forwarder> <legacy> <entry>",
  );

  const map = JSON.parse(fs.readFileSync(mapPath, "utf8"));
  const css = fs.readFileSync(cssPath, "utf8");
  const expected = [
    { selector: ".token", file: tokenPath, line: 2 },
    { selector: ".forwarded", file: forwarderPath, line: 2 },
    { selector: ".legacy", file: legacyPath, line: 1 },
    { selector: ".main", file: entryPath, line: 3 },
  ];

  assert.equal(map.version, 3, "the map must use Source Map v3");
  assert.equal(map.sources.length, 4, "all contributing files must be present");
  assert.equal(map.sourcesContent.length, 4, "each source must embed its content");
  assert.ok(map.mappings.length > 0, "the map must contain mapping segments");

  const consumer = new SourceMapConsumer(map);
  try {
    assert.equal(consumer.hasContentsOfAllSources(), true);
    const mappedSources = new Set();
    consumer.eachMapping((mapping) => {
      if (mapping.originalLine !== null) mappedSources.add(mapping.source);
    });
    assert.equal(mappedSources.size, 4, "all four sources must own decoded mappings");

    for (const item of expected) {
      const originalText = fs.readFileSync(item.file, "utf8");
      const location = generatedLocation(css, item.selector);
      const original = consumer.originalPositionFor(location);
      assert.ok(original.source, `${item.selector} must resolve to a source file`);
      assert.ok(
        original.source.endsWith(item.file.split("/").slice(-2).join("/")),
        `${item.selector} resolved to unexpected source ${original.source}`,
      );
      assert.equal(
        original.line,
        item.line,
        `${item.selector} must map to original line ${item.line}`,
      );
      assert.equal(consumer.sourceContentFor(original.source), originalText);
    }
  } finally {
    consumer.destroy?.();
  }

  process.stdout.write(
    "PASS: independent source-map-js consumer resolved @use, @forward, @import, and entry selectors to four original files\n",
  );
}

main().catch((error) => {
  process.stderr.write(`${error.stack || error}\n`);
  process.exitCode = 1;
});
