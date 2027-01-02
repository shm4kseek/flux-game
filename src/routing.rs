//! Windows per-process routing via an independently installed ProxiFyre service.
use crate::config::*;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD as B64, Engine};
use serde_json::{json, Value as V};
use std::os::windows::ffi::OsStrExt;
use std::{
    fs,
    path::{Path, PathBuf},
    ptr::{null, null_mut},
    time::Duration,
};
use windows_sys::Win32::{
    Foundation::CloseHandle,
    System::{Services::*, Threading::*},
    UI::Shell::*,
};
const ID: &str = "flux-happ-v1";
pub const BLOCK:&str="Flux Happ ProxiFyre ProxiFyreUI xray sing-box winws winws2 Steam SteamService steamwebhelper EpicGamesLauncher Battle.net RiotClientServices EasyAntiCheat EasyAntiCheat_EOS BEService RustClient Rust cs2 dota2 RobloxPlayerBeta RobloxPlayer Minecraft MinecraftLauncher VALORANT-Win64-Shipping FortniteClient-Win64-Shipping";
fn input(c: &V) -> V {
    let mut paths = Vec::new();
    if num(c, "BrowserActionId") == 2 {
        paths.push(text(c, "Browser"))
    }
    if num(c, "ChatActionId") == 3 {
        paths.push(text(c, "Chat"))
    }
    for a in c["Tunnels"].as_array().into_iter().flatten() {
        if num(a, "mode") == 3 {
            paths.push(text(a, "path"))
        }
    }
    json!({"port":num(c,"SocksPort"),"games":text(c,"Games"),"paths":paths,"udp":c["TunnelUDP"]!=false})
}
fn rules(v: &V) -> Res<V> {
    let port = num(v, "port");
    if !(1..=65535).contains(&port) {
        return Err(crate::i18n::t("native.check_the_socks5_port").into());
    }
    let mut excluded = std::collections::BTreeSet::new();
    for s in BLOCK.split_whitespace().chain(text(v, "games").lines()) {
        let name = s.trim().to_lowercase();
        let name = name.strip_suffix(".exe").unwrap_or(&name);
        if name.is_empty() {
            continue;
        }
        if name.contains(['*', '?', ':', '/', '\\']) || name.chars().any(char::is_control) {
            return Err(crate::i18n::t("native.enter_game_process_names_without_paths").into());
        }
        excluded.insert(format!("**\\{name}.exe"));
    }
    let mut names = std::collections::BTreeSet::new();
    for p in v["paths"]
        .as_array()
        .ok_or(crate::i18n::t("native.no_apps"))?
    {
        let s = p.as_str().unwrap_or("").trim().to_lowercase();
        let path = Path::new(&s);
        if !s.ends_with(".exe")
            || s.contains(['*', '?', '/'])
            || s.chars().any(char::is_control)
            || !path.is_absolute()
            || !matches!(path.components().next(),Some(std::path::Component::Prefix(x)) if matches!(x.kind(),std::path::Prefix::Disk(_)))
            || path
                .components()
                .any(|c| matches!(c, std::path::Component::ParentDir))
        {
            return Err(crate::i18n::t("native.enter_the_full_path_to_a").into());
        }
        let file = path.file_name().unwrap().to_string_lossy();
        if excluded.contains(&format!("**\\{file}")) {
            return Err(
                crate::i18n::t("native.file_is_excluded_remove_it_from").replace("{file}", &file)
            );
        }
        // Store app execution aliases launch a different binary in WindowsApps.
        if s.ends_with("\\microsoft\\windowsapps\\chatgpt-desktop.exe") {
            if excluded.contains(r"**\chatgpt.exe") {
                return Err(crate::i18n::t("native.chatgpt_is_excluded").into());
            }
            if excluded.contains(r"**\codex.exe") {
                return Err(crate::i18n::t("native.chatgpt_is_excluded").into());
            }
            names.insert(r"**\windowsapps\openai.codex_*\app\chatgpt.exe".to_string());
            names.insert(r"**\appdata\local\openai\codex\bin\*\codex.exe".to_string());
        } else {
            names.insert(s);
        }
    }
    if names.is_empty() {
        return Err(crate::i18n::t("native.choose_an_app_for_the_system").into());
    }
    if names.len() > 66 {
        return Err(crate::i18n::t("native.too_many_apps").into());
    }
    let protocols = if flag(v, "udp") {
        vec!["TCP", "UDP"]
    } else {
        vec!["TCP"]
    };
    Ok(
        json!({"logLevel":"Error","bypassLan":true,"dns":{"mode":"Direct"},"excludes":excluded,
 "proxies":[{"id":ID,"appNames":names,"includeChildren":false,"socks5ProxyEndpoint":format!("127.0.0.1:{port}"),"socks5Transport":"TCP","supportedProtocols":protocols,"supportedAddressFamilies":["IPv4","IPv6"]}]}),
    )
}
pub(crate) fn location() -> Res<PathBuf> {
    unsafe {
        let mut ptr = null_mut();
        if SHGetKnownFolderPath(&FOLDERID_ProgramFilesX64, 0, null_mut(), &mut ptr) != 0 {
            return Err(crate::i18n::t("native.program_files_not_found").into());
        }
        let mut n = 0;
        while *ptr.add(n) != 0 {
            n += 1;
        }
        let path = PathBuf::from(String::from_utf16_lossy(std::slice::from_raw_parts(ptr, n)));
        windows_sys::Win32::System::Com::CoTaskMemFree(ptr.cast());
        Ok(path.join("ProxiFyre").join("app-config.json"))
    }
}
struct Service(SC_HANDLE);
impl Drop for Service {
    fn drop(&mut self) {
        unsafe {
            CloseServiceHandle(self.0);
        }
    }
}
impl Service {
    fn open(write: bool) -> Res<Self> {
        unsafe {
            let scm = OpenSCManagerW(null(), null(), SC_MANAGER_CONNECT);
            if scm.is_null() {
                return Err(crate::i18n::t("native.access_to_the_service_control_manager").into());
            }
            let name = wide(Path::new("ProxiFyreService"));
            let h = OpenServiceW(
                scm,
                name.as_ptr(),
                SERVICE_QUERY_STATUS
                    | if write {
                        SERVICE_START | SERVICE_STOP
                    } else {
                        0
                    },
            );
            CloseServiceHandle(scm);
            if h.is_null() {
                return Err(crate::i18n::t("native.install_proxifyre_x64_or_check_service").into());
            }
            Ok(Self(h))
        }
    }
    fn state(&self) -> u32 {
        unsafe {
            let mut status = SERVICE_STATUS::default();
            if QueryServiceStatus(self.0, &mut status) == 0 {
                0
            } else {
                status.dwCurrentState
            }
        }
    }
    fn set(&self, on: bool) -> Res<()> {
        let target = if on { SERVICE_RUNNING } else { SERVICE_STOPPED };
        if self.state() == target {
            return Ok(());
        }
        let ok = unsafe {
            if on {
                StartServiceW(self.0, 0, null())
            } else {
                ControlService(self.0, SERVICE_CONTROL_STOP, &mut SERVICE_STATUS::default())
            }
        };
        if ok == 0 {
            return Err(crate::i18n::io(std::io::Error::last_os_error()));
        }
        for _ in 0..80 {
            std::thread::sleep(Duration::from_millis(200));
            if self.state() == target {
                return Ok(());
            }
        }
        Err(crate::i18n::t("native.service_timed_out").into())
    }
}
fn wide(p: &Path) -> Vec<u16> {
    p.as_os_str().encode_wide().chain([0]).collect()
}
fn read_config(file: &Path) -> Res<Option<V>> {
    match fs::read(file) {
        Ok(b) => serde_json::from_slice(&b)
            .map(Some)
            .map_err(|_| crate::i18n::t("native.unknown_proxifyre_file_format").into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(crate::i18n::io(e)),
    }
}
fn owned(v: &V) -> bool {
    v["proxies"]
        .as_array()
        .is_some_and(|p| p.len() == 1 && p[0]["id"] == ID)
}
pub fn status(c: &V) -> V {
    let Ok(service) = Service::open(false) else {
        return json!({"state":"missing"});
    };
    let running = service.state() == SERVICE_RUNNING;
    let wanted = input(c);
    let count = wanted["paths"].as_array().unwrap().len();
    let old = location().and_then(|f| read_config(&f));
    let state = match old {
        Ok(Some(ref x)) if !owned(x) => "foreign",
        Err(_) => "foreign",
        Ok(Some(ref x)) if running && rules(&wanted).as_ref().ok() == Some(x) => "active",
        _ if running => "changed",
        _ => "off",
    };
    json!({"state":state,"count":count})
}
fn write(file: &Path, bytes: &[u8]) -> Res<()> {
    use std::io::Write;
    let temp = file.with_extension(format!("{}.tmp", std::process::id()));
    let mut out = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)
        .map_err(crate::i18n::io)?;
    out.write_all(bytes)
        .and_then(|_| out.sync_all())
        .map_err(crate::i18n::io)?;
    drop(out);
    fs::rename(temp, file).map_err(crate::i18n::io)
}
fn elevated(arg: &str) -> Res<()> {
    let file = location()?;
    let old = read_config(&file)?;
    if old.as_ref().is_some_and(|v| !owned(v)) {
        return Err(
            crate::i18n::t("native.another_app_manages_this_proxifyre_configuration").into(),
        );
    }
    let svc = Service::open(true)?;
    let was = svc.state() == SERVICE_RUNNING;
    if old.is_none() && was {
        return Err(crate::i18n::t("native.service_already_running_with_different_rules").into());
    }
    if arg == "stop" {
        return svc.set(false);
    }
    if crate::happ::tun_route() {
        return Err(crate::i18n::t("split.conflict").into());
    }
    let bytes = B64
        .decode(arg)
        .map_err(|_| crate::i18n::t("native.request_failed"))?;
    let v: V =
        serde_json::from_slice(&bytes).map_err(|_| crate::i18n::t("native.request_failed"))?;
    let new = rules(&v)?;
    if was && old.as_ref() == Some(&new) {
        return Ok(());
    }
    svc.set(false)?;
    let result =
        write(&file, &serde_json::to_vec_pretty(&new).unwrap()).and_then(|_| svc.set(true));
    if let Err(e) = result {
        if let Some(prev) = old {
            write(&file, &serde_json::to_vec_pretty(&prev).unwrap())?;
            if was {
                svc.set(true)?;
            }
        } else if read_config(&file)?.as_ref() == Some(&new) {
            fs::remove_file(&file).map_err(crate::i18n::io)?;
        }
        return Err(crate::i18n::t("native.couldn_t_apply_rules_e").replace("{e}", &e));
    }
    Ok(())
}
pub fn helper() {
    if std::env::args().nth(1).as_deref() != Some("--flux-routing") {
        return;
    }
    let arg = std::env::args().nth(2).unwrap_or_default();
    crate::i18n::select(
        std::env::args()
            .nth(3)
            .and_then(|v| v.parse().ok())
            .unwrap_or(0),
    );
    match elevated(&arg) {
        Ok(()) => std::process::exit(0),
        Err(e) => {
            rfd::MessageDialog::new()
                .set_title(crate::i18n::t("native.flux_tunnels"))
                .set_description(&e)
                .show();
            std::process::exit(1)
        }
    }
}
pub fn apply(c: &V, stop: bool) -> Res<()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = LOCK
        .try_lock()
        .map_err(|_| crate::i18n::t("native.a_switch_is_already_in_progress"))?;
    if !stop && crate::happ::tun_route() {
        return Err(crate::i18n::t("split.conflict").into());
    }
    if !stop && !crate::diagnostics::ready(crate::diagnostics::probe()) {
        return Err(crate::i18n::t("native.check_proxifyre_in_connection_settings").into());
    }
    Service::open(false)?;
    let arg = if stop {
        "stop".to_string()
    } else {
        let request = input(c);
        rules(&request)?;
        for p in request["paths"].as_array().unwrap() {
            if !Path::new(p.as_str().unwrap()).is_file() {
                return Err(crate::i18n::t("native.selected_exe_not_found_check_the").into());
            }
        }
        crate::platform::ensure_proxy(c, true)?;
        B64.encode(serde_json::to_vec(&request).unwrap())
    };
    if arg.len() > 30000 {
        return Err(crate::i18n::t("native.path_list_too_long").into());
    }
    let exe = wide(&std::env::current_exe().map_err(crate::i18n::io)?);
    let params = wide(Path::new(&format!(
        "--flux-routing {arg} {}",
        num(c, "Language")
    )));
    let verb = wide(Path::new("runas"));
    unsafe {
        let mut si = SHELLEXECUTEINFOW {
            cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
            lpVerb: verb.as_ptr(),
            lpFile: exe.as_ptr(),
            lpParameters: params.as_ptr(),
            nShow: 1,
            ..Default::default()
        };
        if ShellExecuteExW(&mut si) == 0 || si.hProcess.is_null() {
            return Err(crate::i18n::t("native.permission_request_canceled").into());
        }
        let wait = WaitForSingleObject(si.hProcess, 90000);
        let mut code = 1;
        GetExitCodeProcess(si.hProcess, &mut code);
        CloseHandle(si.hProcess);
        if wait != 0 || code != 0 {
            return Err(crate::i18n::t("native.check_the_proxifyre_service_status").into());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn example() -> V {
        json!({"port":10808,"games":"RustClient\nMyGame.exe","paths":[r"C:\Apps\Example.exe"],"udp":true})
    }
    #[test]
    fn no_catch_all() {
        for path in [
            "",
            " ",
            "*",
            "chrome.exe",
            r"C:\*",
            r"C:\**\*.exe",
            r"\\host\app.exe",
            r"C:\foo\..\bar.exe",
        ] {
            let mut v = example();
            v["paths"] = json!([path]);
            assert!(rules(&v).is_err(), "{path}");
        }
        assert!(rules(&input(&defaults())).is_err());
    }
    #[test]
    fn game_and_provider_precedence() {
        for file in [
            "MYGAME.exe",
            "rustclient.EXE",
            "Happ.exe",
            "ProxiFyre.exe",
            "Flux.exe",
            "steam.exe",
        ] {
            let mut v = example();
            v["paths"] = json!([format!(r"C:\Apps\{file}")]);
            assert!(rules(&v).is_err());
        }
    }
    #[test]
    fn explicit_only() {
        let out = rules(&example()).unwrap();
        let p = &out["proxies"][0];
        assert!(owned(&out));
        assert_eq!(p["appNames"], json!([r"c:\apps\example.exe"]));
        assert_eq!(p["includeChildren"], false);
        assert_eq!(p["supportedProtocols"], json!(["TCP", "UDP"]));
        assert_eq!(p["socks5ProxyEndpoint"], "127.0.0.1:10808");
        assert!(out["excludes"]
            .as_array()
            .unwrap()
            .contains(&json!(r"**\mygame.exe")));
        assert_eq!(out["dns"]["mode"], "Direct");
        assert!(!owned(&json!({"proxies":[{"id":"other"}]})));
    }
    #[test]
    fn migration_and_opt_out() {
        let mut c = defaults();
        c["Tunnels"] = json!([{"mode":0,"path":r"C:\App\Old.exe"},{"mode":3,"path":r"C:\App\New.exe"},{"mode":4,"path":r"C:\App\Off.exe"}]);
        c["TunnelUDP"] = json!(false);
        let out = rules(&input(&c)).unwrap();
        assert_eq!(out["proxies"][0]["appNames"], json!([r"c:\app\new.exe"]));
        assert_eq!(out["proxies"][0]["supportedProtocols"], json!(["TCP"]));
    }
    #[test]
    fn store_alias() {
        let mut c = defaults();
        c["ChatActionId"] = json!(3);
        c["Chat"] = json!(r"C:\Users\Name\AppData\Local\Microsoft\WindowsApps\chatgpt-desktop.exe");
        let out = rules(&input(&c)).unwrap();
        let names = out["proxies"][0]["appNames"].as_array().unwrap();
        assert_eq!(names.len(), 2);
        for suffix in [r"\chatgpt.exe", r"\openai\codex\bin\*\codex.exe"] {
            assert!(names.iter().any(|n| n.as_str().unwrap().ends_with(suffix)));
        }
        c["Games"] = json!("codex");
        assert!(rules(&input(&c)).is_err());
    }
    #[test]
    fn valid_settings() {
        let mut c = defaults();
        c["BrowserActionId"] = json!(2);
        c["ChatActionId"] = json!(3);
        c["Tunnels"] = json!([{"name":"App","mode":3,"path":r"C:\Apps\foo.exe"}]);
        validate(&c).unwrap();
    }
}
