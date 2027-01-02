//! Only edit an existing, unambiguous Happ bypass list, with the client closed.
//! There is no stable public local writer API. Never synthesize a Qt mode or
//! rewrite subscriptions, server details, system routes, or an unknown encoding.
use crate::{
    config::*,
    happ::{direct, wide, PER_APP},
    i18n::t,
};
use serde_json::{json, Value as V};
use std::collections::BTreeSet;
use std::fs;
use windows_sys::Win32::System::Registry::*;

type Names = Vec<String>;

fn decode(words: &[u16]) -> Option<Names> {
    if !words.ends_with(&[0, 0]) {
        return None;
    }
    let mut list = Vec::new();
    if words.len() == 2 {
        return Some(list);
    }
    for entry in words[..words.len() - 2].split(|x| *x == 0) {
        let name = String::from_utf16(entry).ok()?;
        if name.is_empty()
            || !name.to_lowercase().ends_with(".exe")
            || name.contains(['\n', '\r'])
            || direct(&json!({"DirectApps":name})).ok()?.len() != 1
        {
            return None;
        }
        list.push(name);
    }
    Some(list)
}
fn encode(names: &[String]) -> Vec<u16> {
    let mut data: Vec<_> = names.iter().flat_map(|s| wide(s)).collect();
    if data.is_empty() {
        data.push(0)
    }
    data.push(0);
    data
}
fn read_list_at(path: &str) -> Option<Names> {
    let mut words = vec![0u16; 32768];
    let mut size = (words.len() * 2) as u32;
    let err = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            wide(path).as_ptr(),
            wide("appList").as_ptr(),
            RRF_RT_REG_MULTI_SZ,
            std::ptr::null_mut(),
            words.as_mut_ptr().cast(),
            &mut size,
        )
    };
    if err != 0 || !size.is_multiple_of(2) {
        return None;
    }
    decode(&words[..size as usize / 2])
}

fn normalized(names: &[String]) -> BTreeSet<String> {
    names.iter().map(|n| n.to_lowercase()).collect()
}
fn merged(base: &[String], requested: &BTreeSet<String>) -> Names {
    let existing = normalized(base);
    base.iter()
        .cloned()
        .chain(requested.difference(&existing).cloned())
        .collect()
}
fn compatible(info: &V) -> bool {
    flag(info, "enabled") && text(info, "mode") == "bypass"
}
fn snapshot() -> Option<(Names, Names)> {
    let bytes = fs::read(root().join("happ-list-backup.json")).ok()?;
    let (a, b): (Names, Names) = serde_json::from_slice(&bytes).ok()?;
    for n in [&a, &b] {
        if decode(&encode(n)).as_ref() != Some(n) {
            return None;
        }
    }
    Some((a, b))
}
pub fn state(c: &V, info: &V) -> V {
    if !compatible(info) {
        return json!({"state":if flag(info,"enabled"){"format"}else{"setup"}});
    }
    let Some(list) = read_list_at(PER_APP) else {
        return json!({"state":"format"});
    };
    let saved = snapshot();
    let ours = saved
        .as_ref()
        .is_some_and(|(base, last)| base != last && last == &list);
    let base = if ours {
        &saved.as_ref().unwrap().0
    } else {
        &list
    };
    let wanted = direct(c).unwrap_or_default();
    let desired = merged(base, &wanted);
    let count = normalized(&list).intersection(&wanted).count();
    json!({"state":if list==desired{"match"}else{"pending"},"matched":count,
           "canUndo":ours,"changes":normalized(&desired).symmetric_difference(&normalized(&list)).count()})
}
pub fn directives(c: &V) -> Res<String> {
    let names = direct(c)?.into_iter().collect::<Names>();
    if names.is_empty() {
        return Err(t("split.empty").into());
    }
    Ok(format!(
        "#per-app-proxy-mode-windows: bypass\r\n#per-app-proxy-list-windows-add: {}\r\n",
        names.join(",")
    ))
}
fn can_write() -> Res<()> {
    let processes = crate::platform::processes();
    if processes.is_empty() || processes.iter().any(|s| s == "happ") || crate::happ::tun_route() {
        return Err(t("split.close").into());
    }
    if !compatible(&crate::happ::overview()) {
        return Err(t("split.format").into());
    }
    Ok(())
}
pub fn apply(c: &V, undo: bool) -> Res<()> {
    if num(c, "Kind") != 0 {
        return Err(t("split.format").into());
    }
    can_write()?;
    if !undo && crate::diagnostics::probe() == "installed" {
        return Err(t("split.conflict").into());
    }
    let current = read_list_at(PER_APP).ok_or(t("split.format"))?;
    let previous = snapshot().filter(|(_, last)| last == &current);
    if undo && previous.is_none() {
        return Err(t("split.changed").into());
    }
    let base = previous
        .map(|(base, _)| base)
        .unwrap_or_else(|| current.clone());
    let next = if undo {
        base.clone()
    } else {
        merged(&base, &direct(c)?)
    };
    if current == next {
        return Ok(());
    }
    let path = root().join("happ-list-backup.json");
    let tmp = path.with_extension("tmp");
    let bytes = serde_json::to_vec(&(&base, &next)).unwrap();
    let words = encode(&next);
    if words.len() > 32768 || decode(&words).as_ref() != Some(&next) {
        return Err(t("split.format").into());
    }
    can_write()?;
    if read_list_at(PER_APP).as_ref() != Some(&current) {
        return Err(t("split.changed").into());
    }
    // Keep an exact before-image even if the operation is interrupted.
    let before = root().join("happ-list-before.json");
    fs::write(&before, serde_json::to_vec(&current).unwrap()).map_err(crate::i18n::io)?;
    fs::write(&tmp, bytes).map_err(crate::i18n::io)?;
    let mut key = std::ptr::null_mut();
    let rc = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            wide(PER_APP).as_ptr(),
            0,
            KEY_SET_VALUE,
            &mut key,
        )
    };
    if rc != 0 {
        return Err(t("split.changed").into());
    }
    let write = |v: &[u16]| unsafe {
        RegSetValueExW(
            key,
            wide("appList").as_ptr(),
            0,
            REG_MULTI_SZ,
            v.as_ptr().cast(),
            std::mem::size_of_val(v) as u32,
        )
    };
    let ok = read_list_at(PER_APP).as_ref() == Some(&current)
        && write(&words) == 0
        && read_list_at(PER_APP).as_ref() == Some(&next)
        && fs::rename(&tmp, &path).is_ok();
    if !ok && read_list_at(PER_APP).as_ref() == Some(&next) {
        write(&encode(&current));
    }
    unsafe { RegCloseKey(key) };
    if !ok {
        return Err(t("split.changed").into());
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registry_encoding() {
        for names in [
            vec![],
            vec!["Game.exe".to_owned()],
            vec!["Steam.exe".to_owned(), "cs2.exe".to_owned()],
        ] {
            assert_eq!(decode(&encode(&names)), Some(names));
        }
        assert!(decode(&[0]).is_none());
        assert!(decode(&encode(&["*".into()])).is_none());
        assert!(decode(&encode(&["codex.exe".into()])).is_none());
    }
    #[test]
    fn preserve_user_apps() {
        let base = vec!["Steam.exe".into(), "Example.exe".into()];
        let want = direct(&json!({"DirectApps":"steam\nRustClient.exe"})).unwrap();
        let out = merged(&base, &want);
        assert_eq!(out, ["Steam.exe", "Example.exe", "rustclient.exe"]);
        assert_eq!(merged(&out, &want), out);
        assert_eq!(merged(&base, &BTreeSet::new()), base);
    }
    #[test]
    fn refuses_unknown_or_reversed_modes() {
        for mode in ["on", "off", "0", "1", "2", ""] {
            assert!(!compatible(&json!({"mode":mode,"enabled":true})))
        }
        assert!(!compatible(&json!({"mode":"bypass","enabled":false})));
        assert!(compatible(&json!({"mode":"bypass","enabled":true})));
    }
    #[test]
    fn export_is_additive() {
        assert_eq!(directives(&json!({"DirectApps":"CS2\nSteam.exe"})).unwrap(),"#per-app-proxy-mode-windows: bypass\r\n#per-app-proxy-list-windows-add: cs2.exe,steam.exe\r\n");
        assert!(directives(&json!({"DirectApps":""})).is_err());
    }
}
