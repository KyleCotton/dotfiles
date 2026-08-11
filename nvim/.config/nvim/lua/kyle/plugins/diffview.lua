local diffview_toggle = function()
  local diffview = require('diffview')
  local current_diffview = next(require('diffview.lib').views)
  if current_diffview == nil then
    -- Not open so open it.
    diffview.open()
  else
    -- Open so close it.
    diffview.close()
  end
end

return {
  "sindrets/diffview.nvim",
  config = function()
    local actions = require 'diffview.actions'

    require('diffview').setup {
      use_icons = false,

      -- When resolving merge conflicts use the horizontal view.
      view = {
        merge_tool = {
          layout = "diff3_mixed"
        }
      },
      keymaps = {
        -- <CR> opens the entry under the cursor AND focuses its diff,
        -- instead of the default preview-without-leaving-the-panel behavior.
        file_panel = {
          { 'n', '<cr>', actions.focus_entry, { desc = 'Open the diff for the selected entry and focus it' } },
        },
        file_history_panel = {
          { 'n', '<cr>', actions.focus_entry, { desc = 'Open the diff for the selected entry and focus it' } },
        },
      },
      enhanced_diff_hl = {
        a = {
          "DiffAdd:DiffviewDiffAddAsDelete",
          "DiffDelete:DiffviewDiffDelete",
          "DiffChange:DiffviewDiffChangeAsDelete",
          "DiffText:DiffviewDiffTextRed",
        },
        b = {
          "DiffDelete:DiffviewDiffDelete",
          "DiffChange:DiffviewDiffChangeAsAdd",
          "DiffText:DiffviewDiffTextGreen",
        }
      },
    }

    vim.keymap.set('n', '<leader>gd', diffview_toggle, { desc = 'Git [D]iff toggle' })

    local set = vim.opt 
    set.fillchars = set.fillchars + 'diff:╱'
  end
}
