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
      language: "vcss",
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
      language: "vcss",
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

  test("offers CSS property completion only in declaration contexts for vcss and vass", async () => {
    const vcss = await vscode.workspace.openTextDocument({
      language: "vcss",
      content: ".card {\n  bac\n  color: re\n  .ba\n}\n",
    });
    const vass = await vscode.workspace.openTextDocument({
      language: "vass",
      content: ".card\n  bac\n  color: re\n.ba\n",
    });
    await vscode.window.showTextDocument(vcss);

    const completeAt = async (document, line, character) => {
      const result = await vscode.commands.executeCommand(
        "vscode.executeCompletionItemProvider",
        document.uri,
        new vscode.Position(line, character),
      );
      return Array.isArray(result) ? result : result?.items ?? [];
    };
    const isCssProperty = (item) => item.kind === vscode.CompletionItemKind.Property;
    const labelOf = (item) => item.label?.label ?? item.label;

    const vcssProperties = await completeAt(vcss, 1, 5);
    assert.ok(
      vcssProperties.some((item) => isCssProperty(item) && labelOf(item) === "background"),
      "vcss declaration completion should include background",
    );
    assert.ok(
      vcssProperties.some((item) => isCssProperty(item) && labelOf(item) === "background-color"),
      "vcss declaration completion should include background-color",
    );

    const vassProperties = await completeAt(vass, 1, 5);
    assert.ok(
      vassProperties.some((item) => isCssProperty(item) && labelOf(item) === "background"),
      "vass declaration completion should include background",
    );
    assert.ok(
      vassProperties.some((item) => isCssProperty(item) && labelOf(item) === "background-color"),
      "vass declaration completion should include background-color",
    );

    for (const [document, line, character, context] of [
      [vcss, 2, 11, "vcss property-value context"],
      [vcss, 3, 5, "vcss nested selector context"],
      [vass, 2, 11, "vass property-value context"],
      [vass, 3, 3, "vass top-level selector context"],
    ]) {
      const items = await completeAt(document, line, character);
      assert.ok(
        items.every((item) => !isCssProperty(item)),
        context + " must not offer CSS property declarations",
      );
    }
  });

  test("provides variable hover documentation through the language server", async () => {
    const document = await vscode.workspace.openTextDocument({
      language: "vcss",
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
      language: "vcss",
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
      language: "vcss",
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
  test("honors editor tabSize and insertSpaces for both stylesheet syntaxes", async () => {
    const vcss = await vscode.workspace.openTextDocument({
      language: "vcss",
      content: ".card {\ncolor:red;\n}\n",
    });
    const vass = await vscode.workspace.openTextDocument({
      language: "vass",
      content: ".card\n  color: red\n",
    });
    await vscode.window.showTextDocument(vcss);

    const vcssSpaces = await vscode.commands.executeCommand(
      "vscode.executeFormatDocumentProvider",
      vcss.uri,
      { tabSize: 4, insertSpaces: true },
    );
    const vcssTabs = await vscode.commands.executeCommand(
      "vscode.executeFormatDocumentProvider",
      vcss.uri,
      { tabSize: 4, insertSpaces: false },
    );
    const vassSpaces = await vscode.commands.executeCommand(
      "vscode.executeFormatDocumentProvider",
      vass.uri,
      { tabSize: 4, insertSpaces: true },
    );
    const vassTabs = await vscode.commands.executeCommand(
      "vscode.executeFormatDocumentProvider",
      vass.uri,
      { tabSize: 4, insertSpaces: false },
    );

    const applyEdits = (document, edits) => {
      let formatted = document.getText();
      const ordered = [...edits].sort((left, right) =>
        document.offsetAt(right.range.start) - document.offsetAt(left.range.start)
      );
      for (const edit of ordered) {
        const start = document.offsetAt(edit.range.start);
        const end = document.offsetAt(edit.range.end);
        formatted = formatted.slice(0, start) + edit.newText + formatted.slice(end);
      }
      return formatted;
    };

    assert.equal(applyEdits(vcss, vcssSpaces), ".card {\n    color: red;\n}\n");
    assert.equal(applyEdits(vcss, vcssTabs), ".card {\n\tcolor: red;\n}\n");
    assert.equal(applyEdits(vass, vassSpaces), ".card\n    color: red\n");
    assert.equal(applyEdits(vass, vassTabs), ".card\n\tcolor: red\n");
  });

  test("provides references and document highlights through the real language server", async () => {
    const document = await vscode.workspace.openTextDocument({
      language: "vcss",
      content: "$accent: #e63946;\n.card { color: $accent; }\n",
    });
    await vscode.window.showTextDocument(document);

    const references = await vscode.commands.executeCommand(
      "vscode.executeReferenceProvider",
      document.uri,
      new vscode.Position(1, 18),
    );
    assert.ok(Array.isArray(references), "references provider should return locations");
    assert.ok(references.length >= 1, "references should include the variable usage");

    const highlights = await vscode.commands.executeCommand(
      "vscode.executeDocumentHighlights",
      document.uri,
      new vscode.Position(1, 18),
    );
    assert.ok(Array.isArray(highlights), "document highlight provider should return highlights");
    assert.ok(highlights.length >= 1, "document highlights should include the variable usage");
  });

  test("prepares and executes variable rename through the real language server", async () => {
    const document = await vscode.workspace.openTextDocument({
      language: "vcss",
      content: "$accent: #e63946;\n.card { color: $accent; }\n",
    });
    await vscode.window.showTextDocument(document);
    const position = new vscode.Position(1, 18);

    const prepared = await vscode.commands.executeCommand(
      "vscode.prepareRename",
      document.uri,
      position,
    );
    assert.ok(prepared, "prepareRename should accept a declared variable");
    assert.equal(prepared.placeholder, "$accent");

    const edit = await vscode.commands.executeCommand(
      "vscode.executeDocumentRenameProvider",
      document.uri,
      position,
      "brand",
    );
    assert.ok(edit, "rename provider should return a WorkspaceEdit");
    const entries = edit.entries();
    assert.ok(entries.some(([uri, edits]) =>
      uri.toString() === document.uri.toString() &&
      edits.some((item) => item.newText === "$brand")
    ), "rename should replace the selected variable with $brand");
  });

  test("preserves diagnostic quick-fix metadata for VS Code code actions", async () => {
    const document = await vscode.workspace.openTextDocument({
      language: "vcss",
      content: ".a { x: base.$v; }\n",
    });
    await vscode.window.showTextDocument(document);

    const diagnostics = await waitForDiagnostics(document.uri);
    const target = diagnostics.find((item) => item.code === "E0011");
    assert.ok(target, "the fixture should publish the E0011 missing-use diagnostic");
    assert.equal(target.source, "vass");
    assert.ok(target.data?.fix, "the extension must preserve diagnostic.data.fix");

    const actions = await vscode.commands.executeCommand(
      "vscode.executeCodeActionProvider",
      document.uri,
      target.range,
      "quickfix",
    );
    assert.ok(Array.isArray(actions), "code action provider should return an action array");
    assert.ok(
      actions.some((item) => item.title === "Add @use 'base';" && item.edit),
      "the missing-use diagnostic should expose its executable quick fix",
    );
  });

  test("provides signature help for nested function arguments", async () => {
    const document = await vscode.workspace.openTextDocument({
      language: "vcss",
      content: ".a { color: rgb(1, 2, 3); }\n",
    });
    await vscode.window.showTextDocument(document);

    const help = await vscode.commands.executeCommand(
      "vscode.executeSignatureHelpProvider",
      document.uri,
      new vscode.Position(0, 19),
      ",",
    );
    assert.ok(help, "signature help should resolve the rgb call");
    assert.ok(help.signatures.length > 0, "signature help should provide a signature");
    assert.ok(
      help.signatures[0].parameters.length >= 3,
      "rgb signature should expose its arguments as separate parameters",
    );
  });

  test("provides folding and selection ranges through the real language server", async () => {
    const document = await vscode.workspace.openTextDocument({
      language: "vcss",
      content: ".a {\n  color: red;\n  .b {\n    color: blue;\n  }\n}\n",
    });
    await vscode.window.showTextDocument(document);

    const folding = await vscode.commands.executeCommand(
      "vscode.executeFoldingRangeProvider",
      document.uri,
    );
    assert.ok(Array.isArray(folding), "folding provider should return a range array");
    assert.ok(folding.length >= 1, "nested stylesheet blocks should be foldable");

    const selections = await vscode.commands.executeCommand(
      "vscode.executeSelectionRangeProvider",
      document.uri,
      [new vscode.Position(1, 4)],
    );
    assert.ok(Array.isArray(selections), "selection provider should return a range array");
    assert.ok(selections.length >= 1, "selection provider should return a range for the cursor");
    assert.ok(selections[0].range, "selection provider result should contain a range");
  });

  test("provides workspace symbols through the real language server", async () => {
    const document = await vscode.workspace.openTextDocument({
      language: "vcss",
      content: "$workspaceAccent: #e63946;\n.card { color: $workspaceAccent; }\n",
    });
    await vscode.window.showTextDocument(document);

    const symbols = await vscode.commands.executeCommand(
      "vscode.executeWorkspaceSymbolProvider",
      "workspaceAccent",
    );
    assert.ok(Array.isArray(symbols), "workspace symbol provider should return an array");
    assert.ok(
      symbols.some((symbol) => symbol.name === "$workspaceAccent"),
      "workspace symbols should include the open document's variable",
    );
  });

  test("provides full semantic tokens through the real language server", async () => {
    const document = await vscode.workspace.openTextDocument({
      language: "vcss",
      content: "$accent: #e63946;\n.card { color: $accent; }\n",
    });
    await vscode.window.showTextDocument(document);

    const legend = await vscode.commands.executeCommand(
      "vscode.provideDocumentSemanticTokensLegend",
      document.uri,
    );
    assert.ok(legend, "the language server should provide a semantic-token legend");
    const variableTokenType = legend.tokenTypes.indexOf("variable");
    assert.notEqual(
      variableTokenType,
      -1,
      "the semantic-token legend should include variable tokens",
    );

    const tokens = await vscode.commands.executeCommand(
      "vscode.provideDocumentSemanticTokens",
      document.uri,
    );
    assert.ok(tokens, "the language server should provide full-document semantic tokens");
    const data = Array.from(tokens.data ?? []);
    assert.ok(data.length > 0, "semantic tokens should not be empty for the fixture");
    assert.equal(data.length % 5, 0, "semantic-token data must use five-integer groups");

    let containsVariableToken = false;
    for (let index = 0; index < data.length; index += 5) {
      if (data[index + 3] === variableTokenType) {
        containsVariableToken = true;
        break;
      }
    }
    assert.ok(
      containsVariableToken,
      "semantic tokens should classify the VASS variable declaration or reference",
    );
  });

});
