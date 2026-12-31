use crate::persist::Persist;
use std::path::{Path, PathBuf};

pub struct FsPersist {
    root: PathBuf,
}

fn escape_segment(seg: &str) -> String {
    let mut out = String::with_capacity(seg.len());
    for (i, b) in seg.bytes().enumerate() {
        if b.is_ascii_digit()
            || b.is_ascii_lowercase()
            || matches!(b, b'-' | b'_')
            || (b == b'.' && i > 0 && !out.ends_with('.'))
        {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    if out.len() > 120 {
        let hash = seg.bytes().fold(0xcbf29ce484222325u64, |h, b| {
            (h ^ b as u64).wrapping_mul(0x100000001b3)
        });
        out.truncate(80);
        out.push_str(&format!("~{hash:016x}"));
    }
    if out.is_empty() {
        "%00".into()
    } else {
        out
    }
}

impl FsPersist {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        FsPersist { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn path_for(&self, key: &str) -> PathBuf {
        match key.split_once('/') {
            Some((kind, rest)) => self
                .root
                .join(escape_segment(kind))
                .join(escape_segment(rest)),
            None => self.root.join(escape_segment(key)),
        }
    }
}

fn replace_file(path: &Path, data: &[u8], private: bool) -> std::io::Result<()> {
    use std::io::Write;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp");
    let _ = std::fs::remove_file(&tmp);
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    if private {
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    }
    #[cfg(not(unix))]
    let _ = private;
    options.open(&tmp)?.write_all(data)?;
    std::fs::rename(&tmp, path)
}

impl Persist for FsPersist {
    fn read(&self, key: &str) -> Option<Vec<u8>> {
        std::fs::read(self.path_for(key)).ok()
    }

    fn write(&self, key: &str, data: &[u8]) -> Result<(), String> {
        replace_file(&self.path_for(key), data, false).map_err(|e| e.to_string())
    }

    fn write_private(&self, key: &str, data: &[u8]) -> Result<(), String> {
        replace_file(&self.path_for(key), data, true).map_err(|e| e.to_string())
    }

    fn delete(&self, key: &str) {
        let _ = std::fs::remove_file(self.path_for(key));
    }
}

pub fn default_root() -> PathBuf {
    if let Ok(p) = std::env::var("UME_MARKET_HOME") {
        if !p.is_empty() {
            return p.into();
        }
    }
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let base = if cfg!(target_os = "windows") {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        home.map(|h| h.join("Library").join("Application Support"))
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| home.map(|h| h.join(".local").join("share")))
    };
    base.unwrap_or_else(|| PathBuf::from("."))
        .join("ultimate-mugen")
        .join("market")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fs_persist_escapes_keys_and_roundtrips() {
        let dir = std::env::temp_dir().join(format!("ume-market-{}", std::process::id()));
        let p = FsPersist::new(&dir);
        let hostile = "item/../../etc/passwd:char:../x";
        let path = p.path_for(hostile);
        assert!(path.starts_with(&dir));
        assert!(!path.to_string_lossy().contains(".."));
        p.write(hostile, b"hi").unwrap();
        assert_eq!(p.read(hostile).as_deref(), Some(&b"hi"[..]));
        p.write("state.json", b"{}").unwrap();
        p.delete(hostile);
        assert!(p.read(hostile).is_none());
        let long = format!("catalog/{}", "x".repeat(400));
        p.write(&long, b"1").unwrap();
        assert_eq!(p.read(&long).as_deref(), Some(&b"1"[..]));
        p.write_private("tokens.json", b"{}").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                std::fs::metadata(p.path_for("tokens.json"))
                    .unwrap()
                    .permissions()
                    .mode()
                    & 0o777,
                0o600
            );
        }
        std::fs::remove_dir_all(&dir).ok();
    }
}
