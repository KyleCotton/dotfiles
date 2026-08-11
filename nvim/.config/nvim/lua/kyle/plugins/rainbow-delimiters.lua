-- Muted depth palette for rainbow-delimiters.nvim, using modus_vivendi's
-- desaturated "_faint" foreground variants.
local rainbow_colors = {
  '#ff9580', -- red_faint
  '#d2b580', -- yellow_faint
  '#82b0ec', -- blue_faint
  '#c0965b', -- gold
  '#88ca9f', -- green_faint
  '#caa6df', -- magenta_faint
  '#9ac8e0', -- cyan_faint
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
