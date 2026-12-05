//! Build script: puts the short git hash into `ROTLAND_GIT_HASH` for the crash folder (R70-06).
//! Falls back to `unknown` when git is missing or this is not a git checkout.
use std::path::Path;
use std::process::Command;

/// Runs `git` in the workspace root (`..`) and returns its trimmed stdout, if it worked.
fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git")
        .args(args)
        .current_dir("..")
        .output()
        .ok()
        .filter(|o| o.status.success())?;
    let text = String::from_utf8(out.stdout).ok()?;
    let text = text.trim().to_string();
    (!text.is_empty()).then_some(text)
}

fn main() {
    let hash = git(&["rev-parse", "--short", "HEAD"]).unwrap_or_else(|| "unknown".to_string());
    println!("cargo:rustc-env=ROTLAND_GIT_HASH={hash}");
    // `--git-path` also works in a worktree, where `.git` is a file, not a folder.
    for name in ["HEAD", "refs"] {
        if let Some(path) = git(&["rev-parse", "--git-path", name]) {
            let full = Path::new("..").join(path);
            println!("cargo:rerun-if-changed={}", full.display());
        }
    }
}
