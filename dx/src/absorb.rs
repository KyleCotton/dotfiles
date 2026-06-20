//! Bridges `git_absorb::run`'s required `&slog::Logger` into this crate's
//! `tracing`-based logging, and maps our CLI flags onto `git_absorb::Config`.
//!
//! `git_absorb::run(logger: &slog::Logger, config: &Config)` is a hard
//! requirement of the `git-absorb` crate's public API - we don't control
//! its signature. Rather than adopting `slog` throughout `dx`, it's confined
//! to the couple of lines below: `slog_stdlog::StdLog` is a `slog::Drain`
//! that forwards every record into the `log` facade, and `tracing_log`'s
//! `LogTracer` (installed once in `main.rs`) forwards everything from `log`
//! into the active `tracing::Subscriber`. So git-absorb's own log output
//! lands in the same place as the rest of `dx`'s `tracing` events.

use std::path::Path;

use anyhow::Result;
use slog::Drain;

use crate::cli::FixupArgs;

pub fn run_absorb(dir: &Path, args: &FixupArgs, base: Option<&str>) -> Result<()> {
    // `git_absorb::run` resolves the repo via `git2::Repository::open_from_env`,
    // which (like plain `git`) walks up from the process cwd - so it must
    // match the same `dir` every other call in this crate operates against.
    std::env::set_current_dir(dir)?;

    let logger = slog::Logger::root(slog_stdlog::StdLog.fuse(), slog::o!());

    let rebase_options: Vec<&str> = args.rebase_options.iter().map(String::as_str).collect();

    // git-absorb's own `main.rs` expands `--force` into both
    // `force_author`/`force_detach` before constructing `Config`, since
    // `Config` itself has no combined `force` field.
    let config = git_absorb::Config {
        dry_run: args.dry_run,
        no_limit: args.no_limit,
        force_author: args.force_author || args.force,
        force_detach: args.force_detach || args.force,
        base,
        and_rebase: args.and_rebase,
        rebase_options: &rebase_options,
        whole_file: args.whole_file,
        one_fixup_per_commit: args.one_fixup_per_commit,
        squash: args.squash,
        message: args.message.as_deref(),
    };

    git_absorb::run(&logger, &config)
}
