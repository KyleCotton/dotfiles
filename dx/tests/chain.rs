mod common;

use common::TestRepo;

#[test]
fn single_hop_fixup_resolves_to_root() {
    let repo = TestRepo::init();
    let root = repo.commit("feat: add widget");
    let root_subject = repo.subject_of(&root);
    let fixup = repo.fixup_by_subject(&root_subject);

    let (resolved_sha, resolved_subject) = dx::chain::find_root(repo.path(), &fixup, None).unwrap();

    assert_eq!(resolved_sha, root);
    assert_eq!(resolved_subject, root_subject);
}

#[test]
fn multi_hop_fixup_of_fixup_resolves_to_true_root() {
    let repo = TestRepo::init();
    let root = repo.commit("feat: add widget");
    let root_subject = repo.subject_of(&root);
    // First-level fixup, named by subject text (git-absorb's common case).
    let fixup_a = repo.fixup_by_subject(&root_subject);
    // A fixup targeting a fixup - git-absorb names this one by SHA instead.
    let fixup_b = repo.fixup_by_sha(&fixup_a);

    let (resolved_sha, resolved_subject) =
        dx::chain::find_root(repo.path(), &fixup_b, None).unwrap();

    assert_eq!(resolved_sha, root);
    assert_eq!(resolved_subject, root_subject);
}

#[test]
fn refuses_root_at_or_before_base() {
    let repo = TestRepo::init();
    let root = repo.commit("feat: add widget");
    let root_subject = repo.subject_of(&root);
    let fixup = repo.fixup_by_subject(&root_subject);

    // `base` is the root itself, so the resolved root is "at" base.
    let err = dx::chain::find_root(repo.path(), &fixup, Some(&root)).unwrap_err();

    assert!(
        err.to_string().contains("at or before base"),
        "unexpected error: {err}"
    );
}

#[test]
fn resolves_past_a_base_that_is_a_strict_ancestor() {
    let repo = TestRepo::init();
    let base = repo.commit("chore: repo scaffolding");
    let root = repo.commit("feat: add widget");
    let root_subject = repo.subject_of(&root);
    let fixup = repo.fixup_by_subject(&root_subject);

    let (resolved_sha, _) = dx::chain::find_root(repo.path(), &fixup, Some(&base)).unwrap();

    assert_eq!(resolved_sha, root);
}
