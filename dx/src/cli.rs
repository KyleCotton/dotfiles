use clap::{Args, Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(name = "dx", about = "Kyle's umbrella developer-experience CLI")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Run `git absorb`, then reword every newly created fixup commit so its
    /// subject always names the true original commit - chasing through any
    /// number of fixup-of-fixup levels - and copy the resulting short
    /// SHA(s) to the clipboard.
    Fixup(FixupArgs),
}

/// Mirrors git-absorb's own flag set (see its `src/main.rs`) so muscle
/// memory transfers directly, minus `--gen-completions` (bin-only, not
/// relevant when calling the library in-process).
#[derive(Debug, Args)]
pub struct FixupArgs {
    /// Commit, branch, or tag below which nothing may become a fixup
    /// target (typically your main branch); forwarded to git-absorb and
    /// additionally enforced when resolving fixup chains
    pub base: Option<String>,

    /// Don't make any actual changes
    #[arg(long, short = 'n')]
    pub dry_run: bool,

    /// Remove absorb stack limit. Be careful with this
    #[arg(long)]
    pub no_limit: bool,

    /// Generate fixups to commits not made by you
    #[arg(long)]
    pub force_author: bool,

    /// Generate fixups even when on a non-branch (detached) HEAD
    #[arg(long)]
    pub force_detach: bool,

    /// Skip all safety checks as if all --force-* flags were given
    #[arg(long, short = 'f')]
    pub force: bool,

    /// Display more output
    #[arg(long, short = 'v')]
    pub verbose: bool,

    /// Run rebase if successful
    #[arg(long, short = 'r')]
    pub and_rebase: bool,

    /// Extra arguments to pass to git rebase. Only valid if --and-rebase is set
    #[arg(last = true)]
    pub rebase_options: Vec<String>,

    /// Match the change against the complete file
    #[arg(long, short = 'w')]
    pub whole_file: bool,

    /// Only generate one fixup per commit
    #[arg(long, short = 'F')]
    pub one_fixup_per_commit: bool,

    /// Create squash commits instead of fixup
    #[arg(long, short = 's')]
    pub squash: bool,

    /// Commit message body that is given to all fixup commits
    #[arg(long, short = 'm')]
    pub message: Option<String>,
}
