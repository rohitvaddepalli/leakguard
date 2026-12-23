use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

fn leakguard_bin() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_leakguard"))
}

fn init_git_repo() -> TempDir {
    let dir = tempfile::tempdir().expect("create temp dir");
    run_git(dir.path(), &["init"]);
    run_git(dir.path(), &["config", "user.email", "test@example.com"]);
    run_git(dir.path(), &["config", "user.name", "Test User"]);
    dir
}

fn run_git(dir: &Path, args: &[&str]) -> Output {
    let out = Command::new("git")
        .current_dir(dir)
        .args(args)
        .output()
        .expect("run git");
    assert!(
        out.status.success(),
        "git {:?} failed: {}",
        args,
        String::from_utf8_lossy(&out.stderr)
    );
    out
}

fn run_leakguard(dir: &Path, args: &[&str]) -> Output {
    Command::new(leakguard_bin())
        .current_dir(dir)
        .args(args)
        .output()
        .expect("run leakguard")
}

#[test]
fn staged_scan_blocks_fake_secret_and_never_prints_full_secret() {
    let repo = init_git_repo();
    let fake_aws = ["AKIA", "IOSFODNN7EXAMPLE"].concat();
    let file_path = repo.path().join("config.env");
    fs::write(&file_path, format!("AWS_KEY={fake_aws}\n")).expect("write file");
    run_git(repo.path(), &["add", "config.env"]);

    let out = run_leakguard(repo.path(), &["scan", "--staged"]);
    assert_eq!(out.status.code(), Some(1));

    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("config.env:1 [aws-access-key] AKIA****MPLE"));
    assert!(!stdout.contains(&fake_aws));
}

#[test]
fn staged_scan_reads_git_index_not_working_tree() {
    let repo = init_git_repo();
    let fake_tok = ["ghp_", "aBcDeFgHiJkLmNoPqRsTuVwXyZ0123456789"].concat();
    let file_path = repo.path().join("app.txt");

    // 1. Stage clean file, then write secret only to working tree.
    fs::write(&file_path, "clean=true\n").expect("write clean");
    run_git(repo.path(), &["add", "app.txt"]);
    fs::write(&file_path, format!("token={fake_tok}\n")).expect("write dirty working tree");

    let clean_out = run_leakguard(repo.path(), &["scan", "--staged"]);
    assert_eq!(clean_out.status.code(), Some(0));

    // 2. Stage secret, then clean the working tree without staging.
    run_git(repo.path(), &["add", "app.txt"]);
    fs::write(&file_path, "clean=true\n").expect("clean working tree");

    let dirty_out = run_leakguard(repo.path(), &["scan", "--staged"]);
    assert_eq!(dirty_out.status.code(), Some(1));
}

#[test]
fn staged_scan_handles_binary_deleted_and_spaces_in_filenames() {
    let repo = init_git_repo();

    // Commit an initial file so we can delete it later.
    let old_file = repo.path().join("old.txt");
    fs::write(&old_file, "hello\n").expect("write old");
    run_git(repo.path(), &["add", "old.txt"]);
    run_git(repo.path(), &["commit", "-m", "init"]);
    run_git(repo.path(), &["rm", "old.txt"]);

    // Stage a binary file containing a fake secret after a NUL byte.
    let fake_aws = ["AKIA", "IOSFODNN7EXAMPLE"].concat();
    let mut bin_bytes = vec![0u8, 159u8, 146u8, 150u8];
    bin_bytes.extend_from_slice(fake_aws.as_bytes());
    fs::write(repo.path().join("blob.bin"), bin_bytes).expect("write binary");
    run_git(repo.path(), &["add", "blob.bin"]);

    // Stage a text file with spaces in its name containing a fake key.
    fs::write(
        repo.path().join("my secrets file.txt"),
        format!("key = {fake_aws}\n"),
    )
    .expect("write spaced file");
    run_git(repo.path(), &["add", "my secrets file.txt"]);

    let out = run_leakguard(repo.path(), &["scan", "--staged"]);
    assert_eq!(out.status.code(), Some(1));

    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("my secrets file.txt:1 [aws-access-key]"));
    assert!(!stdout.contains("blob.bin"));
    assert!(!stdout.contains("old.txt"));
}

#[test]
fn ignore_file_and_inline_allow_suppress_findings() {
    let repo = init_git_repo();
    let fake_aws = ["AKIA", "IOSFODNN7EXAMPLE"].concat();

    fs::write(repo.path().join(".leakguardignore"), "ignored.env\n").expect("write ignore");
    fs::write(
        repo.path().join("ignored.env"),
        format!("AWS_KEY={fake_aws}\n"),
    )
    .expect("write ignored");
    fs::write(
        repo.path().join("allowed.py"),
        format!("KEY = \"{fake_aws}\" # leakguard:allow\n"),
    )
    .expect("write allowed");

    run_git(
        repo.path(),
        &["add", ".leakguardignore", "ignored.env", "allowed.py"],
    );

    let out = run_leakguard(repo.path(), &["scan", "--staged"]);
    assert_eq!(out.status.code(), Some(0));
}

#[test]
fn pre_commit_hook_blocks_fake_key_and_allows_clean_commit() {
    let repo = init_git_repo();

    let install_out = run_leakguard(repo.path(), &["install"]);
    assert_eq!(install_out.status.code(), Some(0));

    let bin_dir = leakguard_bin()
        .parent()
        .expect("bin has parent")
        .to_path_buf();
    let orig_path = std::env::var_os("PATH").unwrap_or_default();
    let mut paths = vec![bin_dir];
    paths.extend(std::env::split_paths(&orig_path));
    let new_path = std::env::join_paths(paths).expect("join PATH");

    // Attempt to commit a fake key -> blocked by pre-commit hook.
    let fake_aws = ["AKIA", "IOSFODNN7EXAMPLE"].concat();
    fs::write(repo.path().join("secrets.txt"), format!("{fake_aws}\n")).expect("write secret");
    run_git(repo.path(), &["add", "secrets.txt"]);

    let blocked = Command::new("git")
        .current_dir(repo.path())
        .env("PATH", &new_path)
        .args(["commit", "-m", "should fail"])
        .output()
        .expect("run git commit");
    assert!(!blocked.status.success());

    // Replace with clean content and commit -> succeeds.
    fs::write(repo.path().join("secrets.txt"), "nothing secret here\n").expect("write clean");
    run_git(repo.path(), &["add", "secrets.txt"]);

    let clean = Command::new("git")
        .current_dir(repo.path())
        .env("PATH", &new_path)
        .args(["commit", "-m", "clean commit"])
        .output()
        .expect("run clean git commit");
    assert!(
        clean.status.success(),
        "clean commit failed: {}",
        String::from_utf8_lossy(&clean.stderr)
    );
}

#[test]
fn tool_errors_exit_with_code_2() {
    let non_repo = tempfile::tempdir().expect("create temp dir");

    let not_git = run_leakguard(non_repo.path(), &["scan", "--staged"]);
    assert_eq!(not_git.status.code(), Some(2));

    let missing_path = run_leakguard(non_repo.path(), &["scan", "does_not_exist.txt"]);
    assert_eq!(missing_path.status.code(), Some(2));
}
