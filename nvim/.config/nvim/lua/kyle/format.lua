-- `cargo xtask fmt` (a project-local Rust task runner) takes no file
-- argument in practice - it only knows how to reformat the whole project
-- in place. conform.nvim has no safe way to represent that (its per-buffer
-- "temp file" model always deletes whatever `ctx.filename` points at
-- afterward, so pointing it at the real file causes data loss). So this
-- bypasses conform entirely for xtask projects: save, shell out to
-- `cargo xtask fmt` from the project root, then let `:checktime` (see
-- kyle.core.options) pick up whatever changed on disk. Everything else
-- still goes through conform as normal.
local M = {}

local function xtask_root(bufnr)
  local dirname = vim.fs.dirname(vim.api.nvim_buf_get_name(bufnr))
  return vim.fs.root(dirname, 'xtask')
end

local function run_xtask_fmt(root)
  -- Silent on success, matching conform's own formatting - only speaks up
  -- on failure, same as conform's own notify_on_error behavior.
  vim.system({ 'cargo', 'xtask', 'fmt' }, { cwd = root, text = true }, function(result)
    vim.schedule(function()
      if result.code ~= 0 then
        vim.notify(
          'cargo xtask fmt failed (exit ' .. result.code .. '):\n' .. (result.stderr or ''),
          vim.log.levels.ERROR
        )
        return
      end
      vim.cmd('silent checktime')
    end)
  end)
end

--- Formats the current buffer. If the project has an `xtask/` directory,
--- saves first (xtask formats whatever is on disk, not the buffer) and
--- runs the whole-project `cargo xtask fmt` instead of conform.
function M.format()
  local bufnr = vim.api.nvim_get_current_buf()
  local root = xtask_root(bufnr)

  if not root then
    require('conform').format { bufnr = bufnr, async = true, lsp_format = 'fallback' }
    return
  end

  if vim.bo[bufnr].modified then
    -- The write triggers BufWritePost, which runs format_on_save below -
    -- that's what actually runs xtask fmt here, not this function directly.
    vim.api.nvim_buf_call(bufnr, function()
      vim.cmd('silent write')
    end)
  else
    -- Nothing to save, so nothing will trigger BufWritePost - run it directly.
    run_xtask_fmt(root)
  end
end

--- For the BufWritePost autocmd. Non-xtask projects are already fully
--- handled by conform's own format_on_save (BufWritePre, so the formatted
--- result lands in the same write) - this only has something to do for
--- xtask projects, where the write has already happened by the time this
--- runs, so there's no need to save first.
function M.format_on_save(bufnr)
  local root = xtask_root(bufnr)
  if root then
    run_xtask_fmt(root)
  end
end

return M
