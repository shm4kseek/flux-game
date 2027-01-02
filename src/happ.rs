//! Windows split tunnelling. Configured rules and observed connections are separate.
use crate::{config::*, i18n::t};
use serde_json::{json, Value as V};
use std::collections::BTreeSet;
use windows_sys::Win32::{
    NetworkManagement::IpHelper::*,
    Networking::WinSock::{AF_INET, AF_INET6},
    System::Registry::*,
};

pub(crate) const PER_APP: &str =
    r"Software\Happ\OrganizationDefaults\Preferences\TunnelSettings\PerAppProxy";
const ADVANCED: &str = r"Software\Happ\OrganizationDefaults\Preferences\AdvancedSettings";
pub(crate) fn wide(x: &str) -> Vec<u16> {
    x.encode_utf16().chain([0]).collect()
}

pub fn direct(c: &V) -> Res<BTreeSet<String>> {
    let mut list = BTreeSet::new();
    let raw = c["DirectApps"].as_str().ok_or(t("split.invalid"))?;
    if raw.len() > 8192 {
        return Err(t("split.invalid").into());
    }
    for line in raw.lines().map(str::trim).filter(|n| !n.is_empty()) {
        let lower = line.to_lowercase();
        let name = lower.strip_suffix(".exe").unwrap_or(&lower);
        if name.is_empty()
            || name.len() > 120
            || name.starts_with('.')
            || name.ends_with(['.', ' '])
            || !name
                .chars()
                .all(|v| v.is_alphanumeric() || " _-().+".contains(v))
        {
            return Err(t("split.invalid").into());
        }
        if matches!(
            name,
            "chatgpt"
                | "chatgpt-desktop"
                | "codex"
                | "codex-app-server"
                | "happ"
                | "happd"
                | "flux"
                | "xray"
                | "system"
                | "svchost"
                | "winws"
                | "winws2"
                | "proxifyre"
                | "sing-box"
        ) {
            return Err(t("split.protected").into());
        }
        list.insert(format!("{name}.exe"));
    }
    if list.len() > 128 {
        return Err(t("split.invalid").into());
    }
    Ok(list)
}

fn setting(path: &str, name: &str) -> Option<String> {
    let mut data = [0u16; 512];
    let mut len = 1024;
    let mut ty = 0;
    let rc = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            wide(path).as_ptr(),
            wide(name).as_ptr(),
            RRF_RT_REG_SZ | RRF_RT_REG_DWORD,
            &mut ty,
            data.as_mut_ptr().cast(),
            &mut len,
        )
    };
    if rc != 0 {
        return None;
    }
    if ty == REG_DWORD {
        return Some((data[0] as u32 | ((data[1] as u32) << 16)).to_string());
    }
    Some(
        String::from_utf16_lossy(&data[..len as usize / 2])
            .trim_end_matches('\0')
            .to_lowercase(),
    )
}

fn selected_interface() -> Option<String> {
    let mut idx = 0;
    let mut id = Default::default();
    let mut alias = [0u16; 257];
    unsafe {
        if GetBestInterface(u32::from_ne_bytes([1, 1, 1, 1]), &mut idx) != 0
            || ConvertInterfaceIndexToLuid(idx, &mut id) != 0
            || ConvertInterfaceLuidToAlias(&id, alias.as_mut_ptr(), alias.len()) != 0
        {
            return None;
        }
    }
    Some(
        String::from_utf16_lossy(&alias)
            .trim_end_matches('\0')
            .to_owned(),
    )
}
pub fn tun_route() -> bool {
    selected_interface().is_some_and(|s| s.to_lowercase().starts_with("happ"))
}
pub fn tun_configured() -> bool {
    matches!(setting(ADVANCED, "tun").as_deref(), Some("true" | "1"))
}
pub fn overview() -> V {
    let route = selected_interface();
    let sys = setting(
        r"Software\Microsoft\Windows\CurrentVersion\Internet Settings",
        "ProxyEnable",
    );
    json!({"tun":route.as_ref().is_some_and(|s|s.to_lowercase().starts_with("happ")),
        "interface":route,"proxy":sys.as_deref()==Some("1"),"provider":setting(ADVANCED,"tunProvider"),
        "enabled":matches!(setting(PER_APP,"enabled").as_deref(),Some("true"|"1")),
        "mode":setting(PER_APP,"mode")})
}

// Query only established sockets owned by the two desktop components.
// Never retain addresses, remote hosts, chat data or command lines.
fn sockets(c: &V) -> Option<V> {
    let tasks = crate::platform::process_ids();
    let mut tally = json!({});
    for (_, name) in &tasks {
        if matches!(name.as_str(), "chatgpt" | "codex") {
            tally[name] = json!({"tcp":0,"local":0})
        }
    }
    for af in [AF_INET, AF_INET6] {
        let mut size = 0;
        let mut data = Vec::<u32>::new();
        let mut complete = false;
        for _ in 0..3 {
            let rc = unsafe {
                GetExtendedTcpTable(
                    if data.is_empty() {
                        std::ptr::null_mut()
                    } else {
                        data.as_mut_ptr().cast()
                    },
                    &mut size,
                    0,
                    af as u32,
                    TCP_TABLE_OWNER_PID_ALL,
                    0,
                )
            };
            if rc == 0 {
                complete = true;
                break;
            }
            if rc != 122 || size > 16 * 1024 * 1024 {
                return None;
            }
            data.resize(size as usize / 4 + 64, 0);
            size = (data.len() * 4) as u32;
        }
        if !complete {
            return None;
        }
        let count = *data.first()? as usize;
        let stride = if af == AF_INET { 6 } else { 14 };
        if size as usize > data.len() * 4 || count > (data.len() - 1) / stride {
            return None;
        }
        for row in data[1..].chunks_exact(stride).take(count) {
            // MIB_TCPROW_OWNER_PID and MIB_TCP6ROW_OWNER_PID consist of 32-bit fields.
            let (pid, state, local, port) = if af == AF_INET {
                (row[5], row[0], row[3].to_ne_bytes()[0] == 127, row[4])
            } else {
                let ip = std::net::Ipv6Addr::from(std::array::from_fn::<_, 16, _>(|i| {
                    row[6 + i / 4].to_ne_bytes()[i % 4]
                }));
                (
                    row[13],
                    row[12],
                    ip.is_loopback() || ip.to_ipv4_mapped().is_some_and(|ip| ip.is_loopback()),
                    row[11],
                )
            };
            if state != 5 {
                continue;
            }
            let Some((_, name)) = tasks.iter().find(|(id, _)| *id == pid) else {
                continue;
            };
            if tally.get(name).is_none() {
                continue;
            }
            let port = u16::from_be(port as u16) as u64;
            if local && ![num(c, "SocksPort"), num(c, "HttpPort")].contains(&port) {
                continue;
            }
            let key = if local { "local" } else { "tcp" };
            tally[name][key] = json!(num(&tally[name], key) + 1);
        }
    }
    Some(tally)
}
pub fn inspect(c: &V) -> V {
    let mut info = overview();
    info["split"] = crate::split::state(c, &info);
    info["clientRunning"] = json!(crate::platform::processes().iter().any(|p| p == "happ"));
    info["clients"] = json!(sockets(c));
    info
}

// One retry per user-initiated session. A deliberate disconnect, closing
// Happ, or switching profiles cancels the watchdog. No requests to the web.
use std::time::{Duration, Instant};
#[derive(Default)]
pub struct Recovery {
    armed: bool,
    spent: bool,
    last_ok: Option<Instant>,
}
impl Recovery {
    pub fn disarm(&mut self) {
        *self = Self::default()
    }
    pub fn connected(&mut self, now: Instant) {
        if !self.spent {
            self.armed = true;
            self.last_ok = Some(now)
        }
    }
    pub fn armed(&self) -> bool {
        self.armed
    }
    pub fn retry(&mut self, now: Instant, online: bool) -> bool {
        if !self.armed {
            return false;
        }
        if online {
            self.last_ok = Some(now);
            return false;
        }
        if self
            .last_ok
            .is_some_and(|t| now.saturating_duration_since(t) >= Duration::from_secs(10))
        {
            self.armed = false;
            self.spent = true;
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recovery_limited() {
        let mut r = Recovery::default();
        let now = Instant::now();
        let later = |n| now + Duration::from_secs(n);
        assert!(!r.retry(now, false));
        r.connected(now);
        assert!(!r.retry(later(7), false));
        assert!(!r.retry(later(8), true));
        assert!(!r.retry(later(14), false));
        assert!(r.retry(later(19), false));
        r.connected(later(21));
        assert!(!r.retry(later(40), false));
        r.disarm();
        r.connected(later(41));
        r.disarm();
        assert!(!r.retry(later(70), false));
    }
    #[test]
    fn normalizes() {
        assert_eq!(
            direct(&json!({"DirectApps":"  RustClient.EXE\nrustclient\nCS2"}))
                .unwrap()
                .into_iter()
                .collect::<Vec<_>>(),
            ["cs2.exe", "rustclient.exe"]
        );
    }
    #[test]
    fn protect() {
        for n in [
            "*.exe",
            "ChatGPT",
            "CoDeX.exe",
            "xray.exe",
            "Happ",
            r"C:\a.exe",
            "a,b",
            "a|b",
            "a#b",
            "..",
            "codex .exe",
        ] {
            assert!(direct(&json!({"DirectApps":n})).is_err(), "{n}")
        }
    }
    #[test]
    fn local_inspection() {
        let v = inspect(&defaults());
        assert!(v["tun"].is_boolean());
        println!(
            "Happ TUN: {}, system proxy: {}, desktop: {}",
            v["tun"], v["proxy"], v["clients"]
        );
    }
}
