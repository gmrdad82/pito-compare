use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn said(out: &Output) -> String {
    format!(
        "exit {:?}\n{}{}",
        out.status.code(),
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
}

fn installed(name: &str) -> bool {
    Command::new(name)
        .arg("--version")
        .output()
        .is_ok_and(|out| out.status.success())
}

fn scripts() -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(root().join("bin"))
        .expect("bin/")
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .collect();
    found.sort();
    found
}

#[test]
fn shellcheck_passes_on_every_script() {
    let scripts = scripts();
    assert!(scripts.len() >= 5, "{scripts:?}");
    if !installed("shellcheck") {
        eprintln!("shellcheck is not installed here, so the scripts are not linted");
        return;
    }
    let out = Command::new("shellcheck")
        .args(&scripts)
        .current_dir(root())
        .output()
        .expect("shellcheck runs");
    assert!(out.status.success(), "{}", said(&out));
}

#[test]
fn the_library_lints_clean_without_the_command_line() {
    let out = Command::new(env!("CARGO"))
        .args([
            "clippy",
            "--lib",
            "--no-default-features",
            "--locked",
            "--",
            "-D",
            "warnings",
        ])
        .current_dir(root())
        .output()
        .expect("cargo clippy runs");
    assert!(out.status.success(), "{}", said(&out));
}
