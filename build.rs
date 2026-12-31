use std::{env, path::{Path, PathBuf}};

fn content_root() -> PathBuf {
    println!("cargo:rerun-if-env-changed=UME_CONTENT_ROOT");
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf();
    let Some(explicit) = env::var_os("UME_CONTENT_ROOT").map(PathBuf::from) else {
        return manifest;
    };
    if explicit.join("assets").join("stages").is_dir() {
        return explicit;
    }
    println!(
        "cargo:warning=UME_CONTENT_ROOT={} has no assets/stages directory; falling back to repository root {}",
        explicit.display(),
        manifest.display()
    );
    manifest
}

fn main() {
    println!("cargo:rustc-check-cfg=cfg(fighters)");
    let root = content_root();
    let index = root.join("assets/chars/index.json");
    println!("cargo:rerun-if-changed={}", index.display());
    if index.exists() {
        println!("cargo:rustc-cfg=fighters");
    }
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
