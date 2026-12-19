#!/usr/bin/env node
"use strict";

const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const { SourceMapConsumer } = require("source-map-js");

async function main() {
  const [mapPath, cssPath, sourcePath] = process.argv.slice(2);
  assert.ok(mapPath && cssPath && sourcePath, "usage: verify-source-map-consumer.cjs <map> <css> <source>");

  const rawMap = JSON.parse(fs.readFileSync(mapPath, "utf8"));
  const css = fs.readFileSync(cssPath, "utf8");
  const source = fs.readFileSync(sourcePath, "utf8");

  assert.equal(rawMap.version, 3, "the map must use Source Map v3");
  assert.ok(Array.isArray(rawMap.sources) && rawMap.sources.length === 1);
  assert.equal(rawMap.sourcesContent?.[0], source, "embedded source must match the original file");
  assert.ok(rawMap.mappings.length > 0, "the map must contain generated mappings");

  const reference = css.match(/\/\*# sourceMappingURL=([^\s*]+) \*\//);
  assert.ok(reference, "compiled CSS must contain a sourceMappingURL comment");
  assert.equal(
    decodeURIComponent(reference[1]),
    path.basename(mapPath),
    "sourceMappingURL must reference the generated sidecar"
  );

  // source-map-js is an independent implementation of the Source Map
  // consumer API. Construction parses and validates the VLQ mapping stream.
  const consumer = new SourceMapConsumer(rawMap);
  try {
    assert.equal(consumer.hasContentsOfAllSources(), true);
    const mappings = [];
    consumer.eachMapping((mapping) => {
      if (mapping.originalLine !== null) mappings.push(mapping);
    });
    assert.ok(mappings.length > 0, "the independent consumer must decode mappings");

    // The generated CSS has a synthetic UTF-8 charset line. The first actual
    // selector line must still resolve to the first source line.
    const original = consumer.originalPositionFor({ line: 2, column: 0 });
    assert.ok(original.source, "generated selector must resolve to a source");
    assert.equal(original.line, 1, "synthetic charset must not shift original lines");
    assert.ok(
      original.source.includes("/src/components/button%20styles.vass"),
      `nested source path was not preserved: ${original.source}`
    );
    assert.equal(consumer.sourceContentFor(original.source), source);

    // Verify UTF-16 column precision inside emitted declaration values, not
    // only line/selector mapping. The CSS has one synthetic charset line.
    const colorValue = consumer.originalPositionFor({ line: 3, column: 9 });
    assert.equal(colorValue.source, original.source);
    assert.equal(colorValue.line, 2);
    assert.equal(colorValue.column, 9);

    const contentValue = consumer.originalPositionFor({ line: 4, column: 11 });
    assert.equal(contentValue.source, original.source);
    assert.equal(contentValue.line, 3);
    assert.equal(contentValue.column, 11);
  } finally {
    consumer.destroy?.();
  }

  process.stdout.write(
    `PASS: source-map-js decoded ${mappingsCount(rawMap)} mappings from ${path.basename(mapPath)}\n`
  );
}

function mappingsCount(map) {
  const count = map.mappings.split(";").reduce((total, line) => {
    if (!line) return total;
    return total + line.split(",").filter(Boolean).length;
  }, 0);
  return count;
}

main().catch((error) => {
  process.stderr.write(`${error.stack || error}\n`);
  process.exitCode = 1;
});
