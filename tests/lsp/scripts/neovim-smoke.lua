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
  vim.fn.writefile({ ".card{color:red;}" }, source_path)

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

  local text_document = { uri = vim.uri_from_bufnr(bufnr) }
  local symbols = request(bufnr, "textDocument/documentSymbol", {
    textDocument = text_document,
  })
  assert_true(type(symbols) == "table" and #symbols > 0, "documentSymbol returned no symbols")

  local edits = request(bufnr, "textDocument/formatting", {
    textDocument = text_document,
    options = { tabSize = 2, insertSpaces = true },
  })
  assert_true(type(edits) == "table", "formatting did not return a TextEdit array")

  print("PASS: Neovim built-in LSP initialized, attached, returned document symbols, and handled formatting.")
  vim.lsp.stop_client(client_id, true)
end)

if not ok then
  io.stderr:write("FAIL: Neovim VASS LSP runtime E2E: " .. tostring(err) .. "\n")
  vim.cmd("cquit 1")
else
  vim.cmd("qa!")
end
