#![recursion_limit = "512"]
#![cfg_attr(windows, windows_subsystem = "windows")]
mod config;
mod platform;
#[cfg(windows)]
mod routing;
use base64::{engine::general_purpose::STANDARD, Engine};
use config::*;
use serde_json::{json, Value as V};
use std::{
    fs,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
    thread,
    time::{Duration, Instant},
};
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::WindowBuilder,
};
use wry::{WebView, WebViewBuilder};
const MAC: bool = cfg!(target_os = "macos");
enum Msg {
    Input(V),
    Report(V),
    Status(u64, V),
    Ping(u64, Res<V>),
    Wake,
    Tick,
}
fn send(w: &WebView, v: V) {
    let _ = w.evaluate_script(&format!("window.receive&&window.receive({v})"));
}
fn note(s: &str) -> V {
    json!({"note":s})
}
fn skin(c: &V) -> V {
    let mut p = json!({"Format":1});
    copy_keys(&mut p, c, LOOK);
    p
}
fn wallpaper(c: &V) -> String {
    let p = text(c, "Wallpaper");
    let Ok(m) = fs::metadata(p) else {
        return String::new();
    };
    if m.len() > 16_000_000 {
        return String::new();
    }
    let Ok(b) = fs::read(p) else {
        return String::new();
    };
    let mime = if b.starts_with(b"\x89PNG") {
        "png"
    } else if b.starts_with(b"\xff\xd8") {
        "jpeg"
    } else {
        return String::new();
    };
    format!("data:image/{mime};base64,{}", STANDARD.encode(b))
}
fn pick(k: &str) -> Res<Option<String>> {
    let d = rfd::FileDialog::new();
    let d = match k {
        "Profile" => {
            if MAC {
                d.set_title("Выберите доверенный исполняемый файл или скрипт Zapret")
            } else {
                d.add_filter("Zapret", &["bat", "cmd"])
            }
        }
        "Browser" | "Happ" | "Chat" | "Tunnel" => {
            if MAC {
                d.add_filter("Приложение", &["app"])
            } else {
                d.add_filter("Приложение", &["exe"])
            }
        }
        "Wallpaper" => d.add_filter("Изображение", &["jpg", "jpeg", "png"]),
        _ => return Err("Проверьте тип файла".into()),
    };
    let Some(path) = d.pick_file() else {
        return Ok(None);
    };
    #[cfg(windows)]
    if !matches!(path.components().next(),Some(std::path::Component::Prefix(p)) if matches!(p.kind(),std::path::Prefix::Disk(_)|std::path::Prefix::VerbatimDisk(_)))
    {
        return Err("Выберите локальный файл".into());
    }
    if k == "Tunnel"
        && (!path.is_file()
            || !path
                .extension()
                .is_some_and(|x| x.eq_ignore_ascii_case("exe")))
    {
        return Err("Выберите локальный EXE-файл".into());
    }
    if k == "Profile" {
        if !path.is_file()
            || (!MAC
                && !matches!(
                    path.extension()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_lowercase()
                        .as_str(),
                    "bat" | "cmd"
                ))
        {
            return Err("Нужен файл профиля".into());
        }
        let ans = rfd::MessageDialog::new()
            .set_title("Доверенный профиль Zapret")
            .set_description(format!(
                "Разрешить запуск этого файла? Проверьте также его зависимости.\n{}",
                path.display()
            ))
            .set_buttons(rfd::MessageButtons::YesNo)
            .show();
        if ans != rfd::MessageDialogResult::Yes {
            return Ok(None);
        }
    }
    Ok(Some(path.to_string_lossy().into_owned()))
}
fn change(c: &mut V, v: &V) -> Res<()> {
    let mut next = c.clone();
    match text(v, "cmd") {
        "save" => {
            for (k, val) in v["patch"].as_object().ok_or("Нет параметров")? {
                if next.get(k).is_none()
                    || matches!(
                        k.as_str(),
                        "Happ"
                            | "Tunnels"
                            | "Browser"
                            | "Chat"
                            | "Profile"
                            | "Fingerprint"
                            | "Others"
                            | "Wallpaper"
                    )
                {
                    return Err("Путь выбирается через диалог".into());
                }
                next[k] = val.clone();
            }
        }
        "addTunnel" => {
            if MAC {
                return Err("Только для Windows".into());
            }
            let Some(p) = pick("Tunnel")? else {
                return Ok(());
            };
            let list = next["Tunnels"].as_array_mut().ok_or("Нет списка")?;
            if list
                .iter()
                .any(|t| text(t, "path").to_lowercase() == p.to_lowercase())
            {
                return Err("Приложение уже добавлено".into());
            }
            let name = std::path::Path::new(&p)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Приложение")
                .chars()
                .take(64)
                .collect::<String>();
            list.push(json!({"path":p,"name":name,"mode":3}));
        }
        "editTunnel" | "removeTunnel" => {
            let list = next["Tunnels"].as_array_mut().ok_or("Нет списка")?;
            let i = v["index"].as_u64().ok_or("Нет номера")? as usize;
            let item = list.get_mut(i).ok_or("Нет приложения")?;
            if text(item, "path") != text(v, "path") {
                return Err("Список изменился".into());
            }
            if text(v, "cmd") == "removeTunnel" {
                list.remove(i);
            } else {
                item["name"] = json!(text(v, "name").trim());
                item["mode"] = v["mode"].clone();
            }
        }
        "pick" => {
            let key = text(v, "key");
            if key == "Tunnel" {
                return Err("Выберите раздел приложений".into());
            }
            let Some(p) = pick(key)? else { return Ok(()) };
            if key == "Profile" {
                next["Fingerprint"] = json!(hash(&p)?);
            }
            next[key] = json!(p);
            if key == "Wallpaper" && wallpaper(&next).is_empty() {
                return Err("Выберите PNG или JPEG размером до 16 МБ".into());
            }
        }
        "clear" => {
            let k = text(v, "key");
            if matches!(k, "Happ" | "Browser" | "Chat" | "Profile" | "Wallpaper") {
                next[k] = json!("");
                if k == "Profile" {
                    next["Fingerprint"] = json!("")
                }
            }
        }
        "vpn" => {
            let mut profile = json!({});
            copy_keys(&mut profile, c, VPN);
            let mut others = c["Others"].as_array().cloned().unwrap_or_default();
            let chosen = match text(v, "mode") {
                "add" => {
                    let mut new = defaults();
                    new["Name"] = json!(format!("VPN {}", others.len() + 2));
                    new["Kind"] = json!(1);
                    new["Happ"] = json!("");
                    new
                }
                "select" | "remove" => {
                    let i = num(v, "index") as usize;
                    if i >= others.len() {
                        return Err("Нет профиля".into());
                    }
                    others.remove(i)
                }
                _ => return Err("Нет действия".into()),
            };
            if v["mode"] != "remove" {
                others.push(profile);
            }
            copy_keys(&mut next, &chosen, VPN);
            next["Others"] = json!(others);
            next["AutoOpen"] = json!(false);
        }
        "import" => {
            let Some(p) = rfd::FileDialog::new()
                .add_filter("Flux", &["json"])
                .pick_file()
            else {
                return Ok(());
            };
            if fs::metadata(&p).map_err(|e| e.to_string())?.len() > 16384 {
                return Err("Слишком большой файл".into());
            }
            let x: V = serde_json::from_slice(&fs::read(p).map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?;
            if x["Format"] != 1 {
                return Err("Нужен файл оформления Flux".into());
            }
            copy_keys(&mut next, &x, LOOK);
        }
        _ => return Err("Нет действия".into()),
    }
    save(&next)?;
    *c = next;
    Ok(())
}
fn ico() -> (Vec<u8>, u32, u32) {
    let mut r = png::Decoder::new(&include_bytes!("../assets/icon.png")[..])
        .read_info()
        .unwrap();
    let mut b = vec![0; r.output_buffer_size()];
    let i = r.next_frame(&mut b).unwrap();
    (b, i.width, i.height)
}
#[cfg(windows)]
fn round_window(win: &tao::window::Window, radius: u32) {
    use tao::platform::windows::WindowExtWindows;
    use windows_sys::Win32::Graphics::Gdi::{CreateRoundRectRgn, DeleteObject, SetWindowRgn};
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    // Never force a non-client recalculation while Windows is minimizing.
    if win.is_minimized() {
        return;
    }
    // Tao can restore caption styles when changing the window flags.
    unsafe {
        let hwnd = win.hwnd() as _;
        let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        let ex = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        if style & (WS_CAPTION | WS_THICKFRAME) != 0 || ex & WS_EX_WINDOWEDGE != 0 {
            SetWindowLongW(
                hwnd,
                GWL_STYLE,
                ((style & !(WS_CAPTION | WS_THICKFRAME)) | WS_POPUP) as i32,
            );
            SetWindowLongW(hwnd, GWL_EXSTYLE, (ex & !WS_EX_WINDOWEDGE) as i32);
            SetWindowPos(
                hwnd,
                std::ptr::null_mut(),
                0,
                0,
                0,
                0,
                SWP_NOZORDER | SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            );
        }
    }
    let size = win.outer_size();
    if size.width == 0 || size.height == 0 {
        return;
    }
    let diameter = (2.0 * radius as f64 * win.scale_factor()).round() as i32;
    unsafe {
        let region = CreateRoundRectRgn(
            0,
            0,
            size.width as i32 + 1,
            size.height as i32 + 1,
            diameter,
            diameter,
        );
        // Windows owns the region after a successful call.
        if !region.is_null() && SetWindowRgn(win.hwnd() as _, region, 1) == 0 {
            DeleteObject(region);
        }
    }
}
#[cfg(windows)]
fn fit_window(win: &tao::window::Window, compact: bool, height: u64) {
    use tao::platform::windows::WindowExtWindows;
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };
    if win.is_minimized() {
        return;
    }
    let scale = win.scale_factor();
    let mut info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    let ok = unsafe {
        GetMonitorInfoW(
            MonitorFromWindow(win.hwnd() as _, MONITOR_DEFAULTTONEAREST),
            &mut info,
        )
    };
    let area = info.rcWork;
    let available = if ok != 0 {
        ((area.bottom - area.top) as f64 / scale) - 20.
    } else {
        840.
    };
    let h = (height.clamp(250, 900) as f64).min(available.max(250.));
    let w = if compact { 540. } else { 592. };
    let size = LogicalSize::new(w, h).to_physical::<u32>(scale);
    if size != win.inner_size() {
        win.set_inner_size(size);
    }
    if ok != 0 {
        if let Ok(p) = win.outer_position() {
            let x =
                p.x.clamp(area.left, (area.right - size.width as i32).max(area.left));
            let y =
                p.y.clamp(area.top, (area.bottom - size.height as i32).max(area.top));
            if (x, y) != (p.x, p.y) {
                win.set_outer_position(tao::dpi::PhysicalPosition::new(x, y));
            }
        }
    }
}
fn main() {
    #[cfg(windows)]
    routing::helper();
    #[cfg(windows)]
    std::env::set_var("WEBVIEW2_DEFAULT_BACKGROUND_COLOR", "00000000");
    let preview = std::env::args().any(|a| a == "--preview");
    let mut c = if preview { defaults() } else { load() };
    // Each copy owns one isolated settings file and WebView profile.
    let _instance = if preview {
        None
    } else {
        let _ = fs::create_dir_all(root());
        let file = fs::File::create(root().join("running.lock")).expect("Local application folder");
        if file.try_lock().is_err() {
            rfd::MessageDialog::new()
                .set_title("Flux")
                .set_description("Панель уже открыта. Проверьте также значок в трее.")
                .show();
            return;
        }
        Some(file)
    };
    let event_loop = EventLoopBuilder::<Msg>::with_user_event().build();
    let tx = event_loop.create_proxy();
    let (pixels, w, h) = ico();
    let icon = tao::window::Icon::from_rgba(pixels.clone(), w, h).unwrap();
    let builder = WindowBuilder::new();
    #[cfg(windows)]
    let builder = {
        use tao::platform::windows::WindowBuilderExtWindows;
        builder.with_undecorated_shadow(false)
    };
    let win = builder
        .with_title(if preview { "Flux Preview" } else { "Flux" })
        .with_window_icon(Some(icon))
        .with_inner_size(LogicalSize::new(592., 584.))
        .with_min_inner_size(LogicalSize::new(520., 250.))
        .with_decorations(MAC)
        .with_transparent(!MAC)
        .with_resizable(false)
        .build(&event_loop)
        .unwrap();
    #[cfg(windows)]
    let mut radius = c["Radius"].as_u64().unwrap_or(34) as u32;
    #[cfg(windows)]
    round_window(&win, radius);
    let ipctx = tx.clone();
    let mut ctx = wry::WebContext::new(Some(root().join("WebView")));
    let builder = WebViewBuilder::new_with_web_context(&mut ctx)
        .with_custom_protocol("flux".into(), |_, req| {
            let (mime, b): (&str, &[u8]) = match req.uri().path() {
                "/tide.png" => ("image/png", include_bytes!("../assets/tide.png")),
                "/inter.ttf" => ("font/ttf", include_bytes!("../fonts/Inter-Regular.ttf")),
                "/bold.ttf" => ("font/ttf", include_bytes!("../fonts/Inter-SemiBold.ttf")),
                "/russo.ttf" => ("font/ttf", include_bytes!("../fonts/RussoOne-Regular.ttf")),
                "/style.css" => ("text/css", include_bytes!("../ui/style.css")),
                "/app.js" => ("text/javascript", include_bytes!("../ui/app.js")),
                _ => (
                    "text/html; charset=utf-8",
                    include_bytes!("../ui/index.html"),
                ),
            };
            wry::http::Response::builder()
                .header("Content-Type", mime)
                .header("Access-Control-Allow-Origin", "*")
                .body(b.to_vec().into())
                .unwrap()
        })
        .with_url("flux://localhost/index.html")
        .with_navigation_handler(|s| {
            matches!(
                s.as_str(),
                "flux://localhost/index.html"
                    | "http://flux.localhost/index.html"
                    | "https://flux.localhost/index.html"
                    | "about:blank"
            )
        })
        .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
        .with_ipc_handler(move |req| {
            if let Ok(v) = serde_json::from_str(req.body()) {
                let _ = ipctx.send_event(Msg::Input(v));
            }
        });
    #[cfg(windows)]
    let builder = builder.with_transparent(true);

    let web = builder.build(&win).unwrap();
    let tray_tx = tx.clone();
    tray_icon::TrayIconEvent::set_event_handler(Some(move |e| {
        if matches!(e, tray_icon::TrayIconEvent::Click { .. }) {
            let _ = tray_tx.send_event(Msg::Wake);
        }
    }));
    let mut tray = None;
    let mut widget: Option<(tao::window::Window, WebView)> = None;
    let mut mode = if flag(&c, "AutoMode") {
        "auto"
    } else {
        "normal"
    }
    .to_owned();
    let mut current = String::new();
    let mut last_seen = Instant::now();
    let mut next_ping = Instant::now();
    let mut busy = false;
    let mut scanning = false;
    let mut revision = 0u64;
    let mut ready = false;
    let mut force = false;
    let epoch = Arc::new(AtomicU64::new(0));
    let tick = tx.clone();
    thread::spawn(move || loop {
        if tick.send_event(Msg::Tick).is_err() {
            break;
        }
        thread::sleep(Duration::from_secs(2))
    });
    let launch = move |key: String, settings: V, sender: tao::event_loop::EventLoopProxy<Msg>| {
        if preview {
            return;
        }
        thread::spawn(move || {
            let message = match platform::start(&settings, &key) {
                Ok(()) if key == "connect" && num(&settings, "Kind") == 0 => {
                    "Прокси Happ доступен".to_owned()
                }
                Ok(()) => "Команда запуска отправлена".to_owned(),
                Err(e) => e,
            };
            let _ = sender.send_event(Msg::Report(note(&message)));
        });
    };
    let dispatch = move |event: Event<Msg>,
                         target: &tao::event_loop::EventLoopWindowTarget<Msg>,
                         flow: &mut ControlFlow| {
        let _guard = &_instance;
        *flow = ControlFlow::Wait;
        let mut refresh = false;
        match event {
            #[cfg(windows)]
            Event::WindowEvent {
                event:
                    WindowEvent::Resized(_)
                    | WindowEvent::ScaleFactorChanged { .. }
                    | WindowEvent::Focused(true),
                window_id,
                ..
            } if window_id == win.id() => round_window(&win, radius),
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                window_id,
                ..
            } => {
                if window_id == win.id() {
                    *flow = ControlFlow::Exit
                } else if let Some((a, _)) = &widget {
                    a.set_visible(false)
                }
            }
            Event::UserEvent(Msg::Wake) => {
                win.set_visible(true);
                win.set_minimized(false);
                win.set_focus();
                #[cfg(windows)]
                round_window(&win, radius);
            }
            Event::UserEvent(Msg::Input(v)) => match text(&v, "cmd") {
                #[cfg(windows)]
                "routing" if !preview => {
                    let settings = c.clone();
                    let sender = tx.clone();
                    let stop = flag(&v, "stop");
                    thread::spawn(move || {
                        let result = routing::apply(&settings, stop);
                        let message = match result {
                            Ok(()) if stop => "Перехват отключён".to_string(),
                            Ok(()) => {
                                "Правила применены. Перезапустите выбранные приложения.".to_string()
                            }
                            Err(e) => e,
                        };
                        let _ = sender
                            .send_event(Msg::Report(json!({"routeDone":true,"note":message})));
                        let _ = sender.send_event(Msg::Tick);
                    });
                }
                "init" => {
                    #[cfg(windows)]
                    if !preview && flag(&c, "TunnelAuto") && {
                        let r = routing::status(&c);
                        r["state"] == "off" && num(&r, "count") > 0
                    } {
                        let _ = tx.send_event(Msg::Input(json!({"cmd":"routing","stop":false})));
                    }
                    ready = true;
                    refresh = true;
                    if flag(&c, "AutoOpen") {
                        launch(
                            if num(&c, "Kind") == 0 {
                                "connect"
                            } else {
                                "open"
                            }
                            .into(),
                            c.clone(),
                            tx.clone(),
                        );
                    }
                    let _ = tx.send_event(Msg::Tick);
                }
                "close" => *flow = ControlFlow::Exit,
                "min" => {
                    if tray.is_some() {
                        win.set_visible(false)
                    } else {
                        #[cfg(windows)]
                        {
                            use tao::platform::windows::WindowExtWindows;
                            use windows_sys::Win32::UI::WindowsAndMessaging::{
                                ShowWindowAsync, SW_MINIMIZE,
                            };
                            unsafe {
                                ShowWindowAsync(win.hwnd() as _, SW_MINIMIZE);
                            }
                        }
                        #[cfg(not(windows))]
                        win.set_minimized(true)
                    }
                }
                "widgetDrag" => {
                    if let Some((a, _)) = &widget {
                        let _ = a.drag_window();
                    }
                }
                "drag" => {
                    let _ = win.drag_window();
                }
                "mode" => {
                    let m = text(&v, "key");
                    if matches!(m, "normal" | "auto" | "play") {
                        revision += 1;
                        mode = m.into();
                        let _ = tx.send_event(Msg::Tick);
                        refresh = true;
                    }
                }
                "run" => launch(text(&v, "key").to_owned(), c.clone(), tx.clone()),
                "measure" => {
                    force = true;
                    let _ = tx.send_event(Msg::Tick);
                }
                "export" => {
                    if let Some(p) = rfd::FileDialog::new()
                        .set_file_name("Flux-style.json")
                        .save_file()
                    {
                        if let Err(e) = fs::write(p, serde_json::to_vec_pretty(&skin(&c)).unwrap())
                        {
                            send(&web, note(&e.to_string()))
                        }
                    }
                }
                #[cfg(windows)]
                "radius" => {
                    if let Some(r @ 14..=56) = v["value"].as_u64() {
                        if radius != r as u32 {
                            radius = r as u32;
                            round_window(&win, radius);
                        }
                    }
                }
                "size" => {
                    let small = flag(&v, "small");
                    let height = v["height"].as_u64().unwrap_or(584);
                    #[cfg(windows)]
                    fit_window(&win, small, height);
                    #[cfg(not(windows))]
                    win.set_inner_size(LogicalSize::new(
                        if small { 540. } else { 592. },
                        height.clamp(250, 840) as f64,
                    ));
                }
                "widget" => {
                    if let Some((_, w)) = &widget {
                        send(w, json!({"label":v["label"]}))
                    }
                }
                _ if !preview => {
                    let old = c.clone();
                    match change(&mut c, &v) {
                        Ok(()) => {
                            refresh = true;
                            revision += 1;
                            if [
                                "AutoPing", "Target", "IP", "Samples", "Timeout", "TickRate",
                                "Mask", "Rules",
                            ]
                            .iter()
                            .any(|k| c[*k] != old[*k])
                            {
                                epoch.fetch_add(1, Ordering::Relaxed);
                                next_ping = Instant::now();
                                force = false;
                            }
                            send(&web, json!({"saved":true}));
                            let _ = tx.send_event(Msg::Tick);
                        }
                        Err(e) => send(&web, json!({"failure":e})),
                    }
                }
                _ => {}
            },
            Event::UserEvent(Msg::Report(v)) => send(&web, v),
            Event::UserEvent(Msg::Tick) if ready && !preview => {
                if !scanning {
                    scanning = true;
                    let p = tx.clone();
                    let cfg = c.clone();
                    let auto = mode == "auto";
                    let version = revision;
                    thread::spawn(move || {
                        let mut report = platform::status(&cfg, auto);
                        #[cfg(windows)]
                        {
                            report["routing"] = routing::status(&cfg);
                        }
                        let _ = p.send_event(Msg::Status(version, report));
                    });
                }
                if !busy
                    && (force
                        || (flag(&c, "AutoPing")
                            && num(&c, "Mask") & 4 != 0
                            && Instant::now() >= next_ping))
                {
                    busy = true;
                    force = false;
                    let cfg = c.clone();
                    let p = tx.clone();
                    let e = epoch.clone();
                    let n = e.load(Ordering::Relaxed);
                    thread::spawn(move || {
                        let res = platform::sample(&cfg, || e.load(Ordering::Relaxed) == n);
                        let _ = p.send_event(Msg::Ping(n, res));
                    });
                }
            }
            Event::UserEvent(Msg::Status(version, mut v)) => {
                scanning = false;
                if version != revision {
                    let _ = tx.send_event(Msg::Tick);
                    return;
                }
                let game = text(&v, "game");
                let mut next = match mode.as_str() {
                    "play" => "*",
                    "auto" => game,
                    _ => "",
                }
                .to_owned();
                if !next.is_empty() {
                    last_seen = Instant::now()
                } else if mode == "auto"
                    && current != "*"
                    && last_seen.elapsed() < Duration::from_secs(num(&c, "Delay"))
                {
                    next = current.clone()
                }
                if next != current {
                    current = next;
                    refresh = true;
                    next_ping = Instant::now();
                    if !current.is_empty() {
                        let rule = &c["Rules"][&current];
                        for (k, a) in [
                            ("ZapGame", "zap"),
                            ("BrowserGame", "browser"),
                            ("ChatGame", "chat"),
                        ] {
                            if rule[k].as_bool().unwrap_or(flag(&c, k))
                                && !(a == "zap" && flag(&v, "zap"))
                            {
                                launch(a.into(), c.clone(), tx.clone())
                            }
                        }
                    }
                }
                v["active"] = json!(current);
                send(&web, json!({"status":v}));
            }
            Event::UserEvent(Msg::Ping(n, r)) => {
                busy = false;
                if epoch.load(Ordering::Relaxed) == n {
                    let rate = c["Rules"][&current]["TickRate"]
                        .as_u64()
                        .unwrap_or(num(&c, "TickRate"))
                        .clamp(5, 300);
                    next_ping = Instant::now() + Duration::from_secs(rate);
                    send(
                        &web,
                        match r {
                            Ok(x) => json!({"ping":x}),
                            Err(e) => note(&e),
                        },
                    );
                }
            }
            _ => {}
        }
        if refresh {
            if win.is_always_on_top() != flag(&c, "Pinned") {
                win.set_always_on_top(flag(&c, "Pinned"));
            }
            #[cfg(windows)]
            round_window(&win, radius);
            if flag(&c, "Tray") && tray.is_none() {
                tray = tray_icon::TrayIconBuilder::new()
                    .with_tooltip("Flux · открыть")
                    .with_icon(tray_icon::Icon::from_rgba(pixels.clone(), w, h).unwrap())
                    .build()
                    .ok();
            } else if !flag(&c, "Tray") {
                tray = None;
            }
            let show = flag(&c, "Widget")
                || (!current.is_empty()
                    && c["Rules"][&current]["GameWidget"]
                        .as_bool()
                        .unwrap_or(flag(&c, "GameWidget")));
            if show && widget.is_none() {
                if let Ok(a) = WindowBuilder::new()
                    .with_title("Flux · Ping")
                    .with_inner_size(LogicalSize::new(270., 46.))
                    .with_resizable(false)
                    .with_always_on_top(true)
                    .with_decorations(false)
                    .build(target)
                {
                    let handle = tx.clone();
                    if let Ok(b) = WebViewBuilder::new()
                        .with_html(include_str!("../ui/widget.html"))
                        .with_ipc_handler(move |_| {
                            let _ = handle.send_event(Msg::Input(json!({"cmd":"widgetDrag"})));
                        })
                        .build(&a)
                    {
                        widget = Some((a, b));
                    }
                }
            }
            if let Some((a, _)) = &widget {
                a.set_visible(show);
            }
            send(
                &web,
                json!({"config":c,"mode":mode,"mac":MAC,"preview":preview,"wallpaper":wallpaper(&c)}),
            );
        }
    };
    event_loop.run(dispatch);
}
