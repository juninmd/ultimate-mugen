use std::{env, fs, path::{Path, PathBuf}, sync::OnceLock};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn root() -> PathBuf {
    static ROOT: OnceLock<PathBuf> = OnceLock::new();
    ROOT.get_or_init(resolve_root).clone()
}

fn resolve_root() -> PathBuf {
    let Some(explicit) = env::var_os("UME_CONTENT_ROOT").map(PathBuf::from) else {
        return repo_root();
    };
    if has_stage_art(&explicit) {
        return explicit;
    }
    let fallback = repo_root();
    println!(
        "cargo:warning=UME_CONTENT_ROOT={} has no assets/stages directory; expected a content root containing assets/stages (and assets/chars). Falling back to repository root {}. Unset UME_CONTENT_ROOT or point it at a valid content root to silence this warning.",
        explicit.display(),
        fallback.display()
    );
    fallback
}

fn has_stage_art(root: &Path) -> bool {
    root.join("assets").join("stages").is_dir()
}

fn main() {
    println!("cargo:rerun-if-env-changed=UME_CONTENT_ROOT");
    let stages = env::var_os("CARGO_FEATURE_STAGES").is_some();
    let content_root = root();
    if stages && !has_stage_art(&content_root) {
        eprintln!(
            "ume-content build error: stage art directory not found: {}/assets/stages\n\
             The `stages` feature generates the ume_content::art constants from the PNGs in that tree.\n\
             UME_CONTENT_ROOT={:?}; resolved content root={}.\n\
             Fix: unset UME_CONTENT_ROOT, point it at a content root that contains assets/stages,\n\
             or build without the stages feature (--no-default-features and omit builtin-stages).",
            content_root.display(),
            env::var_os("UME_CONTENT_ROOT"),
            content_root.display()
        );
        std::process::exit(1);
    }
    let mut generated = if env::var_os("CARGO_FEATURE_FIGHTERS").is_some() { fighters() } else { no_fighters() };
    generated += &if stages { stage_data() + &stage_loops() } else { no_stages() };
    generated += &art(stages);
    generated += &arena3d(env::var_os("CARGO_FEATURE_MODEL3D").is_some());
    fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("content_gen.rs"), generated).unwrap();
}

fn art(builtin: bool) -> String {
    let stages = root().join("assets/stages");
    let mut out = String::from("pub mod art {\n");
    let mut files: Vec<String> = Vec::new();
    for dir in ["", "thumbs", "story", "eclipse", "finale", "void", "storm", "caldera", "ghost_deck", "skyfall", "whiteout", "moonless", "mirage", "toll", "bloom", "court"] {
        let base = if dir.is_empty() { stages.clone() } else { stages.join(dir) };
        println!("cargo:rerun-if-changed={}", base.display());
        if let Ok(rd) = fs::read_dir(&base) {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                if e.path().is_file() && name.ends_with(".png") {
                    files.push(if dir.is_empty() { name } else { format!("{dir}/{name}") });
                }
            }
        }
    }
    files.sort();
    for rel in &files {
        let id: String = rel.trim_end_matches(".png").chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_uppercase() } else { '_' }).collect();
        if builtin {
            let path = stages.join(rel);
            println!("cargo:rerun-if-changed={}", path.display());
            out += &format!("    pub const {id}: &[u8] = include_bytes!({:?});\n", path.display().to_string());
        } else {
            out += &format!("    pub const {id}: &[u8] = &[];\n");
        }
    }
    out += "}\n";
    out
}

fn arena3d(builtin: bool) -> String {
    let path = root().join("assets/arena3d/arena.glb");
    println!("cargo:rerun-if-changed={}", path.display());
    let file = if builtin && path.is_file() { format!("include_bytes!({:?})", path.display().to_string()) } else { "&[]".into() };
    format!("pub mod arena3d {{
    pub const ARENA: &[u8] = {file};
}}
")
}

fn no_stages() -> String {
    String::from(
        "pub static STAGE_DATA: &[(&str, &[(&str, &[u8])])] = &[];\n\
         pub const STAGE_LOOP_IDS: &[&str] = &[];\n\
         #[cfg(target_arch = \"wasm32\")]\n\
         pub const STAGE_LOOP_MIDPOINT_IDS: &[&str] = &[];\n\
         #[cfg(not(target_arch = \"wasm32\"))]\n\
         pub const STAGE_LOOP_FRAMES: &[(&str, &[&[u8]])] = &[];\n",
    )
}

fn no_fighters() -> String {
    String::from("pub const BUILTIN: &[(&str, &str)] = &[];\npub const MODELS: &[(&str, &[(&str, &[u8])])] = &[];\n")
}

fn ids_in(dir: &Path) -> Vec<String> {
    println!("cargo:rerun-if-changed={}", dir.display());
    let listed = fs::read_to_string(dir.join("index.json")).unwrap_or_default();
    let listed = listed.trim().trim_start_matches('[').trim_end_matches(']');
    let mut ids: Vec<String> = listed.split(',').map(|x| x.trim().trim_matches('"').to_string()).filter(|x| !x.is_empty()).collect();
    let files = fs::read_dir(dir).into_iter().flatten().filter_map(|e| e.ok()).map(|e| e.file_name().to_string_lossy().to_string());
    let named = files.filter(|n| n.ends_with(".json") && n != "index.json").map(|n| n.trim_end_matches(".json").to_string());
    let mut rest: Vec<String> = named.filter(|id| !ids.contains(id)).collect();
    rest.sort();
    ids.retain(|id| dir.join(format!("{id}.json")).exists());
    ids.extend(rest);
    ids
}

fn fighters() -> String {
    let dir = root().join("assets/chars");
    let mut roster: Vec<(String, PathBuf)> = ids_in(&dir).into_iter().map(|id| (id, dir.clone())).collect();
    if roster.is_empty() {
        println!("cargo:warning=no UME fighters in assets/chars: building a M.U.G.E.N only engine (run node scripts/fetch-fighters.mjs to add them)");
        return no_fighters();
    }
    if env::var_os("CARGO_FEATURE_MODEL3D").is_none() {
        roster.retain(|(id, dir)| !is_model(dir, id));
    }
    let mut out = String::from("pub const BUILTIN: &[(&str, &str)] = &[\n");
    for (id, dir) in &roster {
        let p = dir.join(format!("{id}.json"));
        println!("cargo:rerun-if-changed={}", p.display());
        out += &format!("    ({id:?}, include_str!({:?})),\n", p.display().to_string());
    }
    out += "];\n";
    out + &models(&roster)
}

const MODEL_FILES: [&str; 4] = ["model.json", "model_portrait.png", "model.glb", "model_awakened.glb"];
const SMALL_FILES: usize = 2;

fn is_model(dir: &Path, id: &str) -> bool {
    dir.join("sprites").join(id).join(MODEL_FILES[0]).is_file()
}

fn models(roster: &[(String, PathBuf)]) -> String {
    let web = env::var("CARGO_CFG_TARGET_ARCH").is_ok_and(|arch| arch == "wasm32");
    let embedded = if web { &MODEL_FILES[..SMALL_FILES] } else { &MODEL_FILES[..] };
    let mut out = String::from("pub const MODELS: &[(&str, &[(&str, &[u8])])] = &[\n");
    for (id, dir) in roster.iter().filter(|(id, dir)| is_model(dir, id)) {
        out += &format!("    ({id:?}, &[\n");
        for name in embedded {
            let file = dir.join("sprites").join(id).join(name);
            if file.is_file() {
                println!("cargo:rerun-if-changed={}", file.display());
                out += &format!("        ({name:?}, include_bytes!({:?}) as &[u8]),\n", file.display().to_string());
            }
        }
        out += "    ]),\n";
    }
    out + "];\n"
}


fn stage_loops() -> String {
    let animation_dir = root().join("assets/stages/animation");
    println!("cargo:rerun-if-changed={}", animation_dir.display());
    let mut loops = fs::read_dir(&animation_dir)
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().to_string())
        .filter(|id| (0..8).all(|frame| animation_dir.join(id).join(format!("{frame:02}.png")).is_file()))
        .collect::<Vec<_>>();
    loops.sort();
    let mut stage_loops = String::from("pub const STAGE_LOOP_IDS: &[&str] = &[\n");
    for id in &loops {
        stage_loops += &format!("    {id:?},\n");
    }
    stage_loops += "];\n#[cfg(target_arch = \"wasm32\")]\npub const STAGE_LOOP_MIDPOINT_IDS: &[&str] = &[\n";
    let has_midpoints = |id: &str| (0..8).all(|frame| animation_dir.join(id).join(format!("{frame:02}-mid.png")).is_file());
    for id in loops.iter().filter(|id| has_midpoints(id)) {
        stage_loops += &format!("    {id:?},\n");
    }
    stage_loops += "];\n#[cfg(not(target_arch = \"wasm32\"))]\npub const STAGE_LOOP_FRAMES: &[(&str, &[&[u8]])] = &[\n";
    for id in &loops {
        stage_loops += &format!("    ({id:?}, &[\n");
        for frame in 0..8 {
            let suffixes: &[&str] = if has_midpoints(id) { &["", "-mid"] } else { &[""] };
            for suffix in suffixes {
                let path = animation_dir.join(id).join(format!("{frame:02}{suffix}.png"));
                println!("cargo:rerun-if-changed={}", path.display());
                stage_loops += &format!("        include_bytes!({:?}).as_slice(),\n", path.display().to_string());
            }
        }
        stage_loops += "    ]),\n";
    }
    stage_loops += "];\n";
    stage_loops
}

// Every folder under assets/stages/data/<id>/ is a built-in stage: its files are embedded and
// <id>/stage.def is loaded like a MUGEN stage. Adding a folder adds a stage, no Rust needed.
fn stage_data() -> String {
    let root = root().join("assets/stages/data");
    println!("cargo:rerun-if-changed={}", root.display());
    let mut dirs: Vec<_> = fs::read_dir(&root)
        .map(|rd| rd.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.is_dir()).collect())
        .unwrap_or_default();
    dirs.sort();
    let mut out = String::from("pub static STAGE_DATA: &[(&str, &[(&str, &[u8])])] = &[\n");
    for dir in &dirs {
        let id = dir.file_name().unwrap().to_string_lossy().to_string();
        let mut files: Vec<_> = fs::read_dir(dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.is_file())
            .collect();
        files.sort();
        out += &format!("    ({id:?}, &[\n");
        for f in &files {
            println!("cargo:rerun-if-changed={}", f.display());
            let name = f.file_name().unwrap().to_string_lossy().to_string();
            out += &format!("        ({:?}, include_bytes!({:?}) as &[u8]),\n", format!("{id}/{name}"), f.display().to_string());
        }
        out += "    ]),\n";
    }
    out += "];\n";
    out
}
