vim.filetype.add({
    extension = {
        nut = "squirrel"
    }
})

local function dir_uri(path)
    if not path or path == "" then
        return nil
    end
    if not path:match("/$") then
        path = path .. "/"
    end
    return vim.uri_from_fname(path)
end

local server = vim.fn.expand("~/.local/share/tf2-vscript-ls/tf2-vscript-ls")
local stdlib = vim.fn.expand("~/.local/share/tf2-vscript-ls/vscript_lib")
local tf2_root = vim.fn.expand("~/.steam/steam/steamapps/common/Team Fortress 2/tf")

vim.lsp.config("tf2vscript", {
    cmd = {server},
    filetypes = {"squirrel"},
    root_markers = {".git"},
    init_options = {
        stdLibUrl = dir_uri(stdlib),
        tf2RootUrl = dir_uri(tf2_root),
        unusedVariables = "hint",
        unreachableCode = "warn",
        inlayHints = {
            typeHints = true,
            enumMemberValue = true,
            parameterHints = true,
            returnValueHints = true
        },
        workspaceDiagnostics = false
    }
})

vim.lsp.enable("tf2vscript")
vim.lsp.inlay_hint.enable(true)
