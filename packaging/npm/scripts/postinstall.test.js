"use strict";

const assert = require("node:assert/strict");
const { createHash } = require("node:crypto");
const fs = require("node:fs/promises");
const os = require("node:os");
const path = require("node:path");
const test = require("node:test");

const {
  safeHttpsUrl,
  fetchBounded,
  checksumFor,
  detectLinuxLibc,
  install,
} = require("./postinstall.js");

function sha256(value) {
  return createHash("sha256").update(value).digest("hex");
}

function makeResponse(body, status = 200, headers = {}) {
  return new Response(body, { status, headers });
}

test("allows only HTTPS downloads from the trusted GitHub release hosts", () => {
  assert.equal(
    safeHttpsUrl("https://github.com/vass-css/vass/releases/latest").hostname,
    "github.com",
  );
  assert.equal(
    safeHttpsUrl("https://release-assets.githubusercontent.com/file").hostname,
    "release-assets.githubusercontent.com",
  );
  assert.throws(() => safeHttpsUrl("http://github.com/file"), /Refusing unexpected download URL/);
  assert.throws(() => safeHttpsUrl("https://evil.example/file"), /Refusing unexpected download URL/);
  assert.throws(() => safeHttpsUrl("https://github.com:8443/file"), /Refusing unexpected download URL/);
  assert.throws(() => safeHttpsUrl("https://user:pass@github.com/file"), /Refusing unexpected download URL/);
});

test("detects glibc and musl without guessing when runtime details are unavailable", () => {
  assert.equal(
    detectLinuxLibc({ getReport: () => ({ header: { glibcVersionRuntime: "2.39" } }) }),
    "gnu",
  );
  assert.equal(detectLinuxLibc({ getReport: () => ({ header: {} }) }), "musl");
  assert.throws(() => detectLinuxLibc(null), /Could not detect the Linux libc runtime/);
  assert.throws(
    () => detectLinuxLibc({ getReport: () => { throw new Error("report disabled"); } }),
    /Could not detect the Linux libc runtime/,
  );
});

test("parses valid checksum manifests and rejects malformed, duplicate, or missing entries", () => {
  const digest = "a".repeat(64);
  const manifest = Buffer.from(digest + "  vass-x86_64-unknown-linux-gnu\n");
  assert.equal(checksumFor(manifest, "vass-x86_64-unknown-linux-gnu"), digest);

  assert.throws(
    () => checksumFor(Buffer.from("not-a-checksum  vass\n"), "vass"),
    /invalid entry/,
  );
  assert.throws(
    () => checksumFor(Buffer.from(digest + "  vass\n" + digest + "  vass\n"), "vass"),
    /duplicate checksums/,
  );
  assert.throws(() => checksumFor(Buffer.from(digest + "  other\n"), "vass"), /no checksum/);
  assert.throws(
    () => checksumFor(Buffer.from(digest + "  folder/vass\n"), "folder/vass"),
    /invalid entry/,
  );
});

test("follows an approved redirect and enforces the streamed download limit", async () => {
  const calls = [];
  const bytes = Buffer.from("verified-content");
  const fetchImplementation = async (url, options) => {
    calls.push({ url: String(url), redirect: options.redirect });
    if (calls.length === 1) {
      return makeResponse(null, 302, {
        location: "https://release-assets.githubusercontent.com/vass-binary",
      });
    }
    return makeResponse(bytes);
  };

  const downloaded = await fetchBounded(
    "https://github.com/vass-css/vass/releases/download/v1.0.0/vass",
    "test binary",
    1024,
    fetchImplementation,
  );
  assert.deepEqual(downloaded, bytes);
  assert.equal(calls.length, 2);
  assert.equal(calls[0].redirect, "manual");

  await assert.rejects(
    fetchBounded(
      "https://github.com/vass-css/vass/releases/download/v1.0.0/vass",
      "test binary",
      4,
      async () => makeResponse(Buffer.from("too-large")),
    ),
    /exceeds the 4-byte download limit/,
  );
});

test("rejects redirects to hosts outside the allow-list", async () => {
  await assert.rejects(
    fetchBounded(
      "https://github.com/vass-css/vass/releases/download/v1.0.0/vass",
      "test binary",
      1024,
      async () => makeResponse(null, 302, { location: "https://evil.example/payload" }),
    ),
    /Refusing unexpected download URL/,
  );
});

test("installs the glibc binary only after its SHA-256 matches the manifest", async (t) => {
  const installRoot = await fs.mkdtemp(path.join(os.tmpdir(), "vass-postinstall-gnu-"));
  t.after(() => fs.rm(installRoot, { recursive: true, force: true }));

  const binary = Buffer.from("test VASS Linux glibc executable");
  const assetName = "vass-x86_64-unknown-linux-gnu";
  const manifest = Buffer.from(sha256(binary) + "  " + assetName + "\n");
  const requests = [];
  const fetchImplementation = async (url) => {
    requests.push(String(url));
    if (String(url).endsWith("/SHA256SUMS.txt")) return makeResponse(manifest);
    if (String(url).endsWith("/" + assetName)) return makeResponse(binary);
    throw new Error("Unexpected test URL: " + url);
  };

  const result = await install({
    platform: "linux",
    arch: "x64",
    version: "1.0.0",
    installRoot,
    report: { getReport: () => ({ header: { glibcVersionRuntime: "2.39" } }) },
    fetchImplementation,
  });

  assert.equal(result.targetKey, "linux-x64-gnu");
  assert.equal(result.assetName, assetName);
  assert.equal(result.expectedChecksum, sha256(binary));
  assert.equal(result.actualChecksum, sha256(binary));
  assert.deepEqual(await fs.readFile(result.binaryPath), binary);
  assert.equal(requests.length, 2);
  if (process.platform !== "win32") {
    const stat = await fs.stat(result.binaryPath);
    assert.ok((stat.mode & 0o111) !== 0, "installed binary must be executable");
  }
});

test("selects the static musl binary when Linux has no glibc runtime", async (t) => {
  const installRoot = await fs.mkdtemp(path.join(os.tmpdir(), "vass-postinstall-musl-"));
  t.after(() => fs.rm(installRoot, { recursive: true, force: true }));

  const binary = Buffer.from("test VASS Linux musl executable");
  const assetName = "vass-x86_64-unknown-linux-musl";
  const manifest = Buffer.from(sha256(binary) + "  " + assetName + "\n");
  const fetchImplementation = async (url) => {
    if (String(url).endsWith("/SHA256SUMS.txt")) return makeResponse(manifest);
    if (String(url).endsWith("/" + assetName)) return makeResponse(binary);
    throw new Error("Unexpected test URL: " + url);
  };

  const result = await install({
    platform: "linux",
    arch: "x64",
    version: "1.0.0",
    installRoot,
    report: { getReport: () => ({ header: {} }) },
    fetchImplementation,
  });

  assert.equal(result.targetKey, "linux-x64-musl");
  assert.equal(result.assetName, assetName);
  assert.deepEqual(await fs.readFile(result.binaryPath), binary);
});

test("selects the Windows executable name", async (t) => {
  const installRoot = await fs.mkdtemp(path.join(os.tmpdir(), "vass-postinstall-win-"));
  t.after(() => fs.rm(installRoot, { recursive: true, force: true }));

  const binary = Buffer.from("test VASS Windows executable");
  const assetName = "vass-x86_64-pc-windows-msvc.exe";
  const manifest = Buffer.from(sha256(binary) + "  " + assetName + "\n");
  const fetchImplementation = async (url) => {
    if (String(url).endsWith("/SHA256SUMS.txt")) return makeResponse(manifest);
    if (String(url).endsWith("/" + assetName)) return makeResponse(binary);
    throw new Error("Unexpected test URL: " + url);
  };

  const result = await install({
    platform: "win32",
    arch: "x64",
    version: "1.0.0",
    installRoot,
    fetchImplementation,
  });

  assert.equal(result.targetKey, "win32-x64");
  assert.equal(path.basename(result.binaryPath), "vass.exe");
  assert.deepEqual(await fs.readFile(result.binaryPath), binary);
});


for (const scenario of [
  {
    name: "Linux ARM64 glibc",
    platform: "linux",
    arch: "arm64",
    targetKey: "linux-arm64-gnu",
    assetName: "vass-aarch64-unknown-linux-gnu",
    report: { getReport: () => ({ header: { glibcVersionRuntime: "2.39" } }) },
  },
  {
    name: "Linux ARM64 musl",
    platform: "linux",
    arch: "arm64",
    targetKey: "linux-arm64-musl",
    assetName: "vass-aarch64-unknown-linux-musl",
    report: { getReport: () => ({ header: {} }) },
  },
  {
    name: "macOS Intel",
    platform: "darwin",
    arch: "x64",
    targetKey: "darwin-x64",
    assetName: "vass-x86_64-apple-darwin",
  },
  {
    name: "macOS Apple Silicon",
    platform: "darwin",
    arch: "arm64",
    targetKey: "darwin-arm64",
    assetName: "vass-aarch64-apple-darwin",
  },
  {
    name: "Windows ARM64",
    platform: "win32",
    arch: "arm64",
    targetKey: "win32-arm64",
    assetName: "vass-aarch64-pc-windows-msvc.exe",
  },
]) {
  test("selects and verifies " + scenario.name + " release binary", async (t) => {
    const installRoot = await fs.mkdtemp(path.join(os.tmpdir(), "vass-postinstall-arm64-"));
    t.after(() => fs.rm(installRoot, { recursive: true, force: true }));

    const binary = Buffer.from("test VASS " + scenario.name + " executable");
    const manifest = Buffer.from(sha256(binary) + "  " + scenario.assetName + "\n");
    const fetchImplementation = async (url) => {
      if (String(url).endsWith("/SHA256SUMS.txt")) return makeResponse(manifest);
      if (String(url).endsWith("/" + scenario.assetName)) return makeResponse(binary);
      throw new Error("Unexpected test URL: " + url);
    };

    const result = await install({
      platform: scenario.platform,
      arch: scenario.arch,
      version: "1.0.0",
      installRoot,
      report: scenario.report,
      fetchImplementation,
    });

    assert.equal(result.targetKey, scenario.targetKey);
    assert.equal(result.assetName, scenario.assetName);
    assert.equal(result.actualChecksum, sha256(binary));
    assert.deepEqual(await fs.readFile(result.binaryPath), binary);
  });
}

test("refuses an invalid checksum without leaving a partial vendor binary", async (t) => {
  const installRoot = await fs.mkdtemp(path.join(os.tmpdir(), "vass-postinstall-bad-hash-"));
  t.after(() => fs.rm(installRoot, { recursive: true, force: true }));

  const binary = Buffer.from("untrusted binary");
  const assetName = "vass-x86_64-unknown-linux-gnu";
  const manifest = Buffer.from("0".repeat(64) + "  " + assetName + "\n");
  const fetchImplementation = async (url) => {
    if (String(url).endsWith("/SHA256SUMS.txt")) return makeResponse(manifest);
    if (String(url).endsWith("/" + assetName)) return makeResponse(binary);
    throw new Error("Unexpected test URL: " + url);
  };

  await assert.rejects(
    install({
      platform: "linux",
      arch: "x64",
      version: "1.0.0",
      installRoot,
      report: { getReport: () => ({ header: { glibcVersionRuntime: "2.39" } }) },
      fetchImplementation,
    }),
    /SHA-256 verification failed/,
  );
  await assert.rejects(fs.access(path.join(installRoot, "vendor")), /ENOENT/);
});

test("rejects an unsupported architecture before using the network", async () => {
  let requested = false;
  await assert.rejects(
    install({
      platform: "linux",
      arch: "arm",
      version: "1.0.0",
      report: { getReport: () => ({ header: { glibcVersionRuntime: "2.39" } }) },
      fetchImplementation: async () => {
        requested = true;
        throw new Error("network should not be used");
      },
    }),
    /Unsupported npm platform/,
  );
  assert.equal(requested, false);
});

test("rejects operating systems outside Linux, Windows, and macOS before network access", async () => {
  for (const platform of ["freebsd", "openbsd", "android", "sunos"]) {
    let requested = false;
    await assert.rejects(
      install({
        platform,
        arch: "x64",
        version: "1.0.0",
        fetchImplementation: async () => {
          requested = true;
          throw new Error("network should not be used");
        },
      }),
      /Unsupported npm platform/,
      platform,
    );
    assert.equal(requested, false, platform + " must be rejected before network access");
  }
});
