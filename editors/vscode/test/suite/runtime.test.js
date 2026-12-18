"use strict";

const assert = require("node:assert/strict");
const vscode = require("vscode");

function waitForDiagnostics(uri, timeoutMs = 15000) {
  return new Promise((resolve, reject) => {
    let settled = false;
    let subscription;

    const finish = (error, diagnostics) => {
      if (settled) return;
      settled = true;
      clearTimeout(timer);
      subscription?.dispose();
      if (error) reject(error);
      else resolve(diagnostics);
    };

    const inspect = () => {
      const diagnostics = vscode.languages.getDiagnostics(uri);
      if (diagnostics.length > 0) finish(null, diagnostics);
    };

    subscription = vscode.languages.onDidChangeDiagnostics((event) => {
      if (event.uris.some((changed) => changed.toString() === uri.toString())) {
        inspect();
      }
    });

    const timer = setTimeout(() => {
      finish(new Error("Timed out waiting for VASS diagnostics for " + uri));
    }, timeoutMs);

    inspect();
  });
}

suite("VASS VS Code Runtime E2E", () => {
  suiteSetup(async () => {
    assert.ok(
      process.env.VASS_SERVER_PATH,
      "VASS_SERVER_PATH must point to the compiled VASS CLI executable",
    );
    await vscode.workspace.getConfiguration("vass").update(
      "server.path",
      process.env.VASS_SERVER_PATH,
      vscode.ConfigurationTarget.Workspace,
    );
  });

  test("activates and registers both stylesheet languages and commands", async () => {
    const extension = vscode.extensions.getExtension("vasslang.vass-vscode");
    assert.ok(extension, "the VASS extension must be discovered by VS Code");

    await extension.activate();

    const languages = await vscode.languages.getLanguages();
    assert.ok(languages.includes("vass"), ".vass language registration is missing");
    assert.ok(languages.includes("vcss"), ".vcss language registration is missing");

    const commands = await vscode.commands.getCommands(true);
    for (const command of [
      "vass.restartServer",
      "vass.showSetupInfo",
      "vass.enableFormatOnSave",
    ]) {
      assert.ok(commands.includes(command), "missing contributed command: " + command);
    }
  });

  test("starts the real language server and publishes diagnostics", async () => {
    const extension = vscode.extensions.getExtension("vasslang.vass-vscode");
    await extension.activate();

    const document = await vscode.workspace.openTextDocument({
      language: "vass",
      content: ".broken { color: ; }\n",
    });
    await vscode.window.showTextDocument(document);

    const diagnostics = await waitForDiagnostics(document.uri);
    assert.ok(
      diagnostics.some((diagnostic) => diagnostic.severity === vscode.DiagnosticSeverity.Error),
      "the VASS language server should report a syntax error",
    );
  });

  test("provides document formatting through the language server", async () => {
    const document = await vscode.workspace.openTextDocument({
      language: "vass",
      content: ".card\n   color:red\n",
    });
    await vscode.window.showTextDocument(document);

    const edits = await vscode.commands.executeCommand(
      "vscode.executeFormatDocumentProvider",
      document.uri,
      { tabSize: 2, insertSpaces: true },
    );

    assert.ok(Array.isArray(edits), "the formatter provider should return an edit array");
    assert.ok(edits.length > 0, "the formatter should correct deliberately unformatted input");
  });
});
