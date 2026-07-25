-- xtask-project formatting (cargo xtask fmt, whole-project, no file
-- targeting) is handled outside conform entirely - see kyle.format for why.
-- Conform only ever handles the plain-tool fallback case here.
return {
  'stevearc/conform.nvim',
  event = { 'BufWritePre' },
  cmd = { 'ConformInfo' },
  opts = {
    formatters = {
      -- Sort imports + autofix lint issues, then format style, all via
      -- ruff. Combined into one shell pipeline rather than 3 separate
      -- formatters_by_ft entries so it's a single atomic step.
      ruff_all = {
        command = 'sh',
        args = {
          '-c',
          'ruff check --fix --exit-zero --force-exclude --stdin-filename "$1" - | ruff format --force-exclude --stdin-filename "$1" -',
          'ruff_all',
          '$FILENAME',
        },
        stdin = true,
      },
    },
    formatters_by_ft = {
      rust = { 'rustfmt' },
      python = { 'ruff_all' },
    },
    -- Handles every filetype above; xtask projects are skipped here (their
    -- BufWritePre run is harmless but redundant) and handled for real by
    -- the BufWritePost autocmd below, since xtask needs the file already
    -- on disk, not the pre-write buffer.
    format_on_save = {
      timeout_ms = 1000,
      lsp_format = 'fallback',
    },
  },
  config = function(_, opts)
    require('conform').setup(opts)

    vim.api.nvim_create_autocmd('BufWritePost', {
      pattern = '*',
      callback = function(args)
        if vim.bo[args.buf].buftype == '' then
          require('kyle.format').format_on_save(args.buf)
        end
      end,
    })
  end,
}
