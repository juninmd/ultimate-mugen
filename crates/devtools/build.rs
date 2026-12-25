use std::{env, path::Path};

fn main() {
    println!("cargo:rustc-check-cfg=cfg(fighters)");
    println!("cargo:rerun-if-env-changed=UME_CONTENT_ROOT");
    let root = env::var("UME_CONTENT_ROOT").unwrap_or_else(|_| "../..".into());
    let index = Path::new(&root).join("assets/chars/index.json");
    println!("cargo:rerun-if-changed={}", index.display());
    if index.exists() {
        println!("cargo:rustc-cfg=fighters");
    }
}
