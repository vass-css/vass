"use strict";

const path = require("node:path");
const { downloadAndUnzipVSCode, runTests } = require("@vscode/test-electron");

async function main() {
  const extensionDevelopmentPath = path.resolve(__dirname, "..");
  const extensionTestsPath = path.resolve(__dirname, "suite", "index.js");
  const repositoryRoot = path.resolve(__dirname, "../../..");

  if (!process.env.VASS_SERVER_PATH) {
    process.env.VASS_SERVER_PATH = path.join(
      repositoryRoot,
      "target",
      "debug",
      process.platform === "win32" ? "vass.exe" : "vass",
    );
  }

  const vscodeExecutablePath = await downloadAndUnzipVSCode("stable");
  await runTests({
    vscodeExecutablePath,
    extensionDevelopmentPath,
    extensionTestsPath,
    launchArgs: [
      repositoryRoot,
      "--no-sandbox",
      "--disable-gpu",
      "--disable-dev-shm-usage",
      "--disable-workspace-trust",
      "--skip-welcome",
    ],
  });
}

main().catch((error) => {
  console.error("VASS VS Code runtime tests failed:", error);
  process.exitCode = 1;
});
