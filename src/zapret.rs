//! Detect portable builds without running them or trusting a discovered script.
use crate::config::*;
use serde_json::{json, Value as V};
use std::path::{Path, PathBuf};

fn bundle(folder: &Path) -> bool {
    folder.join("service.bat").is_file()
        && ["winws.exe", "winws2.exe"]
            .iter()
            .any(|name| folder.join("bin").join(name).is_file())
        && folder.join("lists").is_dir()
        && std::fs::read_dir(folder)
            .into_iter()
            .flatten()
            .flatten()
            .any(|p| {
                let name = p.file_name().to_string_lossy().to_lowercase();
                name.starts_with("general") && name.ends_with(".bat") && p.path().is_file()
            })
}
fn roots() -> Vec<PathBuf> {
    [
        dirs::desktop_dir(),
        dirs::download_dir(),
        dirs::document_dir(),
        dirs::data_local_dir().map(|d| d.join("Programs")),
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(Path::to_owned)),
        Some(PathBuf::from(r"C:\")),
        std::env::var_os("ProgramFiles").map(PathBuf::from),
    ]
    .into_iter()
    .flatten()
    .collect()
}
fn discover(places: Vec<PathBuf>) -> Option<PathBuf> {
    for place in places {
        if bundle(&place) {
            return Some(place);
        }
        let Ok(entries) = std::fs::read_dir(place) else {
            continue;
        };
        for entry in entries.flatten().take(512) {
            if entry
                .file_name()
                .to_string_lossy()
                .to_lowercase()
                .contains("zapret")
                && entry.file_type().is_ok_and(|f| f.is_dir())
                && bundle(&entry.path())
            {
                return Some(entry.path());
            }
        }
    }
    None
}
fn probe(c: &V, places: impl FnOnce() -> Vec<PathBuf>) -> V {
    let profile = text(c, "Profile");
    let file = Path::new(profile);
    if !profile.is_empty() && file.is_file() {
        let folder = file.parent().unwrap_or(Path::new(""));
        let ok = hash(profile).is_ok_and(|fp| fp == text(c, "Fingerprint"));
        let known = bundle(folder);
        let state = if !ok {
            "changed"
        } else if known {
            "ready"
        } else if file
            .file_name()
            .is_some_and(|n| n.to_string_lossy().to_lowercase().starts_with("general"))
        {
            "broken"
        } else {
            "custom"
        };
        return json!({"state":state,"folder":folder});
    }
    let candidate = discover(places());
    let state = if !profile.is_empty() {
        "broken"
    } else if candidate.is_some() {
        "found"
    } else {
        "missing"
    };
    json!({"state":state,"folder":candidate})
}
pub fn inspect(c: &V) -> V {
    let v = probe(c, roots);
    if v["state"] == "missing" && crate::diagnostics::service("zapret").is_ok() {
        return json!({"state":"found"});
    }
    v
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn portable_profiles() {
        let root = std::env::temp_dir().join(format!("flux-zap-check-{}", std::process::id()));
        std::fs::create_dir(&root).unwrap();
        let dir = root.join("zapret-discord-youtube-1");
        let choices = || vec![root.clone()];
        let mut c = json!({"Profile":""});
        assert_eq!(probe(&c, choices)["state"], "missing");
        std::fs::create_dir_all(dir.join("bin")).unwrap();
        std::fs::create_dir(dir.join("lists")).unwrap();
        let file = dir.join("general (ALT11).bat");
        for name in ["service.bat", "general (ALT11).bat", "bin/winws2.exe"] {
            std::fs::write(dir.join(name), b"fixture").unwrap()
        }
        assert_eq!(probe(&c, choices)["state"], "found");
        c["Profile"] = json!(file);
        c["Fingerprint"] = json!(hash(file.to_str().unwrap()).unwrap());
        assert_eq!(probe(&c, choices)["state"], "ready");
        std::fs::write(&file, b"new").unwrap();
        assert_eq!(probe(&c, choices)["state"], "changed");
        std::fs::remove_file(&file).unwrap();
        assert_eq!(probe(&c, choices)["state"], "broken");
        for name in ["service.bat", "bin/winws2.exe"] {
            std::fs::remove_file(dir.join(name)).unwrap()
        }
        for p in [dir.join("bin"), dir.join("lists"), dir, root] {
            std::fs::remove_dir(p).unwrap()
        }
    }
    #[test]
    fn local_detection_read_only() {
        let c = load();
        let report = inspect(&c);
        println!(
            "Zapret check = {}; automatic startup = {}",
            report["state"],
            flag(&c, "AutoOpen")
        );
    }
}
