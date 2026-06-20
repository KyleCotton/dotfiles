// Each tests/*.rs file compiles this module separately, and no single test
// file uses every helper below - that's expected, not dead code.
#![allow(dead_code)]

use std::path::Path;
use std::process::Command;

/// A throwaway real git repo for exercising `dx`'s logic against real
/// ancestry/ref semantics, instead of a mocked approximation of them.
pub struct TestRepo {
    dir: tempfile::TempDir,
}

impl TestRepo {
    pub fn init() -> Self {
        let dir = tempfile::tempdir().expect("create tempdir");
        let repo = TestRepo { dir };
        repo.git(&["init", "-q"]);
        repo.git(&["config", "user.name", "Test"]);
        repo.git(&["config", "user.email", "test@example.com"]);
        repo
    }

    pub fn path(&self) -> &Path {
        self.dir.path()
    }

    pub fn git(&self, args: &[&str]) -> String {
        let output = Command::new("git")
            .args(args)
            .current_dir(self.path())
            .output()
            .expect("spawn git");
        assert!(
            output.status.success(),
            "git {args:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8(output.stdout).expect("git output is utf8")
    }

    pub fn head(&self) -> String {
        self.git(&["rev-parse", "HEAD"]).trim().to_string()
    }

    pub fn subject_of(&self, sha: &str) -> String {
        self.git(&["log", "-1", "--format=%s", sha])
            .trim()
            .to_string()
    }

    /// A real commit with no content changes - fine for chain-walking tests,
    /// which only ever look at subjects and ancestry, never diffs.
    pub fn commit(&self, message: &str) -> String {
        self.git(&["commit", "--allow-empty", "-q", "-m", message]);
        self.head()
    }

    /// A fixup commit naming `target_subject` by subject text - git-absorb's
    /// own first-level naming style.
    pub fn fixup_by_subject(&self, target_subject: &str) -> String {
        self.commit(&format!("fixup! {target_subject}"))
    }

    /// A fixup commit naming `target_sha` by SHA - git-absorb's style once
    /// the target is itself already a fixup.
    pub fn fixup_by_sha(&self, target_sha: &str) -> String {
        self.commit(&format!("fixup! {target_sha}"))
    }

    pub fn write_file(&self, name: &str, contents: &str) {
        std::fs::write(self.path().join(name), contents).expect("write file");
    }

    pub fn stage(&self, name: &str) {
        self.git(&["add", name]);
    }
}
