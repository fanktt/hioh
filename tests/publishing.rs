use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT_TEMP_REPOSITORY: AtomicUsize = AtomicUsize::new(0);

struct TemporaryRepository(PathBuf);

impl TemporaryRepository {
    fn create(source: &Path) -> Self {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after the Unix epoch")
            .as_nanos();
        let sequence = NEXT_TEMP_REPOSITORY.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "hioh-publish-test-{}-{timestamp}-{sequence}",
            std::process::id()
        ));

        let output = Command::new("git")
            .args(["clone", "--local", "--no-hardlinks"])
            .arg(source)
            .arg(&path)
            .output()
            .expect("git should be available for the publishing preflight test");
        assert!(
            output.status.success(),
            "git clone failed: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );

        Self(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TemporaryRepository {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn run_preflight(repository: &Path) -> std::process::Output {
    Command::new(env!("CARGO_MANIFEST_DIR").to_owned() + "/scripts/publish-pages.sh")
        .arg("--check")
        .env("HIOH_PUBLISH_ROOT", repository)
        .output()
        .expect("publisher preflight should start")
}

#[test]
fn publishing_preflight_accepts_clean_synchronized_main() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repository = TemporaryRepository::create(source);
    let output = run_preflight(repository.path());

    assert!(
        output.status.success(),
        "clean preflight failed: {}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(String::from_utf8_lossy(&output.stdout).contains("Publishing prerequisites passed"));
}

#[test]
fn publishing_preflight_rejects_unrelated_worktree_changes() {
    let source = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repository = TemporaryRepository::create(source);
    fs::write(
        repository.path().join("unrelated-local-change"),
        "preserve me",
    )
    .expect("test should be able to create an unrelated local file");

    let output = run_preflight(repository.path());

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("working tree is not clean"));
}
