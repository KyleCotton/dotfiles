-- Bridges Neovim to a Claude Code session running in its own tmux pane
-- (window named "claude"), rather than opening a terminal inside Neovim.
-- Files Claude edits get picked up automatically via the autoread +
-- :checktime autocmd in kyle.core.options.
return {
  'samir-roy/code-bridge.nvim',
  cmd = {
    'CodeBridgeTmux',
    'CodeBridgeTmuxAll',
    'CodeBridgeTmuxInteractive',
    'CodeBridgeTmuxDiff',
    'CodeBridgeTmuxDiffStaged',
    'CodeBridgeTmuxRecent',
    'CodeBridgeTmuxDiagnostics',
    'CodeBridgeQuery',
    'CodeBridgeChat',
    'CodeBridgeHide',
    'CodeBridgeShow',
    'CodeBridgeWipe',
  },
  opts = {
    interactive = {
      use_telescope = true,
    },
  },
  keys = {
    { '<leader>as', ':CodeBridgeTmux<CR>', mode = { 'n', 'v' }, desc = '[A]gent: [S]end file/selection' },
    { '<leader>ai', ':CodeBridgeTmuxInteractive<CR>', mode = { 'n', 'v' }, desc = '[A]gent: [I]nteractive prompt' },
    { '<leader>ad', ':CodeBridgeTmuxDiff<CR>', desc = '[A]gent: send git [D]iff' },
    { '<leader>aq', ':CodeBridgeQuery<CR>', mode = { 'n', 'v' }, desc = '[A]gent: [Q]uick chat with context' },
  },
}
