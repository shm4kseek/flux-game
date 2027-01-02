use serde_json::{json, Value as V};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
};
pub type Res<T> = Result<T, String>;
pub fn root() -> PathBuf {
    dirs::data_local_dir().expect("local data").join("Flux2")
}
pub fn text<'a>(c: &'a V, k: &str) -> &'a str {
    c[k].as_str().unwrap_or("")
}
pub fn flag(c: &V, k: &str) -> bool {
    c[k] == true
}
pub fn num(c: &V, k: &str) -> u64 {
    c[k].as_u64().unwrap_or_default()
}
pub fn hash(p: &str) -> Res<String> {
    let f = fs::read(p).map_err(crate::i18n::io)?;
    Ok(format!("{:X}", Sha256::digest(f)))
}
pub fn defaults() -> V {
    let mut c = json!({
    "DirectApps":"RustClient.exe\nRust.exe\ncs2.exe\ndota2.exe\nSteam.exe\nsteamwebhelper.exe\nDiscord.exe","ReconnectHapp":false,"TcpPing":false,"Language":0,"SkipProxiFyre":false,"TunnelAuto":false,"BrowserBeforeTunnel":0,"ChatBeforeTunnel":0,"TunnelUDP":true,"Tunnels":[],"Name":"Happ","Kind":0,"SocksPort":10808,"HttpPort":10809,"UseHttp":false,"Happ":"","Browser":"","Chat":"","Profile":"","Fingerprint":"","Others":[],
    "ChatButton":"","BrowserButton":"","ChatActionId":0,"BrowserActionId":0,"Theme":4,"Accent":"#a8d7ff","Radius":34,"CursorGlass":32,"BackgroundTransparency":0,"Frost":60,"Light":100,"Blur":0,"Mask":31,
    "Wide":true,"Chart":true,"Stats":true,"Animate":true,"Compact":false,"SkipZapret":false,"Tray":true,"Pinned":false,"AutoPing":false,"Target":0,"IP":"","TickRate":15,"Samples":3,"Timeout":750,"Delay":15,"Games":"RustClient\ncs2\ndota2\nMinecraft\nRobloxPlayer","Rules":{},"AutoMode":false,"AutoOpen":false,"GameWidget":false,"Widget":false,"RequireFilter":true,"Elevated":true,"Wallpaper":"","ChatGame":false,"BrowserGame":false,"ZapGame":false
    });
    #[cfg(target_os = "macos")]
    {
        c["ChatActionId"] = json!(1);
        for (key, name) in [
            ("Happ", "Happ"),
            ("Browser", "Google Chrome"),
            ("Chat", "ChatGPT"),
        ] {
            let p = format!("/Applications/{name}.app");
            if Path::new(&p).is_dir() {
                c[key] = json!(p);
            }
        }
    }
    #[cfg(windows)]
    {
        for (key, p) in [
            ("Happ", r"C:\Program Files\FlyFrogLLC\Happ\Happ.exe"),
            (
                "Browser",
                r"C:\Program Files\Google\Chrome\Application\chrome.exe",
            ),
        ] {
            if Path::new(p).is_file() {
                c[key] = json!(p);
            }
        }
        if let Some(p) = dirs::data_local_dir() {
            let p = p.join(r"Microsoft\WindowsApps\chatgpt-desktop.exe");
            if p.exists() {
                c["Chat"] = json!(p);
            }
        }
    }
    c
}
fn read(p: PathBuf) -> Option<V> {
    serde_json::from_slice(&fs::read(p).ok()?).ok()
}
pub fn copy_keys(c: &mut V, v: &V, keys: &[&str]) {
    for k in keys {
        if !v[*k].is_null() {
            c[*k] = v[*k].clone()
        }
    }
}
pub const LOOK: &[&str] = &[
    "Theme",
    "Accent",
    "Radius",
    "CursorGlass",
    "BackgroundTransparency",
    "Frost",
    "Light",
    "Blur",
    "Mask",
    "Wide",
    "Chart",
    "Stats",
    "Animate",
    "Compact",
    "TickRate",
];
pub const VPN: &[&str] = &[
    "Name",
    "Kind",
    "SocksPort",
    "HttpPort",
    "UseHttp",
    "Happ",
    "AutoOpen",
];
pub fn load() -> V {
    let dir = root();
    let file = dir.join("settings.json");
    let mut c = defaults();
    let migrate = !file.exists();
    let old_rust = ["FluxGameRustBeta", "FluxGameRust"]
        .iter()
        .map(|name| dir.with_file_name(name).join("settings.json"))
        .find(|path| path.is_file())
        .unwrap_or_default();
    if let Some(v) = read(if migrate { old_rust } else { file }) {
        if v.is_object() {
            for (k, val) in v.as_object().unwrap() {
                c[k] = val.clone();
            }
            if migrate {
                disable_startup(&mut c)
            }
            normalize_preferences(&mut c);
            if validate(&c).is_ok() {
                return c;
            }
        }
        return defaults();
    }
    #[cfg(windows)]
    {
        let old = root().parent().unwrap().join("FluxGameCommunity");
        if let Some(v) = read(old.join("settings.json")) {
            copy_keys(&mut c, &v, VPN);
            copy_keys(
                &mut c,
                &v,
                &[
                    "Others",
                    "Profile",
                    "Fingerprint",
                    "Browser",
                    "Chat",
                    "ChatButton",
                    "BrowserButton",
                    "BrowserActionId",
                    "ChatActionId",
                    "Timeout",
                    "Samples",
                    "RequireFilter",
                    "Elevated",
                    "Delay",
                ],
            );
        }
        if let Some(v) = read(old.join("studio.json")) {
            copy_keys(&mut c, &v, LOOK);
            copy_keys(&mut c, &v, &["Wallpaper"]);
        }
        if let Ok(s) = fs::read_to_string(old.join("glass.ini")) {
            let a: Vec<_> = s.trim().split(',').collect();
            for (i, k) in [
                (0, "Theme"),
                (1, "Radius"),
                (2, "Frost"),
                (5, "Light"),
                (7, "Mask"),
            ] {
                if let Some(n) = a.get(i).and_then(|s| s.parse::<u32>().ok()) {
                    c[k] = json!(n)
                }
            }
        }
        if let Ok(s) = fs::read_to_string(old.join("games.txt")) {
            c["Games"] = json!(s.trim_start_matches('\u{feff}'));
        }
        if let Ok(s) = fs::read_to_string(old.join("ping.ini")) {
            let a: Vec<_> = s.trim().split(',').collect();
            if a.len() == 3 {
                c["Target"] = json!(a[1].parse::<u32>().unwrap_or(0));
                if a[2].parse::<std::net::Ipv4Addr>().is_ok() {
                    c["Target"] = json!(3);
                    c["IP"] = json!(a[2]);
                }
            }
        }
    }
    disable_startup(&mut c);
    if validate(&c).is_ok() {
        c
    } else {
        defaults()
    }
}
fn disable_startup(c: &mut V) {
    for k in [
        "AutoOpen",
        "AutoMode",
        "AutoPing",
        "TunnelAuto",
        "ReconnectHapp",
    ] {
        c[k] = json!(false)
    }
}
fn normalize_preferences(c: &mut V) {
    if !matches!(c["Language"].as_u64(), Some(0..=crate::i18n::COUNT)) {
        c["Language"] = json!(0)
    }
    if !c["SkipProxiFyre"].is_boolean() {
        c["SkipProxiFyre"] = json!(false)
    }
}
pub fn validate(c: &V) -> Res<()> {
    for (k, l, h) in [
        ("Language", 0, crate::i18n::COUNT),
        ("Kind", 0, 2),
        ("SocksPort", 1, 65535),
        ("HttpPort", 1, 65535),
        ("TickRate", 5, 300),
        ("Timeout", 100, 5000),
        ("Samples", 1, 10),
        ("Target", 0, 3),
        ("ChatActionId", 0, 3),
        ("ChatBeforeTunnel", 0, 2),
        ("BrowserBeforeTunnel", 0, 1),
        ("BrowserActionId", 0, 2),
        ("Theme", 0, 7),
        ("Mask", 0, 63),
        ("Delay", 0, 180),
        ("Light", 20, 100),
        ("Frost", 0, 100),
        ("CursorGlass", 0, 100),
        ("BackgroundTransparency", 0, 100),
        ("Radius", 14, 56),
        ("Blur", 0, 35),
    ] {
        if !c[k].as_u64().is_some_and(|x| (l..=h).contains(&x)) {
            return Err(crate::i18n::t("native.k_must_be_between_l_and")
                .replace("{k}", crate::i18n::field(k))
                .replace("{l}", &l.to_string())
                .replace("{h}", &h.to_string()));
        }
    }
    #[cfg(windows)]
    crate::happ::direct(c)?;
    if !c["Tunnels"].as_array().is_some_and(|a| {
        a.len() <= 64
            && a.iter().all(|t| {
                t["mode"].as_u64().is_some_and(|m| m <= 4)
                    && !text(t, "name").trim().is_empty()
                    && text(t, "name").chars().count() <= 64
                    && Path::new(text(t, "path")).is_absolute()
            })
    }) {
        return Err(crate::i18n::t("native.check_your_app_settings").into());
    }
    if !c["Others"].is_array() || !c["Rules"].is_object() || !c["Games"].is_string() {
        return Err(crate::i18n::t("native.check_the_games_and_profiles_list").into());
    }
    for v in c["Rules"].as_object().unwrap().values() {
        if v.get("TickRate").is_some() && !(5..=300).contains(&num(v, "TickRate")) {
            return Err(crate::i18n::t("native.set_the_game_interval_to_5").into());
        }
    }
    for field in [
        "ReconnectHapp",
        "TcpPing",
        "SkipProxiFyre",
        "SkipZapret",
        "TunnelUDP",
        "TunnelAuto",
        "Wide",
        "Chart",
        "Stats",
        "Animate",
        "Compact",
    ] {
        if !c[field].is_boolean() {
            return Err(crate::i18n::t("native.invalid_toggle_setting").into());
        }
    }
    let accent = text(c, "Accent");
    if accent.len() != 7
        || !accent.starts_with('#')
        || !accent[1..].bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err(crate::i18n::t("native.check_the_color").into());
    }
    if text(c, "Name").trim().is_empty() {
        return Err(crate::i18n::t("native.enter_a_profile_name").into());
    }
    if num(c, "Target") == 3 {
        super::platform::address(text(c, "IP"))?;
    }
    Ok(())
}
pub fn save(c: &V) -> Res<()> {
    save_to(c, &root())
}
fn save_to(c: &V, dir: &Path) -> Res<()> {
    validate(c)?;
    fs::create_dir_all(dir).map_err(crate::i18n::io)?;
    let tmp = dir.join("settings.tmp");
    fs::write(&tmp, serde_json::to_vec_pretty(c).unwrap())
        .and_then(|_| fs::rename(tmp, dir.join("settings.json")))
        .map_err(crate::i18n::io)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn migration_keeps_paths_without_launching() {
        let mut v = defaults();
        v["Happ"] = json!("my-client");
        v["Profile"] = json!("local-profile");
        for k in [
            "AutoOpen",
            "AutoMode",
            "AutoPing",
            "TunnelAuto",
            "ReconnectHapp",
        ] {
            v[k] = json!(true)
        }
        disable_startup(&mut v);
        assert_eq!(v["Happ"], "my-client");
        assert_eq!(v["Profile"], "local-profile");
        assert!(
            !flag(&v, "AutoOpen")
                && !flag(&v, "AutoMode")
                && !flag(&v, "AutoPing")
                && !flag(&v, "TunnelAuto")
                && !flag(&v, "ReconnectHapp")
        );
    }
    #[test]
    fn preferences() {
        let mut c = defaults();
        c["Name"] = json!("My VPN");
        c["BrowserButton"] = json!("Custom");
        c["Language"] = json!(55);
        c["SkipProxiFyre"] = json!(null);
        normalize_preferences(&mut c);
        assert_eq!(c["Language"], 0);
        assert_eq!(c["Name"], "My VPN");
        assert_eq!(c["BrowserButton"], "Custom");
        let dir = std::env::temp_dir().join(format!(
            "flux-pref-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        for lang in [0, 1, 2] {
            c["Language"] = json!(lang);
            c["SkipProxiFyre"] = json!(true);
            save_to(&c, &dir).unwrap();
            assert_eq!(read(dir.join("settings.json")).unwrap(), c)
        }
        fs::remove_file(dir.join("settings.json")).unwrap();
        fs::remove_dir(dir).unwrap();
    }
    #[test]
    fn settings() {
        let mut c = defaults();
        validate(&c).unwrap();
        c["HttpPort"] = json!(65536);
        assert!(validate(&c).is_err());
    }
    #[test]
    fn cursor_glass() {
        let mut c = defaults();
        for level in [0, 100] {
            c["CursorGlass"] = json!(level);
            validate(&c).unwrap();
            let mut p = json!({});
            copy_keys(&mut p, &c, LOOK);
            assert_eq!(p["CursorGlass"], level);
            assert_eq!(p["Radius"], 34);
            assert_eq!(p["BackgroundTransparency"], 0);
        }
        c["CursorGlass"] = json!(101);
        assert!(validate(&c).is_err());
    }
    #[test]
    fn validate_tunnel() {
        let mut c = defaults();
        c["Tunnels"] = json!([{"name":"App","mode":1,"path":std::env::current_exe().unwrap()}]);
        assert!(validate(&c).is_ok());
        c["Tunnels"][0]["mode"] = json!(5);
        assert!(validate(&c).is_err());
        c["Tunnels"][0]["mode"] = json!(0);
        c["Tunnels"][0]["path"] = json!("relative.exe");
        assert!(validate(&c).is_err());
    }
    #[test]
    fn shared() {
        let mut c = json!({});
        copy_keys(&mut c, &defaults(), LOOK);
        for k in [
            "Happ",
            "Chat",
            "IP",
            "Profile",
            "Games",
            "AutoMode",
            "Tunnels",
            "Wallpaper",
        ] {
            assert!(c.get(k).is_none())
        }
    }
}
