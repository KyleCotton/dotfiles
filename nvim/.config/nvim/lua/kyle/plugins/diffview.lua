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

-- `diff_buf_win_enter` hook: appends the commit's subject line to the
-- OURS/THEIRS/BASE winbar labels in the merge tool (which otherwise only
-- show the short hash + ref names), so there's no need to `git log` it.
local function annotate_merge_pane_winbar(_, winid, ctx)
  -- Only the OURS ("a"), THEIRS ("c"), and BASE ("d") panes are tied to a
  -- specific commit; LOCAL ("b") is the working tree, skip it.
  if ctx.symbol ~= 'a' and ctx.symbol ~= 'c' and ctx.symbol ~= 'd' then
    return
  end

  local winbar = vim.wo[winid].winbar
  if not winbar or winbar:find(': ', 1, true) then
    -- No label to annotate, or already annotated on a previous entry.
    return
  end

  local hash = winbar:match('%x%x%x%x%x%x%x%x%x%x')
  if not hash then
    return
  end

  local subject = vim.fn.system({ 'git', 'log', '-1', '--format=%s', hash }):gsub('\n$', '')
  if vim.v.shell_error == 0 and subject ~= '' then
    vim.wo[winid].winbar = winbar .. ': ' .. subject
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
      hooks = {
        diff_buf_win_enter = annotate_merge_pane_winbar,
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
