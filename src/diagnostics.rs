//! Read-only probes. Never execute a discovered binary or use it as an elevated config path.
use std::path::Path;
use std::ptr::{null, null_mut};
use windows_sys::Win32::System::{Registry::*, Services::*};
fn reg(key: &str, name: &str) -> Result<Vec<u16>, u32> {
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<_>>();
    let mut buf = vec![0u16; 2048];
    let mut len = 4096;
    let err = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            wide(key).as_ptr(),
            wide(name).as_ptr(),
            RRF_RT_ANY,
            null_mut(),
            buf.as_mut_ptr().cast(),
            &mut len,
        )
    };
    if err != 0 {
        return Err(err);
    }
    buf.truncate(len as usize / 2);
    Ok(buf)
}
fn number(key: &str, name: &str) -> Result<u32, u32> {
    let b = reg(key, name)?;
    if b.len() != 2 {
        return Err(13);
    }
    Ok(b[0] as u32 | ((b[1] as u32) << 16))
}
pub(crate) fn service(name: &str) -> Result<u32, u32> {
    unsafe {
        let scm = OpenSCManagerW(null(), null(), SC_MANAGER_CONNECT);
        if scm.is_null() {
            return Err(5);
        }
        let h = OpenServiceW(
            scm,
            name.encode_utf16().chain([0]).collect::<Vec<_>>().as_ptr(),
            SERVICE_QUERY_STATUS,
        );
        let err = windows_sys::Win32::Foundation::GetLastError();
        CloseServiceHandle(scm);
        if h.is_null() {
            return Err(err);
        }
        let mut s = SERVICE_STATUS::default();
        let ok = QueryServiceStatus(h, &mut s);
        CloseServiceHandle(h);
        if ok == 0 {
            Err(5)
        } else {
            Ok(s.dwCurrentState)
        }
    }
}
fn check(
    found: bool,
    state: Result<u32, u32>,
    deps: impl FnOnce() -> Result<&'static str, u32>,
) -> &'static str {
    match state {
        Err(1060) => {
            if found {
                "service"
            } else {
                "missing"
            }
        }
        Ok(s @ (SERVICE_RUNNING | SERVICE_STOPPED)) => match deps() {
            Ok("") if s == SERVICE_STOPPED => "stopped",
            Ok("") => "installed",
            Ok(reason) => reason,
            Err(2 | 3) => "files",
            Err(_) => "unavailable",
        },
        _ => "unavailable",
    }
}
pub fn probe() -> &'static str {
    let exe = "ProxiFyre.exe";
    let mut dirs = vec![];
    if let Ok(p) = std::env::current_exe() {
        dirs.push(p.with_file_name(exe));
        dirs.push(p.with_file_name("ProxiFyre").join(exe))
    }
    for key in [
        "ProgramFiles",
        "ProgramFiles(x86)",
        "ProgramW6432",
        "LOCALAPPDATA",
    ] {
        if let Some(root) = std::env::var_os(key) {
            for sub in ["ProxiFyre", r"Programs\ProxiFyre", r"WireSock\ProxiFyre"] {
                dirs.push(Path::new(&root).join(sub).join(exe))
            }
        }
    }
    check(
        dirs.iter().any(|p| p.is_file()),
        service("ProxiFyreService"),
        || {
            let key = r"SYSTEM\CurrentControlSet\Services\ProxiFyreService";
            if number(key, "Start")? == 4 {
                return Ok("disabled");
            }
            let path = String::from_utf16_lossy(&reg(key, "ImagePath")?);
            let path = path.trim_end_matches('\0').trim();
            let binary = path
                .strip_prefix('"')
                .and_then(|p| p.split('"').next())
                .unwrap_or(path);
            let expected = crate::routing::location()
                .map_err(|_| 5u32)?
                .with_file_name(exe);
            if !expected.to_string_lossy().eq_ignore_ascii_case(binary) {
                return Ok("path");
            }
            for file in [
                exe,
                "socksify.dll",
                "Topshelf.dll",
                "Newtonsoft.Json.dll",
                "NLog.dll",
                "ProxiFyre.Configuration.dll",
            ] {
                let meta = std::fs::metadata(expected.with_file_name(file))
                    .map_err(|e| e.raw_os_error().unwrap_or(5) as u32)?;
                if !meta.is_file() || meta.len() == 0 {
                    return Ok("files");
                }
            }
            match service("ndisrd") {
                Ok(SERVICE_RUNNING) => (),
                Ok(_) | Err(1060) => return Ok("driver"),
                Err(e) => return Err(e),
            }
            match number(
                r"SOFTWARE\Microsoft\NET Framework Setup\NDP\v4\Full",
                "Release",
            ) {
                Ok(n) if n >= 461808 => (),
                Ok(_) | Err(2) => return Ok("dotnet"),
                Err(e) => return Err(e),
            }
            match number(
                r"SOFTWARE\WOW6432Node\Microsoft\VisualStudio\14.0\VC\Runtimes\x64",
                "Installed",
            )
            .or_else(|_| {
                number(
                    r"SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\x64",
                    "Installed",
                )
            }) {
                Ok(1) => (),
                Ok(_) | Err(2) => return Ok("vc"),
                Err(e) => return Err(e),
            }
            Ok("")
        },
    )
}
pub fn ready(s: &str) -> bool {
    matches!(s, "stopped" | "installed")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn states() {
        assert_eq!(check(false, Err(1060), || unreachable!()), "missing");
        assert_eq!(check(true, Err(1060), || unreachable!()), "service");
        assert_eq!(check(true, Err(5), || unreachable!()), "unavailable");
        assert_eq!(check(true, Ok(SERVICE_STOPPED), || Ok("")), "stopped");
        assert_eq!(check(true, Ok(SERVICE_RUNNING), || Ok("")), "installed");
        assert_eq!(check(true, Ok(SERVICE_RUNNING), || Ok("driver")), "driver");
        assert_eq!(check(true, Ok(SERVICE_STOPPED), || Err(2)), "files");
    }
    #[test]
    fn local_probe() {
        println!("local ProxiFyre = {}", probe());
    }
}
