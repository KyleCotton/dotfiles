return {
  "olimorris/codecompanion.nvim",
  version = "^19.0.0",
  dependencies = {
    "nvim-lua/plenary.nvim",
    "nvim-treesitter/nvim-treesitter",
  },
  opts = {
    interactions = {
      -- ACP adapter that shells out to `claude-agent-acp`, reusing the
      -- Claude Pro/Max subscription auth from `claude setup-token`
      -- rather than requiring a separate Anthropic API key.
      chat = {
        adapter = "claude_code",
      },
    },
  },
  config = function(_, opts)
    require('codecompanion').setup(opts)

    vim.keymap.set('n', '<leader>ac', '<cmd>CodeCompanionChat Toggle<cr>', { desc = '[A]I [C]hat' })
    vim.keymap.set({ 'n', 'v' }, '<leader>aa', '<cmd>CodeCompanionActions<cr>', { desc = '[A]I [A]ctions' })
    vim.keymap.set('v', '<leader>ax', '<cmd>CodeCompanionChat Add<cr>', { desc = '[A]I add selection' })
  end,
}
