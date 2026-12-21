local function assert_true(value, message)
  if not value then
    error(message, 2)
  end
end

local function request(bufnr, method, params)
  local responses, err = vim.lsp.buf_request_sync(bufnr, method, params, 10000)
  assert_true(responses ~= nil, method .. " returned no response table")
  local response
  for _, item in pairs(responses) do
    response = item
    break
  end
  assert_true(response ~= nil, method .. " returned no client response")
  assert_true(response.err == nil, method .. " failed: " .. vim.inspect(response.err))
  return response.result
end

local ok, err = pcall(function()
  local binary = assert(vim.env.VASS_BIN, "VASS_BIN is required")
  local root = assert(vim.env.VASS_ROOT, "VASS_ROOT is required")
  local source_dir = root .. "/target/neovim-lsp-smoke"
  local source_path = source_dir .. "/main.vcss"

  vim.fn.mkdir(source_dir, "p")
  vim.fn.writefile({
    "$accent: #e63946;",
    ".card {",
    "  bac",
    "  color: re",
    "  .ba",
    "}",
  }, source_path)

  local bufnr = vim.fn.bufadd(source_path)
  vim.fn.bufload(bufnr)
  vim.api.nvim_set_current_buf(bufnr)
  vim.bo[bufnr].filetype = "vcss"

  local client_id = vim.lsp.start({
    name = "vass-neovim-runtime-e2e",
    cmd = { binary, "lsp", "--stdio" },
    root_dir = root,
    filetypes = { "vcss" },
  }, { bufnr = bufnr })

  assert_true(client_id ~= nil, "Neovim did not start the VASS LSP client")
  assert_true(
    vim.wait(15000, function()
      return #vim.lsp.get_active_clients({ bufnr = bufnr }) > 0
    end, 50),
    "Neovim did not attach to the VASS language server"
  )

  local clients = vim.lsp.get_active_clients({ bufnr = bufnr })
  local client
  for _, active in ipairs(clients) do
    if active.id == client_id then
      client = active
      break
    end
  end
  assert_true(client ~= nil, "VASS LSP client is not attached to the fixture buffer")

  local capabilities = client.server_capabilities or {}
  assert_true(capabilities.documentSymbolProvider, "server did not advertise document symbols")
  assert_true(capabilities.documentFormattingProvider, "server did not advertise formatting")
  local semantic_provider = capabilities.semanticTokensProvider
  assert_true(semantic_provider ~= nil, "server did not advertise semantic tokens")
  assert_true(semantic_provider.full == true, "server did not advertise full semantic tokens")
  assert_true(
    type(semantic_provider.legend) == "table" and
      semantic_provider.legend.tokenTypes[9] == "variable",
    "semantic-token legend must classify variable tokens at index 8"
  )

  local text_document = { uri = vim.uri_from_bufnr(bufnr) }
  local symbols = request(bufnr, "textDocument/documentSymbol", {
    textDocument = text_document,
  })
  assert_true(type(symbols) == "table" and #symbols > 0, "documentSymbol returned no symbols")

  local function completion_items(position)
    local result = request(bufnr, "textDocument/completion", {
      textDocument = text_document,
      position = position,
    })
    if type(result) == "table" and type(result.items) == "table" then
      return result.items
    end
    return result
  end

  local property_items = completion_items({ line = 2, character = 5 })
  assert_true(type(property_items) == "table", "property completion returned no item list")
  local has_background = false
  local has_background_color = false
  for _, item in ipairs(property_items) do
    if item.kind == 10 and item.label == "background" then
      has_background = true
    elseif item.kind == 10 and item.label == "background-color" then
      has_background_color = true
    end
  end
  assert_true(has_background, "CSS property completion did not offer background in a declaration")
  assert_true(
    has_background_color,
    "CSS property completion did not offer background-color in a declaration"
  )

  local value_items = completion_items({ line = 3, character = 11 })
  for _, item in ipairs(value_items or {}) do
    assert_true(item.kind ~= 10, "CSS property completion leaked into a property value")
  end

  local selector_items = completion_items({ line = 4, character = 5 })
  for _, item in ipairs(selector_items or {}) do
    assert_true(item.kind ~= 10, "CSS property completion leaked into a nested selector")
  end

  local semantic_tokens = request(bufnr, "textDocument/semanticTokens/full", {
    textDocument = text_document,
  })
  local token_data = semantic_tokens and semantic_tokens.data
  assert_true(type(token_data) == "table", "semanticTokens/full did not return token data")
  assert_true(#token_data > 0, "semanticTokens/full returned no tokens for the VASS fixture")
  assert_true(#token_data % 5 == 0, "semantic-token data is not five-integer aligned")

  local has_variable_token = false
  for index = 4, #token_data, 5 do
    if token_data[index] == 8 then
      has_variable_token = true
      break
    end
  end
  assert_true(
    has_variable_token,
    "semanticTokens/full did not classify the VASS variable declaration or reference"
  )

  local edits = request(bufnr, "textDocument/formatting", {
    textDocument = text_document,
    options = { tabSize = 2, insertSpaces = true },
  })
  assert_true(type(edits) == "table", "formatting did not return a TextEdit array")
  assert_true(#edits > 0, "formatting did not produce edits for deliberately unformatted source")

  print("PASS: Neovim built-in LSP initialized, returned symbols, semantic tokens, formatting edits, and context-aware CSS property completion.")
  vim.lsp.stop_client(client_id, true)
end)

if not ok then
  io.stderr:write("FAIL: Neovim VASS LSP runtime E2E: " .. tostring(err) .. "\n")
  vim.cmd("cquit 1")
else
  vim.cmd("qa!")
end
