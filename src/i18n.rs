use serde_json::Value;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    LazyLock,
};

// The saved language index is one-based. Append new languages, never reorder.
const LANGS: &[(&str, &str)] = &[
    ("ru", include_str!("../locales/ru.json")),
    ("en", include_str!("../locales/en.json")),
];
pub const COUNT: u64 = LANGS.len() as u64;
const FALLBACK: usize = 1;
static INDEX: AtomicUsize = AtomicUsize::new(FALLBACK);
static CATALOGS: LazyLock<Vec<Value>> = LazyLock::new(|| {
    let base: Value = serde_json::from_str(LANGS[FALLBACK].1).unwrap();
    LANGS
        .iter()
        .map(|(_, data)| {
            let mut result = base.clone();
            let entries: Value = serde_json::from_str(data).unwrap();
            for (k, v) in entries.as_object().unwrap() {
                if v.as_str().is_some_and(|s| !s.is_empty()) {
                    result[k] = v.clone()
                }
            }
            result
        })
        .collect()
});
fn system() -> usize {
    #[cfg(windows)]
    if unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() } & 0x3ff == 0x19 {
        return 0;
    }
    #[cfg(not(windows))]
    if std::env::var("LANG").unwrap_or_default().starts_with("ru") {
        return 0;
    }
    FALLBACK
}
pub fn select(n: u64) {
    INDEX.store(
        (n as usize)
            .checked_sub(1)
            .filter(|i| *i < LANGS.len())
            .unwrap_or_else(system),
        Ordering::Relaxed,
    )
}
pub fn names() -> Vec<&'static str> {
    CATALOGS
        .iter()
        .map(|d| d["language.self"].as_str().unwrap())
        .collect()
}
pub fn language() -> &'static str {
    LANGS[INDEX.load(Ordering::Relaxed)].0
}
pub fn messages() -> &'static Value {
    &CATALOGS[INDEX.load(Ordering::Relaxed)]
}
pub fn t(key: &'static str) -> &'static str {
    messages()[key].as_str().unwrap_or(key)
}
pub fn field(key: &str) -> &str {
    messages()[format!("field.{key}")].as_str().unwrap_or(key)
}
pub fn io(e: std::io::Error) -> String {
    t("native.io").replace(
        "{code}",
        &e.raw_os_error()
            .map(|n| n.to_string())
            .unwrap_or_else(|| "-".into()),
    )
}
pub fn default_button(value: &str) -> bool {
    CATALOGS.iter().any(|d| d["ui.open"] == value)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalogs() {
        let keys = |s: &str| {
            serde_json::from_str::<Value>(s)
                .unwrap()
                .as_object()
                .unwrap()
                .keys()
                .cloned()
                .collect::<std::collections::BTreeSet<_>>()
        };
        for (_, s) in LANGS {
            assert_eq!(keys(s), keys(LANGS[FALLBACK].1))
        }
        assert_ne!(CATALOGS[0]["ui.settings"], CATALOGS[1]["ui.settings"]);
        assert_eq!(CATALOGS[1]["ui.settings"], "Settings");
    }
}
