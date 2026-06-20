//! The git-CLI seam: every `Command::new("git")` invocation in this crate
//! lives here, behind small typed functions. `chain.rs` and `fixup.rs` never
//! shell out directly - they only call functions in this module. That keeps
//! a future migration to `git2` scoped to this one file.
//!
//! Every function takes an explicit `dir: &Path` naming the repo to operate
//! in, rather than relying on the process's current working directory.
//! `fixup::run` reads `std::env::current_dir()` exactly once, at the top -
//! the one place this crate actually cares where the user invoked it from -
//! and threads it down from there. That keeps tests free to run fully in
//! parallel against their own temp repos instead of serializing on a
//! process-global `set_current_dir`.

use std::collections::HashMap;
use std::path::Path;
use std::process::Command;

use anyhow::{Result, anyhow, bail};

/// ASCII "unit separator" - a real but essentially never-typed control
/// character, used to join git format-string fields whose values (commit
/// subjects, bodies) can legitimately contain anything else.
pub const FIELD_SEP: &str = "\u{1f}";

/// Run a git command, returning an error (with git's stderr) on failure.
fn run(dir: &Path, args: &[&str]) -> Result<String> {
    run_with_env(dir, args, None)
}

/// Run a git command with extra environment variables set, returning an
/// error (with git's stderr) on failure.
fn run_with_env(
    dir: &Path,
    args: &[&str],
    env: Option<&HashMap<String, String>>,
) -> Result<String> {
    let mut cmd = Command::new("git");
    cmd.args(args).current_dir(dir);
    if let Some(env) = env {
        cmd.envs(env);
    }
    let output = cmd.output()?;
    if !output.status.success() {
        bail!(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Run a git command, returning `None` instead of an error on failure.
fn run_probe(dir: &Path, args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Run a git command purely for its exit code, discarding any output.
fn check(dir: &Path, args: &[&str]) -> bool {
    Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// `None` when HEAD is detached (points directly at a commit rather than a
/// branch ref).
pub fn symbolic_ref_short_head(dir: &Path) -> Option<String> {
    run_probe(dir, &["symbolic-ref", "--short", "-q", "HEAD"]).map(|s| s.trim().to_string())
}

pub fn rev_parse(dir: &Path, rev: &str) -> Result<String> {
    Ok(run(dir, &["rev-parse", rev])?.trim().to_string())
}

/// `rev-parse --verify --quiet <rev>^{commit}`: resolves `rev` down to a
/// commit object, or `None` if it isn't a valid reference to one at all
/// (e.g. a plain fixup-subject string rather than a SHA).
pub fn rev_parse_verify_commit(dir: &Path, rev: &str) -> Option<String> {
    let peeled = format!("{rev}^{{commit}}");
    run_probe(dir, &["rev-parse", "--verify", "--quiet", &peeled]).map(|s| s.trim().to_string())
}

pub fn rev_parse_short(dir: &Path, sha: &str) -> Result<String> {
    Ok(run(dir, &["rev-parse", "--short", sha])?.trim().to_string())
}

/// `merge-base --is-ancestor`: a plumbing command that only signals via exit
/// code, with no stdout either way.
pub fn is_ancestor(dir: &Path, ancestor: &str, descendant: &str) -> bool {
    check(dir, &["merge-base", "--is-ancestor", ancestor, descendant])
}

pub fn commit_subject(dir: &Path, sha: &str) -> Result<String> {
    Ok(run(dir, &["log", "-1", "--format=%s", sha])?
        .trim()
        .to_string())
}

/// `%H<FIELD_SEP>%s` for every commit in `sha^`'s history (newest first),
/// parsed into (sha, subject) pairs. `None` if `sha` has no parent (a root
/// commit).
pub fn log_hash_subject_since_parent(dir: &Path, sha: &str) -> Option<Vec<(String, String)>> {
    let format_arg = format!("--format=%H{FIELD_SEP}%s");
    let rev = format!("{sha}^");
    let raw = run_probe(dir, &["log", &format_arg, &rev])?;
    Some(
        raw.lines()
            .filter_map(|line| line.split_once(FIELD_SEP))
            .map(|(sha, subject)| (sha.to_string(), subject.to_string()))
            .collect(),
    )
}

/// `objectname refname:short` for every local branch, parsed into
/// (sha, branch name) pairs.
pub fn for_each_ref_heads(dir: &Path) -> Result<Vec<(String, String)>> {
    let raw = run(
        dir,
        &[
            "for-each-ref",
            "--format=%(objectname) %(refname:short)",
            "refs/heads/",
        ],
    )?;
    Ok(raw
        .lines()
        .filter_map(|line| line.split_once(' '))
        .map(|(sha, branch)| (sha.to_string(), branch.to_string()))
        .collect())
}

/// `rev-list --topo-order <sha>^`: ancestors of sha strictly before sha
/// itself, nearest first. `None` if `sha` has no parent (a root commit).
pub fn rev_list_topo_order_since_parent(dir: &Path, sha: &str) -> Option<Vec<String>> {
    let rev = format!("{sha}^");
    let raw = run_probe(dir, &["rev-list", "--topo-order", &rev])?;
    Some(raw.split_whitespace().map(|s| s.to_string()).collect())
}

/// `rev-list --reverse <from>..<to>`: commits reachable from `to` but not
/// `from`, oldest first.
pub fn rev_list_reverse_range(dir: &Path, from: &str, to: &str) -> Result<Vec<String>> {
    let range = format!("{from}..{to}");
    let raw = run(dir, &["rev-list", "--reverse", &range])?;
    Ok(raw.split_whitespace().map(|s| s.to_string()).collect())
}

/// `update-ref <refname> <new> <old>`: the three-argument compare-and-swap
/// form - only moves the ref if it currently points at `old`.
pub fn update_ref_cas(dir: &Path, refname: &str, new_value: &str, old_value: &str) -> Result<()> {
    run(dir, &["update-ref", refname, new_value, old_value])?;
    Ok(())
}

/// The subset of a commit's data needed to recreate it verbatim except for
/// its message, via `commit_tree`.
#[derive(Debug, Clone)]
pub struct CommitInfo {
    pub tree: String,
    pub parent: String,
    pub subject: String,
    pub body: String,
    pub author_name: String,
    pub author_email: String,
    pub author_date: String,
    pub committer_name: String,
    pub committer_email: String,
    pub committer_date: String,
}

const COMMIT_INFO_FIELDS: [&str; 10] = [
    "%T", "%P", "%an", "%ae", "%ad", "%cn", "%ce", "%cd", "%s", "%b",
];

pub fn commit_info(dir: &Path, sha: &str) -> Result<CommitInfo> {
    let format_arg = format!("--format={}", COMMIT_INFO_FIELDS.join(FIELD_SEP));
    let raw = run(dir, &["log", "-1", &format_arg, "--date=raw", sha])?;
    let raw = raw.strip_suffix('\n').unwrap_or(&raw);

    // `splitn(10, ..)`, not `split(..)`: the body (last field) can itself
    // contain the separator byte, so everything remaining after the 9th
    // separator must stay together in one final piece.
    let parts: Vec<&str> = raw.splitn(10, FIELD_SEP).collect();
    let [tree, parents, an, ae, ad, cn, ce, cd, subject, body] = parts[..] else {
        bail!("unexpected `git log` output shape for {sha}");
    };

    // `%P` is a space-separated list of *all* parents (2+ for a merge
    // commit). `git absorb` only ever creates single-parent fixups, so the
    // first (and only) entry is always what we want.
    let parent = parents
        .split_whitespace()
        .next()
        .ok_or_else(|| anyhow!("commit {sha} has no parents"))?
        .to_string();

    Ok(CommitInfo {
        tree: tree.to_string(),
        parent,
        subject: subject.to_string(),
        body: body.to_string(),
        author_name: an.to_string(),
        author_email: ae.to_string(),
        author_date: ad.to_string(),
        committer_name: cn.to_string(),
        committer_email: ce.to_string(),
        committer_date: cd.to_string(),
    })
}

/// Recreate a commit with the same tree/author/committer but a new parent
/// and message - the plumbing primitive `git commit` itself is built on, with
/// no index and no working tree involved.
pub fn commit_tree(
    dir: &Path,
    info: &CommitInfo,
    new_parent: &str,
    message: &str,
) -> Result<String> {
    let env = HashMap::from([
        ("GIT_AUTHOR_NAME".to_string(), info.author_name.clone()),
        ("GIT_AUTHOR_EMAIL".to_string(), info.author_email.clone()),
        ("GIT_AUTHOR_DATE".to_string(), info.author_date.clone()),
        (
            "GIT_COMMITTER_NAME".to_string(),
            info.committer_name.clone(),
        ),
        (
            "GIT_COMMITTER_EMAIL".to_string(),
            info.committer_email.clone(),
        ),
        (
            "GIT_COMMITTER_DATE".to_string(),
            info.committer_date.clone(),
        ),
    ]);
    let sha = run_with_env(
        dir,
        &["commit-tree", &info.tree, "-p", new_parent, "-m", message],
        Some(&env),
    )?;
    Ok(sha.trim().to_string())
}
