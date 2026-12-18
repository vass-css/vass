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

  test("provides variable completion through the real language server", async () => {
    const document = await vscode.workspace.openTextDocument({
      language: "vass",
      content: "$accent: #e63946;\n.card { color: $accent; }\n",
    });
    await vscode.window.showTextDocument(document);

    const result = await vscode.commands.executeCommand(
      "vscode.executeCompletionItemProvider",
      document.uri,
      new vscode.Position(1, 18),
    );
    const items = Array.isArray(result) ? result : result?.items ?? [];
    assert.ok(
      items.some((item) => (item.label?.label ?? item.label) === "$accent"),
      "completion should include a variable declared in the open document",
    );
  });

  test("provides variable hover documentation through the language server", async () => {
    const document = await vscode.workspace.openTextDocument({
      language: "vass",
      content: "$accent: #e63946;\n.card { color: $accent; }\n",
    });
    await vscode.window.showTextDocument(document);

    const result = await vscode.commands.executeCommand(
      "vscode.executeHoverProvider",
      document.uri,
      new vscode.Position(1, 17),
    );
    const hovers = Array.isArray(result) ? result : result ? [result] : [];
    const contents = hovers.flatMap((hover) =>
      Array.isArray(hover.contents) ? hover.contents : [hover.contents],
    );
    const markdown = contents
      .map((item) => (typeof item === "string" ? item : item?.value ?? ""))
      .join("\n");
    assert.ok(
      markdown.includes("$accent: #e63946"),
      "hover should show the variable declaration and value",
    );
  });

  test("provides go-to-definition for a variable reference", async () => {
    const document = await vscode.workspace.openTextDocument({
      language: "vass",
      content: "$accent: #e63946;\n.card { color: $accent; }\n",
    });
    await vscode.window.showTextDocument(document);

    const result = await vscode.commands.executeCommand(
      "vscode.executeDefinitionProvider",
      document.uri,
      new vscode.Position(1, 17),
    );
    const locations = Array.isArray(result) ? result : result ? [result] : [];
    assert.ok(locations.length > 0, "definition provider should return a source location");
    const range = locations[0].range ?? locations[0].targetSelectionRange;
    assert.ok(range, "definition response should include a source range");
    assert.equal(range.start.line, 0, "variable definition should point to its declaration");
  });

  test("provides document symbols through the language server", async () => {
    const document = await vscode.workspace.openTextDocument({
      language: "vass",
      content: "$accent: #e63946;\n.card { color: $accent; }\n",
    });
    await vscode.window.showTextDocument(document);

    const symbols = await vscode.commands.executeCommand(
      "vscode.executeDocumentSymbolProvider",
      document.uri,
    );
    assert.ok(Array.isArray(symbols), "document symbol provider should return an array");
    assert.ok(
      symbols.some((symbol) => symbol.name === ".card"),
      "document symbols should contain the stylesheet selector",
    );
  });

  test("provides variable completion through the real language server", async () => {
    const document = await vscode.workspace.openTextDocument({
      language: "vass",
      content: "$accent: #e63946;\n.card { color: $accent; }\n",
    });
    await vscode.window.showTextDocument(document);

    const result = await vscode.commands.executeCommand(
      "vscode.executeCompletionItemProvider",
      document.uri,
      new vscode.Position(1, 18),
    );
    const items = Array.isArray(result) ? result : result?.items ?? [];
    assert.ok(
      items.some((item) => (item.label?.label ?? item.label) === "$accent"),
      "completion should include a variable declared in the open document",
    );
  });

  test("provides variable hover documentation through the language server", async () => {
    const document = await vscode.workspace.openTextDocument({
      language: "vass",
      content: "$accent: #e63946;\n.card { color: $accent; }\n",
    });
    await vscode.window.showTextDocument(document);

    const result = await vscode.commands.executeCommand(
      "vscode.executeHoverProvider",
      document.uri,
      new vscode.Position(1, 17),
    );
    const hovers = Array.isArray(result) ? result : result ? [result] : [];
    const contents = hovers.flatMap((hover) =>
      Array.isArray(hover.contents) ? hover.contents : [hover.contents],
    );
    const markdown = contents
      .map((item) => (typeof item === "string" ? item : item?.value ?? ""))
      .join("\n");
    assert.ok(
      markdown.includes("$accent: #e63946"),
      "hover should show the variable declaration and value",
    );
  });

  test("provides go-to-definition for a variable reference", async () => {
    const document = await vscode.workspace.openTextDocument({
      language: "vass",
      content: "$accent: #e63946;\n.card { color: $accent; }\n",
    });
    await vscode.window.showTextDocument(document);

    const result = await vscode.commands.executeCommand(
      "vscode.executeDefinitionProvider",
      document.uri,
      new vscode.Position(1, 17),
    );
    const locations = Array.isArray(result) ? result : result ? [result] : [];
    assert.ok(locations.length > 0, "definition provider should return a source location");
    const range = locations[0].range ?? locations[0].targetSelectionRange;
    assert.ok(range, "definition response should include a source range");
    assert.equal(range.start.line, 0, "variable definition should point to its declaration");
  });

  test("provides document symbols through the language server", async () => {
    const document = await vscode.workspace.openTextDocument({
      language: "vass",
      content: "$accent: #e63946;\n.card { color: $accent; }\n",
    });
    await vscode.window.showTextDocument(document);

    const symbols = await vscode.commands.executeCommand(
      "vscode.executeDocumentSymbolProvider",
      document.uri,
    );
    assert.ok(Array.isArray(symbols), "document symbol provider should return an array");
    assert.ok(
      symbols.some((symbol) => symbol.name === ".card"),
      "document symbols should contain the stylesheet selector",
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
