-- Vivid depth palette for rainbow-delimiters.nvim, using modus_vivendi's
-- plain saturated foreground variants.
local rainbow_colors = {
  '#ff5f59', -- red
  '#d0bc00', -- yellow
  '#2fafff', -- blue
  '#db7b5f', -- rust (orange)
  '#44bc44', -- green
  '#b6a0ff', -- magenta_cooler (violet)
  '#00d3d0', -- cyan
}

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
