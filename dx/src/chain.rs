//! Domain logic for walking and rebuilding `fixup!`/`squash!` chains. Calls
//! only into [`crate::gitcli`]'s typed functions - no `Command::new("git")`
//! appears anywhere in this file.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use anyhow::{Result, anyhow, bail};

use crate::gitcli::{self, CommitInfo};

/// `fixup!`/`squash!` subject prefixes are git's own convention (see
/// `git commit --fixup`/`--squash` and `rebase --autosquash`). Returns the
/// remainder after the prefix and its required whitespace, trimmed of
/// surrounding whitespace - or `None` if `subject` isn't a fixup/squash.
fn fixup_remainder(subject: &str) -> Option<String> {
    for prefix in ["fixup!", "squash!"] {
        if let Some(rest) = subject.strip_prefix(prefix) {
            let after_ws = rest.trim_start();
            if after_ws.len() < rest.len() {
                return Some(after_ws.trim_end().to_string());
            }
        }
    }
    None
}

/// Chase a fixup!/squash! chain of arbitrary depth back to its true root.
///
/// `git absorb` names the fixup's target either by SHA (when the target is
/// itself a fixup) or by subject text (the common, first-level case).
/// Either way, if that target's own subject is *also* a fixup!/squash!, keep
/// walking until landing on a commit that isn't.
///
/// When `base` is given, the terminal root must be a strict descendant of
/// it - i.e. still within `base..HEAD`.
pub fn find_root(dir: &Path, sha: &str, base: Option<&str>) -> Result<(String, String)> {
    let mut seen = HashSet::new();
    find_root_inner(dir, sha, base, &mut seen)
}

fn find_root_inner(
    dir: &Path,
    sha: &str,
    base: Option<&str>,
    seen: &mut HashSet<String>,
) -> Result<(String, String)> {
    // Normalize to a full 40-char SHA before touching `seen`: the same
    // commit could otherwise be referred to by different abbreviated forms
    // at different points in the chain, which would defeat cycle detection.
    let mut current = gitcli::rev_parse(dir, sha)?;

    // An explicit loop, not recursion: every step below walks to a strict
    // ancestor of `current` (`rev_parse_verify_commit`/
    // `nearest_ancestor_with_subject` both only ever look further back in
    // history), so there's no need to lean on tail-call elimination Rust
    // doesn't guarantee anyway.
    loop {
        if !seen.insert(current.clone()) {
            bail!("cycle detected resolving fixup chain at {current}");
        }

        let subject = gitcli::commit_subject(dir, &current)?;
        let Some(remainder) = fixup_remainder(&subject) else {
            if let Some(base) = base
                && (current == base || !gitcli::is_ancestor(dir, base, &current))
            {
                bail!(
                    "{current}: fixup root is at or before base {base}; refusing to attribute a fixup to published history"
                );
            }
            return Ok((current, subject));
        };

        // If the remainder resolves to an actual commit object, `git absorb`
        // named the target by SHA (it's itself a fixup). Otherwise it's a
        // plain subject string, the common first-level case.
        if let Some(target) = gitcli::rev_parse_verify_commit(dir, &remainder) {
            if !gitcli::is_ancestor(dir, &target, &current) {
                bail!("{current}: fixup target {target} is not an ancestor; refusing to guess");
            }
            current = target; // already a full sha from rev-parse
            continue;
        }

        match nearest_ancestor_with_subject(dir, &current, &remainder) {
            Some(ancestor) => current = ancestor, // already a full sha from %H
            None => bail!(
                "{current}: cannot resolve fixup target {remainder:?} - neither a valid commit nor the subject of any ancestor"
            ),
        }
    }
}

/// First (nearest) ancestor of `sha` whose subject line equals `subject`.
fn nearest_ancestor_with_subject(dir: &Path, sha: &str, subject: &str) -> Option<String> {
    gitcli::log_hash_subject_since_parent(dir, sha)?
        .into_iter()
        .find(|(_, s)| s == subject)
        .map(|(sha, _)| sha)
}

/// First (nearest) ancestor of `sha` that some *other* local branch points at
/// directly, or `None` if no such branch exists.
///
/// Stacked PRs share one line of history: `main -> feature/A -> feature/B`
/// means feature/B's early commits are literally feature/A's own commits,
/// still under review on its own PR. The nearest other branch tip reachable
/// from `sha` is exactly that boundary: nothing at or before it should ever
/// become a fixup target here.
pub fn nearest_branch_tip(dir: &Path, sha: &str, exclude_branch: &str) -> Result<Option<String>> {
    let tips: HashMap<String, String> = gitcli::for_each_ref_heads(dir)?
        .into_iter()
        .filter(|(_, branch)| branch != exclude_branch)
        .collect();
    if tips.is_empty() {
        return Ok(None);
    }

    let Some(ancestors) = gitcli::rev_list_topo_order_since_parent(dir, sha) else {
        return Ok(None);
    };
    Ok(ancestors.into_iter().find(|sha| tips.contains_key(sha)))
}

/// Auto-detect a fixup floor from stacked branches when the user didn't pass
/// a base explicitly, instead of leaving the chain-walk fully unbounded.
pub fn default_base(dir: &Path, branch: &str, head: &str) -> Result<Option<String>> {
    let boundary = nearest_branch_tip(dir, head, branch)?;
    if boundary.is_none() {
        tracing::warn!(
            "no other local branch found in HEAD's history; running unbounded (pass BASE explicitly to set a floor)"
        );
    }
    Ok(boundary)
}

/// `symbolic-ref` only succeeds when HEAD points *at a branch* rather than
/// directly at a commit; detached HEAD isn't a bug, it's a state this
/// workflow deliberately refuses to operate in, since there's no branch ref
/// for `update-ref` to move.
pub fn current_branch(dir: &Path) -> Result<String> {
    gitcli::symbolic_ref_short_head(dir)
        .ok_or_else(|| anyhow!("HEAD is detached; the fixup workflow requires a branch"))
}

/// Recreate a commit with the same tree but a corrected subject. Preserves
/// the original author/committer identity and dates exactly - this is a
/// pure relabeling, not a new authorial change.
pub fn rebuild(
    dir: &Path,
    info: &CommitInfo,
    new_parent: &str,
    new_subject: &str,
) -> Result<String> {
    let message = if info.body.is_empty() {
        new_subject.to_string()
    } else {
        format!("{new_subject}\n\n{}", info.body)
    };
    gitcli::commit_tree(dir, info, new_parent, &message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    /// A minimal real repo with one commit, just to obtain a valid commit
    /// SHA for `rev-parse` to resolve - this test seeds the cycle guard
    /// directly rather than constructing pathological ancestry, since a real
    /// cycle can't arise from ordinary git history (every step in
    /// `find_root` walks to a strict ancestor).
    fn init_repo_with_one_commit() -> (tempfile::TempDir, String) {
        let dir = tempfile::tempdir().unwrap();
        let run = |args: &[&str]| {
            let status = Command::new("git")
                .args(args)
                .current_dir(dir.path())
                .status()
                .unwrap();
            assert!(status.success(), "git {args:?} failed");
        };
        run(&["init", "-q"]);
        run(&["config", "user.name", "Test"]);
        run(&["config", "user.email", "test@example.com"]);
        run(&["commit", "--allow-empty", "-q", "-m", "root commit"]);

        let head = Command::new("git")
            .args(["rev-parse", "HEAD"])
            .current_dir(dir.path())
            .output()
            .unwrap();
        let sha = String::from_utf8(head.stdout).unwrap().trim().to_string();
        (dir, sha)
    }

    #[test]
    fn find_root_detects_seeded_cycle() {
        let (dir, sha) = init_repo_with_one_commit();

        let mut seen = HashSet::new();
        seen.insert(sha.clone());

        let err = find_root_inner(dir.path(), &sha, None, &mut seen).unwrap_err();
        assert!(err.to_string().contains("cycle detected"));
    }
}
