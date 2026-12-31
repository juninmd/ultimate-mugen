use std::path::Path;

pub fn remember_parent(raw: &str, file: &Path) -> Result<(), String> {
    let value: serde_json::Value = serde_json::from_str(raw).map_err(|e| e.to_string())?;
    let Some(id) = value["extends"].as_str() else {
        return Ok(());
    };
    let parent = file.with_file_name(format!("{id}.json"));
    let base =
        std::fs::read_to_string(&parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    ume_native::kit::remember_base(id, &base, None);
    Ok(())
}
