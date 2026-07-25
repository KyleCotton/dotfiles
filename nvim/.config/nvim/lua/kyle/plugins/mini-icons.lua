return {
  'echasnovski/mini.icons',
  config = function()
    require('mini.icons').setup()
    -- Lets plugins that specifically require('nvim-web-devicons') work too.
    require('mini.icons').mock_nvim_web_devicons()
  end,
}
