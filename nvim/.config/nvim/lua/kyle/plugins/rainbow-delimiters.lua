local rainbow_colors = require 'kyle.rainbow_colors'

return {
  -- Colors matching brackets/parens by nesting depth (tree-sitter based)
  'HiPhish/rainbow-delimiters.nvim',
  event = { 'BufReadPost', 'BufNewFile' },
  config = function()
    local groups = {
      'RainbowDelimiterRed',
      'RainbowDelimiterYellow',
      'RainbowDelimiterBlue',
      'RainbowDelimiterOrange',
      'RainbowDelimiterGreen',
      'RainbowDelimiterViolet',
      'RainbowDelimiterCyan',
    }

    for i, group in ipairs(groups) do
      vim.api.nvim_set_hl(0, group, { fg = rainbow_colors[i] })
    end

    vim.g.rainbow_delimiters = { highlight = groups }
  end,
}
