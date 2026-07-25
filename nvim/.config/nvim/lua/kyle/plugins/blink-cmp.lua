return {
  -- Autocompletion
  'saghen/blink.cmp',
  dependencies = {
    -- Snippet Engine
    'L3MON4D3/LuaSnip',

    -- Adds a number of user-friendly snippets
    'rafamadriz/friendly-snippets',
  },
  version = '1.*',
  opts = {
    keymap = {
      preset = 'default',
      ['<C-u>'] = { 'scroll_documentation_up', 'fallback' },
      ['<C-d>'] = { 'scroll_documentation_down', 'fallback' },
    },
    snippets = { preset = 'luasnip' },
    sources = {
      default = { 'lsp', 'path', 'snippets', 'buffer' },
    },
  },
  config = function(_, opts)
    require('luasnip.loaders.from_vscode').lazy_load()
    require('luasnip').config.setup {}

    require('blink.cmp').setup(opts)
  end
}
