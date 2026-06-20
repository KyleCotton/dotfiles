mod common;

use assert_cmd::Command;
use common::TestRepo;

#[test]
fn fixup_reworks_a_staged_change_into_a_correctly_named_fixup() {
    let repo = TestRepo::init();

    repo.write_file("a.txt", "one\ntwo\nthree\n");
    repo.stage("a.txt");
    let root = repo.commit("feat: add widget");
    let root_subject = repo.subject_of(&root);

    // Simulate the `fixup` git alias's `git add --update`: edit a line the
    // root commit introduced, and stage it, without creating a new commit.
    repo.write_file("a.txt", "one\ntwo-changed\nthree\n");
    repo.stage("a.txt");

    let pre_tip = repo.head();

    Command::cargo_bin("dx")
        .unwrap()
        .arg("fixup")
        .current_dir(repo.path())
        .assert()
        .success()
        .stdout(predicates::str::contains(&root_subject));

    let post_tip = repo.head();
    assert_ne!(pre_tip, post_tip, "fixup should have created a new commit");

    let new_subject = repo.subject_of(&post_tip);
    assert_eq!(new_subject, format!("fixup! {root_subject}"));
}
