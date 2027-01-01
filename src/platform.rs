use crate::config::*;
use serde_json::{json, Value as V};
use std::{
    io::{Read, Write},
    net::{Ipv4Addr, TcpStream},
    path::Path,
    process::Command,
    time::Duration,
};
pub fn address(s: &str) -> Res<Ipv4Addr> {
    s.parse::<Ipv4Addr>()
        .ok()
        .filter(|x| x.octets()[0] != 0 && x.octets()[0] < 224)
        .ok_or("Укажите IPv4 сервера".into())
}
#[cfg(windows)]
fn ping(ip: Ipv4Addr, ms: u32) -> Option<u32> {
    use windows_sys::Win32::{Foundation::INVALID_HANDLE_VALUE, NetworkManagement::IpHelper::*};
    // The reply includes ICMP_ECHO_REPLY plus the echoed bytes and optional error data.
    unsafe {
        let h = IcmpCreateFile();
        if h == INVALID_HANDLE_VALUE {
            return None;
        }
        let mut buf = [0u64; 32];
        let data = b"Flux";
        let count = IcmpSendEcho(
            h,
            u32::from_ne_bytes(ip.octets()),
            data.as_ptr().cast(),
            4,
            std::ptr::null(),
            buf.as_mut_ptr().cast(),
            256,
            ms,
        );
        IcmpCloseHandle(h);
        if count == 0 {
            return None;
        }
        let reply = &*buf.as_ptr().cast::<ICMP_ECHO_REPLY>();
        (reply.Status == 0).then_some(reply.RoundTripTime)
    }
}
#[cfg(target_os = "macos")]
fn ping(ip: Ipv4Addr, ms: u32) -> Option<u32> {
    let out = Command::new("/sbin/ping")
        .env("LC_ALL", "C")
        .args(["-n", "-c", "1", "-W", &ms.to_string(), &ip.to_string()])
        .output()
        .ok()?;
    let line = String::from_utf8_lossy(&out.stdout);
    let n = line
        .split("time=")
        .nth(1)?
        .split_whitespace()
        .next()?
        .parse::<f64>()
        .ok()?;
    Some(n.round() as u32)
}
pub fn sample(c: &V, alive: impl Fn() -> bool) -> Res<V> {
    let target = num(c, "Target");
    let list = match target {
        0 => vec!["1.1.1.1", "8.8.8.8"],
        1 => vec!["1.1.1.1"],
        2 => vec!["8.8.8.8"],
        _ => vec![text(c, "IP")],
    };
    let mut result = V::Null;
    for host in list {
        let ip = address(host)?;
        let mut v = vec![];
        for _ in 0..num(c, "Samples") {
            if !alive() {
                return Err("Замер отменён".into());
            }
            if let Some(t) = ping(ip, num(c, "Timeout") as u32) {
                v.push(t);
            }
        }
        result = json!({"host":host,"values":v,"sent":num(c,"Samples")});
        if !v.is_empty() {
            break;
        }
    }
    Ok(result)
}
pub fn online(port: u64, socks: bool) -> bool {
    let t = Duration::from_millis(650);
    let Ok(mut s) = TcpStream::connect_timeout(&([127, 0, 0, 1], port as u16).into(), t) else {
        return false;
    };
    if !socks {
        return true;
    }
    let _ = s.set_read_timeout(Some(t));
    let _ = s.set_write_timeout(Some(t));
    let mut b = [0; 2];
    s.write_all(&[5, 1, 0]).is_ok() && s.read_exact(&mut b).is_ok() && b == [5, 0]
}
#[cfg(windows)]
fn processes() -> Vec<String> {
    use windows_sys::Win32::{
        Foundation::{CloseHandle, INVALID_HANDLE_VALUE},
        System::Diagnostics::ToolHelp::*,
        System::RemoteDesktop::ProcessIdToSessionId,
        System::Threading::GetCurrentProcessId,
    };
    let mut names = vec![];
    unsafe {
        let h = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if h == INVALID_HANDLE_VALUE {
            return names;
        }
        let mut p: PROCESSENTRY32W = std::mem::zeroed();
        p.dwSize = std::mem::size_of_val(&p) as _;
        let mut session = 0;
        ProcessIdToSessionId(GetCurrentProcessId(), &mut session);
        let mut ok = Process32FirstW(h, &mut p);
        while ok != 0 {
            let mut id = 0;
            if ProcessIdToSessionId(p.th32ProcessID, &mut id) != 0 && id == session {
                let n = p
                    .szExeFile
                    .iter()
                    .position(|v| *v == 0)
                    .unwrap_or(p.szExeFile.len());
                names.push(
                    String::from_utf16_lossy(&p.szExeFile[..n])
                        .to_lowercase()
                        .trim_end_matches(".exe")
                        .to_owned(),
                );
            }
            ok = Process32NextW(h, &mut p);
        }
        CloseHandle(h);
    }
    names
}
#[cfg(target_os = "macos")]
fn processes() -> Vec<String> {
    Command::new("/bin/ps")
        .args(["-xco", "comm="])
        .output()
        .map(|out| {
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .map(|s| s.trim().to_lowercase())
                .collect()
        })
        .unwrap_or_default()
}
pub fn status(c: &V, auto_mode: bool) -> V {
    let list = processes();
    let game = if auto_mode {
        text(c, "Games")
            .lines()
            .map(str::trim)
            .find(|n| {
                !n.is_empty()
                    && list
                        .iter()
                        .any(|p| p == n.to_lowercase().trim_end_matches(".exe"))
            })
            .unwrap_or("")
    } else {
        ""
    };
    let zap = list
        .iter()
        .any(|n| matches!(n.as_str(), "winws" | "winws2" | "nfqws" | "tpws" | "dvtws"));
    let proxy = num(c, "Kind") != 2;
    json!({"http":proxy&&online(num(c,"HttpPort"),false),"socks":proxy&&online(num(c,"SocksPort"),true),"game":game,"zap":zap})
}
fn path<'a>(c: &'a V, key: &str) -> Res<&'a Path> {
    let p = Path::new(text(c, key));
    if !p.is_absolute() || !p.exists() {
        return Err(format!("Укажите файл {key} в настройках"));
    }
    Ok(p)
}
fn app(p: &Path, new: bool) -> Command {
    #[cfg(target_os = "macos")]
    if p.extension().is_some_and(|x| x == "app") {
        let mut cmd = Command::new("/usr/bin/open");
        if new {
            cmd.arg("-n");
        }
        cmd.arg("-a").arg(p).arg("--args");
        return cmd;
    }
    let _ = new;
    Command::new(p)
}
fn spawn(cmd: &mut Command) -> Res<()> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    cmd.spawn().map(|_| ()).map_err(|e| e.to_string())
}
fn launch_browser(c: &V, proxy: bool, chat: bool) -> Res<()> {
    let p = path(c, "Browser")?;
    let mut cmd = app(p, true);
    let dir = root().join(if proxy {
        "BrowserProxy"
    } else {
        "BrowserDirect"
    });
    cmd.arg(format!("--user-data-dir={}", dir.display()))
        .arg("--no-first-run");
    if proxy {
        let http = flag(c, "UseHttp");
        let port = num(c, if http { "HttpPort" } else { "SocksPort" });
        if num(c, "Kind") == 2 || !online(port, !http) {
            return Err("Подключите локальный прокси и проверьте порт".into());
        }
        cmd.arg(format!(
            "--proxy-server={}://127.0.0.1:{port}",
            if http { "http" } else { "socks5" }
        ));
    } else {
        cmd.arg("--no-proxy-server");
    }
    if chat {
        cmd.arg("https://chatgpt.com/");
    }
    spawn(&mut cmd)
}
#[cfg(windows)]
fn run_zap(c: &V, p: &Path) -> Res<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    let dir = p.parent().ok_or("Нет папки")?;
    let state = dir.join("utils/game_filter.enabled");
    if flag(c, "RequireFilter")
        && (!dir.join("utils").is_dir()
            || (state.exists()
                && !std::fs::read_to_string(state)
                    .unwrap_or_default()
                    .lines()
                    .any(|s| s.trim() == "mode=disabled")))
    {
        return Err("Проверьте Game Filter в своей сборке.".into());
    }
    let file: Vec<u16> = p.as_os_str().encode_wide().chain([0]).collect();
    let folder: Vec<u16> = dir.as_os_str().encode_wide().chain([0]).collect();
    let verb: Vec<u16> = if flag(c, "Elevated") { "runas" } else { "open" }
        .encode_utf16()
        .chain([0])
        .collect();
    let rc = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            folder.as_ptr(),
            1,
        )
    };
    if rc as isize <= 32 {
        return Err("Windows отменила запуск профиля".into());
    }
    Ok(())
}
// The selected executable receives proxy settings only in its own process.
fn tunnel_command(t: &V, port: u64) -> Res<Command> {
    let p = path(t, "path")?;
    if !p.is_file() || !p.extension().is_some_and(|s| s.eq_ignore_ascii_case("exe")) {
        return Err("Выберите EXE-файл".into());
    }
    let mode = num(t, "mode");
    let mut cmd = Command::new(p);
    cmd.current_dir(p.parent().ok_or("Нет папки")?);
    let protocol = if mode == 2 { "socks5" } else { "http" };
    let url = format!("{protocol}://127.0.0.1:{port}");
    if mode != 0 {
        cmd.arg(format!("--proxy-server={url}"));
    }
    for k in ["HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY"] {
        cmd.env(k, &url);
    }
    cmd.env("NO_PROXY", "localhost,127.0.0.1,::1");
    if mode != 2 {
        cmd.env("NODE_USE_ENV_PROXY", "1");
    }
    Ok(cmd)
}
pub(crate) fn ensure_proxy(c: &V, socks: bool) -> Res<u64> {
    let port = num(c, if socks { "SocksPort" } else { "HttpPort" });
    if num(c, "Kind") == 2 {
        return Err("Выберите профиль с прокси".into());
    }
    if online(port, socks) {
        return Ok(port);
    }
    if num(c, "Kind") != 0 {
        return Err("Подключите локальный прокси".into());
    }
    Err("Сначала подключите Happ на главном экране".into())
}
fn switch_happ(c: &V, connect: bool) -> Res<()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = LOCK.try_lock().map_err(|_| "Дождитесь переключения")?;
    let socks = !flag(c, "UseHttp");
    let port = num(c, if socks { "SocksPort" } else { "HttpPort" });
    #[cfg(windows)]
    if !connect
        && matches!(
            crate::routing::status(c)["state"].as_str(),
            Some("active" | "changed")
        )
    {
        crate::routing::apply(c, true)?;
    }
    if online(port, socks) != connect {
        launch(c, if connect { "connect" } else { "disconnect" })?;
        let until = std::time::Instant::now() + Duration::from_secs(15);
        while online(port, socks) != connect {
            if std::time::Instant::now() >= until {
                return Err(format!(
                    "Happ не подтвердил переключение. Проверьте порт {port}"
                ));
            }
            std::thread::sleep(Duration::from_millis(300));
        }
    }
    #[cfg(windows)]
    if connect && flag(c, "TunnelAuto") {
        let r = crate::routing::status(c);
        if r["state"] == "off" && num(&r, "count") > 0 {
            crate::routing::apply(c, false)?;
        }
    }
    Ok(())
}
#[cfg(windows)]
fn system_launch(c: &V, exe: &Path) -> Res<()> {
    if crate::routing::status(c)["state"] != "active" {
        return Err("Сначала примените правила в разделе Туннели".into());
    }
    ensure_proxy(c, true)?;
    spawn(&mut Command::new(exe))
}
pub fn start(c: &V, action: &str) -> Res<()> {
    #[cfg(windows)]
    if action == "stopZap" {
        return stop_zap(c);
    }
    #[cfg(windows)]
    {
        let managed = match action {
            "browser" if num(c, "BrowserActionId") == 2 => Some(path(c, "Browser")?),
            "chat" if num(c, "ChatActionId") == 3 => Some(path(c, "Chat")?),
            _ => None,
        };
        if let Some(exe) = managed {
            return system_launch(c, exe);
        }
    }
    if let Some(id) = action.strip_prefix("tunnel:") {
        let i = id.parse::<usize>().map_err(|_| "Нет приложения")?;
        let t = c["Tunnels"].get(i).ok_or("Нет приложения")?;
        let p = path(t, "path")?;
        #[cfg(windows)]
        if num(t, "mode") == 3 {
            return system_launch(c, p);
        }
        if num(t, "mode") == 4 {
            return Err("Туннель выключен".into());
        }
        let stem = p
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase();
        if processes().contains(&stem) {
            return Err("Сначала полностью закройте приложение, включая трей.".into());
        }
        let port = ensure_proxy(c, num(t, "mode") == 2)?;
        return spawn(&mut tunnel_command(t, port)?);
    }
    if matches!(action, "connect" | "disconnect") && num(c, "Kind") == 0 {
        return switch_happ(c, action == "connect");
    }
    if (action == "browser" && num(c, "BrowserActionId") == 0)
        || (action == "chat" && num(c, "ChatActionId") == 1)
    {
        ensure_proxy(c, !flag(c, "UseHttp"))?;
    }
    if cfg!(windows) && action == "chat" && num(c, "ChatActionId") == 0 {
        ensure_proxy(c, false)?;
    }
    launch(c, action)
}
#[cfg(windows)]
fn stop_zap(c: &V) -> Res<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    let profile = path(c, "Profile")?;
    if hash(text(c, "Profile"))? != text(c, "Fingerprint") {
        return Err("Выберите профиль Zapret заново".into());
    }
    let dir = profile.parent().ok_or("Нет папки")?;
    let script = dir.join("service.bat");
    let bytes = std::fs::read(&script).map_err(|_| "Рядом с профилем нет service.bat")?;
    let supported = String::from_utf8_lossy(&bytes).contains("if \"%~1\"==\"flux_remove\"");
    let msg = if supported {
        "Remove Services остановит все winws и удалит службы Zapret и WinDivert. Это может затронуть другие программы."
    } else {
        "В открывшемся меню выберите Remove Services. Это может затронуть другие программы, использующие WinDivert."
    };
    if rfd::MessageDialog::new()
        .set_title("Отключить Zapret?")
        .set_description(format!(
            "{msg}\n\nРазрешить запуск от администратора?\n{}",
            script.display()
        ))
        .set_buttons(rfd::MessageButtons::YesNo)
        .show()
        != rfd::MessageDialogResult::Yes
    {
        return Err("Отключение отменено".into());
    }
    if std::fs::read(&script).ok().as_ref() != Some(&bytes) {
        return Err("service.bat изменён".into());
    }
    let wide = |p: &Path| p.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>();
    let file = wide(&script);
    let folder = wide(dir);
    let verb = wide(Path::new("runas"));
    let arg = wide(Path::new("flux_remove"));
    let rc = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            if supported {
                arg.as_ptr()
            } else {
                std::ptr::null()
            },
            folder.as_ptr(),
            1,
        )
    };
    if rc as isize <= 32 {
        return Err("Windows отменила запуск service.bat".into());
    }
    Ok(())
}
pub fn launch(c: &V, action: &str) -> Res<()> {
    match action {
        "browser" => launch_browser(c, num(c, "BrowserActionId") == 0, false),
        "chat" if num(c, "ChatActionId") != 0 => {
            launch_browser(c, num(c, "ChatActionId") == 1, true)
        }
        "chat" => {
            let p = path(c, "Chat")?;
            #[cfg(target_os = "macos")]
            {
                spawn(&mut app(p, false))
            }
            #[cfg(windows)]
            {
                if processes().iter().any(|s| s == "chatgpt") {
                    return Err("ChatGPT уже запущен. Перед сменой прокси закройте его.".into());
                }
                let port = num(c, "HttpPort");
                if num(c, "Kind") == 2 || !online(port, false) {
                    return Err("Проверьте HTTP-порт прокси".into());
                }
                let url = format!("http://127.0.0.1:{port}");
                let mut cmd = app(p, false);
                cmd.arg(format!("--proxy-server={url}"));
                for k in ["HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY"] {
                    cmd.env(k, &url);
                }
                cmd.env("NO_PROXY", "localhost,127.0.0.1,::1")
                    .env("NODE_USE_ENV_PROXY", "1");
                spawn(&mut cmd)
            }
        }
        "open" | "connect" | "disconnect" => {
            let p = path(c, "Happ")?;
            let mut cmd = app(p, false);
            if action != "open" && num(c, "Kind") == 0 {
                if !p
                    .file_stem()
                    .is_some_and(|n| n.eq_ignore_ascii_case("happ"))
                {
                    return Err("Выберите Happ или режим другого клиента".into());
                }
                let uri = if action == "connect" {
                    "happ://connect"
                } else {
                    "happ://disconnect"
                };
                #[cfg(windows)]
                return quiet_happ(p, uri);
                #[cfg(target_os = "macos")]
                {
                    cmd = Command::new("/usr/bin/open");
                    cmd.arg("-a").arg(p).arg(uri);
                }
            }
            spawn(&mut cmd)
        }
        "zap" => {
            let p = path(c, "Profile")?;
            if hash(text(c, "Profile"))? != text(c, "Fingerprint") {
                return Err("Файл изменился. Выберите его заново.".into());
            }
            if processes()
                .iter()
                .any(|s| matches!(s.as_str(), "winws" | "winws2" | "tpws" | "dvtws"))
            {
                return Err("Zapret уже запущен".into());
            }
            #[cfg(windows)]
            {
                run_zap(c, p)
            }
            #[cfg(target_os = "macos")]
            {
                spawn(Command::new(p).current_dir(p.parent().ok_or("Нет папки")?))
            }
        }
        _ => Err("Неизвестное действие".into()),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_ping() {
        assert!(ping(Ipv4Addr::LOCALHOST, 1000).is_some());
        assert!(address("255.255.255.255").is_err());
    }
    #[test]
    fn reject_invalid_tunnel() {
        assert!(start(&defaults(), "tunnel:0").is_err());
        assert!(start(&defaults(), "tunnel:-1").is_err());
        assert!(start(&defaults(), "tunnel:").is_err());
    }
    #[test]
    #[cfg(windows)]
    fn tunnel_is_process_local() {
        for mode in [0, 1, 2] {
            let exe = std::env::current_exe().unwrap();
            let t = json!({"path":exe,"mode":mode});
            let cmd = tunnel_command(&t, 10809).unwrap();
            let url = if mode == 2 {
                "socks5://127.0.0.1:10809"
            } else {
                "http://127.0.0.1:10809"
            };
            assert_eq!(cmd.get_program(), exe.as_os_str());
            for key in ["HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY"] {
                assert!(cmd
                    .get_envs()
                    .any(|(k, v)| k == key && v == Some(std::ffi::OsStr::new(url))));
            }
            if mode == 0 {
                assert_eq!(cmd.get_args().count(), 0)
            } else {
                assert_eq!(
                    cmd.get_args().next().unwrap(),
                    std::ffi::OsStr::new(&format!("--proxy-server={url}"))
                )
            }
        }
    }
    #[test]
    fn no_unknown_commands() {
        assert!(launch(&defaults(), "other").is_err());
    }
}

// Qt may reactivate an existing instance even when the launcher requests SW_HIDE.
#[cfg(windows)]
fn quiet_happ(p: &Path, uri: &str) -> Res<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::{
        Foundation::*,
        System::Threading::*,
        UI::{Shell::ShellExecuteW, WindowsAndMessaging::*},
    };
    unsafe extern "system" fn hide(hwnd: HWND, data: LPARAM) -> i32 {
        if IsWindowVisible(hwnd) == 0 || !GetWindow(hwnd, GW_OWNER).is_null() {
            return 1;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        let proc = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if !proc.is_null() {
            let mut buf = [0u16; 1024];
            let mut len = buf.len() as u32;
            let ok = QueryFullProcessImageNameW(proc, 0, buf.as_mut_ptr(), &mut len);
            CloseHandle(proc);
            if ok != 0
                && String::from_utf16_lossy(&buf[..len as usize])
                    .eq_ignore_ascii_case(&*(data as *const String))
            {
                ShowWindowAsync(hwnd, SW_HIDE);
            }
        }
        1
    }
    let exe: Vec<u16> = p.as_os_str().encode_wide().chain([0]).collect();
    let arg: Vec<u16> = uri.encode_utf16().chain([0]).collect();
    let path = p.to_string_lossy().into_owned();
    unsafe {
        if ShellExecuteW(
            std::ptr::null_mut(),
            std::ptr::null(),
            exe.as_ptr(),
            arg.as_ptr(),
            std::ptr::null(),
            SW_HIDE,
        ) as isize
            <= 32
        {
            return Err("Не удалось запустить Happ".into());
        }
    }
    std::thread::spawn(move || {
        for i in 0..100 {
            unsafe {
                EnumWindows(Some(hide), &path as *const String as isize);
            }
            std::thread::sleep(Duration::from_millis(if i < 60 { 20 } else { 80 }));
        }
    });
    Ok(())
}
