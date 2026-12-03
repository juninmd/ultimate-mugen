use std::{env, fs, path::Path};
fn main() {
    // the release tag is the version source of truth: CI exports it, local builds are marked `-dev`
    println!("cargo:rerun-if-env-changed=UME_RELEASE_VERSION");
    let version = env::var("UME_RELEASE_VERSION")
        .ok()
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| format!("{}-dev", env::var("CARGO_PKG_VERSION").unwrap()));
    println!("cargo:rustc-env=UME_VERSION={version}");
    println!("cargo:rerun-if-changed=.git/HEAD");
    let hash = std::process::Command::new("git")
        .args(["rev-parse", "--short=7", "HEAD"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    println!("cargo:rustc-env=UME_GIT_HASH={hash}");
}
