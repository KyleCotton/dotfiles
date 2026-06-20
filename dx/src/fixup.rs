//! Orchestrates `dx fixup`: run absorb, then walk and reword every newly
//! created fixup commit back to its true root.

use anyhow::{Result, anyhow};

use crate::{absorb, chain, cli::FixupArgs, gitcli, report};

pub fn run(args: FixupArgs) -> Result<()> {
    // The one place this crate reads the process's current working
    // directory - everywhere else takes it as an explicit parameter, so the
    // rest of the crate (and its tests) never depend on process-global state.
    let dir = std::env::current_dir()?;
    let dir = dir.as_path();

    let branch = chain::current_branch(dir)?;
    let pre_absorb_tip = gitcli::rev_parse(dir, "HEAD")?;

    let base: Option<String> = match &args.base {
        Some(b) => Some(
            gitcli::rev_parse_verify_commit(dir, b)
                .ok_or_else(|| anyhow!("{b}: not a valid commit"))?,
        ),
        None => chain::default_base(dir, &branch, &pre_absorb_tip)?,
    };

    // Any failure here is a hard failure, regardless of whether git-absorb
    // happened to leave new commits behind - unlike the Python original,
    // which only treated a nonzero exit as fatal when new commits also
    // existed, silently reporting success on a failure that left none.
    absorb::run_absorb(dir, &args, base.as_deref())?;

    let new_commits = gitcli::rev_list_reverse_range(dir, &pre_absorb_tip, "HEAD")?;
    let pre_rewrite_tip = gitcli::rev_parse(dir, "HEAD")?;

    if new_commits.is_empty() {
        return Ok(());
    }

    // Pass 1: read-only planning. If any commit can't be resolved, this
    // returns before Pass 2 ever calls commit-tree/update-ref, so a failure
    // never leaves history half-rewritten.
    let mut plan = Vec::with_capacity(new_commits.len());
    for sha in &new_commits {
        let (_, root_subject) = chain::find_root(dir, sha, base.as_deref())?;
        let original_subject = gitcli::commit_subject(dir, sha)?;
        plan.push((sha.clone(), original_subject, root_subject));
    }

    // Pass 2: rebuild only what needs a corrected subject, chaining parents
    // forward for everything after the first rewrite point.
    let mut results: Vec<(String, String)> = Vec::with_capacity(plan.len());
    let mut rebuilding = false;
    let mut new_parent: Option<String> = None;
    for (old_sha, original_subject, root_subject) in plan {
        let desired_subject = format!("fixup! {root_subject}");

        if !rebuilding && original_subject == desired_subject {
            results.push((old_sha, root_subject));
            continue;
        }

        rebuilding = true;
        let info = gitcli::commit_info(dir, &old_sha)?;
        let parent = new_parent.clone().unwrap_or_else(|| info.parent.clone());
        let new_sha = chain::rebuild(dir, &info, &parent, &desired_subject)?;
        new_parent = Some(new_sha.clone());
        results.push((new_sha, root_subject));
    }

    if rebuilding {
        let new_parent = new_parent.expect("rebuilding implies at least one rebuild happened");
        // The three-argument form of `update-ref` is a compare-and-swap: it
        // only moves the branch if it currently points at `pre_rewrite_tip`,
        // instead of silently overwriting a concurrent change.
        gitcli::update_ref_cas(
            dir,
            &format!("refs/heads/{branch}"),
            &new_parent,
            &pre_rewrite_tip,
        )?;
    }

    report::report(dir, &results)
}
