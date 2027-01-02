#![recursion_limit = "512"]
#![cfg_attr(windows, windows_subsystem = "windows")]
mod config;
#[cfg(windows)]
mod diagnostics;
#[cfg(windows)]
mod happ;
mod i18n;
mod platform;
#[cfg(windows)]
mod routing;
#[cfg(windows)]
mod split;
#[cfg(windows)]
mod tray;
#[cfg(windows)]
mod zapret;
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
    #[cfg(windows)]
    Probe(u64, V),
    Ping(u64, Res<V>),
    Wake,
    #[cfg(windows)]
    Tray(String),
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
                d.set_title(crate::i18n::t(
                    "native.choose_a_trusted_zapret_executable_or",
                ))
            } else {
                #[cfg(windows)]
                let d = if let Some(dir) = zapret::inspect(&load())["folder"].as_str() {
                    d.set_directory(dir)
                } else {
                    d
                };
                d.add_filter("Zapret", &["bat", "cmd"])
            }
        }
        "Browser" | "Happ" | "Chat" | "Tunnel" => {
            if MAC {
                d.add_filter(crate::i18n::t("native.application"), &["app"])
            } else {
                d.add_filter(crate::i18n::t("native.application"), &["exe"])
            }
        }
        "Wallpaper" => d.add_filter(crate::i18n::t("native.image"), &["jpg", "jpeg", "png"]),
        _ => return Err(crate::i18n::t("native.check_the_file_type").into()),
    };
    let Some(path) = d.pick_file() else {
        return Ok(None);
    };
    #[cfg(windows)]
    if !matches!(path.components().next(),Some(std::path::Component::Prefix(p)) if matches!(p.kind(),std::path::Prefix::Disk(_)|std::path::Prefix::VerbatimDisk(_)))
    {
        return Err(crate::i18n::t("native.select_a_local_file").into());
    }
    if k == "Tunnel"
        && (!path.is_file()
            || !path
                .extension()
                .is_some_and(|x| x.eq_ignore_ascii_case("exe")))
    {
        return Err(crate::i18n::t("native.select_a_local_exe_file").into());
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
            return Err(crate::i18n::t("native.select_a_profile_file").into());
        }
        let ans = rfd::MessageDialog::new()
            .set_title(crate::i18n::t("native.trusted_zapret_profile"))
            .set_description(
                crate::i18n::t("native.allow_this_file_to_run_check")
                    .replace("{}", &path.display().to_string()),
            )
            .set_buttons(rfd::MessageButtons::YesNo)
            .show();
        if ans != rfd::MessageDialogResult::Yes {
            return Ok(None);
        }
    }
    Ok(Some(path.to_string_lossy().into_owned()))
}
// Only accept executable paths that came from the native picker in this edit.
#[derive(Default)]
struct Selection {
    key: String,
    path: String,
    fingerprint: String,
}
fn update_preferences(c: &V, v: &V, selected: &Selection) -> Res<V> {
    let mut next = c.clone();
    if flag(v, "createProfile") {
        let mut old = json!({});
        copy_keys(&mut old, c, VPN);
        next["Others"]
            .as_array_mut()
            .ok_or(crate::i18n::t("native.list_unavailable"))?
            .push(old);
        next["Happ"] = json!("");
        next["AutoOpen"] = json!(false);
    }
    for (k, val) in v["patch"]
        .as_object()
        .ok_or(crate::i18n::t("native.missing_settings"))?
    {
        if matches!(
            k.as_str(),
            "Happ" | "Browser" | "Chat" | "Profile" | "Wallpaper"
        ) {
            let path = val
                .as_str()
                .ok_or(crate::i18n::t("native.select_a_local_file"))?;
            if !path.is_empty() && (selected.key != *k || path != selected.path) {
                return Err(crate::i18n::t("native.use_the_file_picker_to_select").into());
            }
            if k == "Profile" {
                next["Fingerprint"] = json!(if path.is_empty() {
                    ""
                } else {
                    &selected.fingerprint
                });
            }
        } else if next.get(k).is_none()
            || matches!(k.as_str(), "Tunnels" | "Fingerprint" | "Others")
        {
            return Err(crate::i18n::t("native.use_the_file_picker_to_select").into());
        }
        next[k] = val.clone();
    }
    validate(&next)?;
    Ok(next)
}
fn change(c: &mut V, v: &V, selected: &Selection) -> Res<()> {
    let mut next = c.clone();
    match text(v, "cmd") {
        "save" => next = update_preferences(c, v, selected)?,
        "addTunnel" => {
            if MAC {
                return Err(crate::i18n::t("native.windows_only").into());
            }
            if selected.key != "Tunnel" || selected.path != text(v, "path") {
                return Err(crate::i18n::t("native.select_a_local_exe_file").into());
            }
            let p = &selected.path;
            let list = next["Tunnels"]
                .as_array_mut()
                .ok_or(crate::i18n::t("native.list_unavailable"))?;
            if list
                .iter()
                .any(|t| text(t, "path").to_lowercase() == p.to_lowercase())
            {
                return Err(crate::i18n::t("native.app_already_added").into());
            }
            list.push(json!({"path":p,"name":text(v,"name").trim(),"mode":v["mode"]}));
        }
        "editTunnel" | "removeTunnel" => {
            let list = next["Tunnels"]
                .as_array_mut()
                .ok_or(crate::i18n::t("native.list_unavailable"))?;
            let i = v["index"]
                .as_u64()
                .ok_or(crate::i18n::t("native.missing_index"))? as usize;
            let item = list
                .get_mut(i)
                .ok_or(crate::i18n::t("native.app_not_found"))?;
            if text(item, "path") != text(v, "path") {
                return Err(crate::i18n::t("native.the_list_has_changed").into());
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
                return Err(crate::i18n::t("native.select_the_apps_section").into());
            }
            let Some(p) = pick(key)? else { return Ok(()) };
            if key == "Profile" {
                next["Fingerprint"] = json!(hash(&p)?);
            }
            next[key] = json!(p);
            if key == "Wallpaper" && wallpaper(&next).is_empty() {
                return Err(crate::i18n::t("native.choose_a_png_or_jpeg_up").into());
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
                "select" | "remove" => {
                    let i = num(v, "index") as usize;
                    if i >= others.len() {
                        return Err(crate::i18n::t("native.profile_not_found").into());
                    }
                    others.remove(i)
                }
                _ => return Err(crate::i18n::t("native.missing_action").into()),
            };
            if v["mode"] != "remove" {
                others.push(profile);
            }
            copy_keys(&mut next, &chosen, VPN);
            next["Others"] = json!(others);
            next["AutoOpen"] = json!(num(&chosen, "Kind") != 0 && flag(&chosen, "AutoOpen"));
        }
        "import" => {
            let Some(p) = rfd::FileDialog::new()
                .add_filter("Flux", &["json"])
                .pick_file()
            else {
                return Ok(());
            };
            if fs::metadata(&p).map_err(crate::i18n::io)?.len() > 16384 {
                return Err(crate::i18n::t("native.file_too_large").into());
            }
            let x: V = serde_json::from_slice(&fs::read(p).map_err(crate::i18n::io)?)
                .map_err(|_| crate::i18n::t("native.invalid_json"))?;
            if x["Format"] != 1 {
                return Err(crate::i18n::t("native.choose_a_flux_appearance_file").into());
            }
            copy_keys(&mut next, &x, LOOK);
        }
        _ => return Err(crate::i18n::t("native.missing_action").into()),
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
    // A GDI region has binary coverage. Keep it outside the WebView's
    // antialiased corners, only trimming the transparent hit-test area.
    let diameter = (2.0 * radius.saturating_sub(7) as f64 * win.scale_factor()).round() as i32;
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
    i18n::select(num(&c, "Language"));
    // Each copy owns one isolated settings file and WebView profile.
    let _instance = if preview {
        None
    } else {
        let _ = fs::create_dir_all(root());
        let file = fs::File::create(root().join("running.lock")).expect("Local application folder");
        if file.try_lock().is_err() {
            rfd::MessageDialog::new()
                .set_title("Flux")
                .set_description(crate::i18n::t("native.flux_is_already_open_check_the"))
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
        if matches!(
            e,
            tray_icon::TrayIconEvent::Click {
                button: tray_icon::MouseButton::Left,
                button_state: tray_icon::MouseButtonState::Up,
                ..
            }
        ) {
            let _ = tray_tx.send_event(Msg::Wake);
        }
    }));
    #[cfg(windows)]
    {
        let messages = tx.clone();
        tray_icon::menu::MenuEvent::set_event_handler(Some(
            move |event: tray_icon::menu::MenuEvent| {
                let _ = messages.send_event(Msg::Tray(event.id().0.clone()));
            },
        ));
    }
    let mut tray: Option<tray_icon::TrayIcon> = None;
    #[cfg(windows)]
    let (mut menu_actions, mut tray_status, mut pending, mut zap_state, mut check_after_download) = (
        tray::Actions::default(),
        V::Null,
        String::new(),
        String::new(),
        false,
    );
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
    let mut selected = Selection::default();
    let appearance_defaults = skin(&defaults());
    let mut ready = false;
    #[cfg(windows)]
    let mut recovery = happ::Recovery::default();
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
            let result = platform::start(&settings, &key);
            let failed = result.is_err();
            let message = match result {
                Ok(()) if key == "connect" && num(&settings, "Kind") == 0 => {
                    crate::i18n::t("native.happ_proxy_available").to_owned()
                }
                Ok(()) if key == "disconnect" => {
                    crate::i18n::t("native.happ_disconnected").to_owned()
                }
                Ok(()) => crate::i18n::t("native.launch_request_sent").to_owned(),
                Err(e) => e,
            };
            let _ = sender.send_event(Msg::Report(
                json!({"note":message,"failed":failed,"finished":key}),
            ));
            let _ = sender.send_event(Msg::Tick);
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
                    event @ (WindowEvent::Resized(_)
                    | WindowEvent::ScaleFactorChanged { .. }
                    | WindowEvent::Focused(true)),
                window_id,
                ..
            } if window_id == win.id() => {
                round_window(&win, radius);
                if check_after_download && matches!(event, WindowEvent::Focused(true)) {
                    check_after_download = false;
                    let _ = tx.send_event(Msg::Input(json!({"cmd":"zapProbe"})));
                }
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                window_id,
                ..
            } => {
                if window_id == win.id() {
                    if ready {
                        send(&web, json!({"requestClose":true}))
                    } else {
                        *flow = ControlFlow::Exit
                    }
                } else if let Some((a, _)) = &widget {
                    a.set_visible(false)
                }
            }
            #[cfg(windows)]
            Event::UserEvent(Msg::Tray(id))
                if tray.is_some() && menu_actions.accepts(&id) && !preview =>
            {
                match id.as_str() {
                    "show" => {
                        let _ = tx.send_event(Msg::Wake);
                    }
                    "quit" => send(&web, json!({"requestClose":true,"trayQuit":true})),
                    "vpnSettings" | "zapSettings" => {
                        let _ = tx.send_event(Msg::Wake);
                        send(
                            &web,
                            json!({"trayPage":if id=="vpnSettings"{"vpn"}else{"zap"}}),
                        );
                    }
                    _ if pending.is_empty() => {
                        let _ = tx
                            .send_event(Msg::Input(json!({"cmd":"run","key":id,"fromTray":true})));
                    }
                    _ => {}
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
                "processes" if !preview => {
                    let mut names = platform::processes();
                    names.sort();
                    names.dedup();
                    send(&web, json!({"processes":names}))
                }
                "stage" if !preview => {
                    let key = text(&v, "key");
                    let result = pick(if matches!(key, "Game" | "Direct") {
                        "Tunnel"
                    } else {
                        key
                    })
                    .and_then(|path| {
                        if let Some(path) = path {
                            if key == "Wallpaper"
                                && wallpaper(&json!({"Wallpaper":path})).is_empty()
                            {
                                return Err(crate::i18n::t("native.choose_a_png_or_jpeg_up").into());
                            }
                            let fingerprint = if key == "Profile" {
                                hash(&path)?
                            } else {
                                String::new()
                            };
                            selected = Selection {
                                key: key.to_owned(),
                                path,
                                fingerprint,
                            };
                            send(&web, json!({"picked":key,"path":selected.path}));
                        }
                        Ok(())
                    });
                    if let Err(e) = result {
                        send(&web, json!({"failure":e}))
                    }
                }
                "discard" => selected = Selection::default(),
                #[cfg(windows)]
                "probe" if !preview => {
                    let p = tx.clone();
                    let cfg = c.clone();
                    let version = revision;
                    thread::spawn(move || {
                        let _ = p.send_event(Msg::Probe(
                            version,
                            json!({"probe":diagnostics::probe(),"routing":routing::status(&cfg)}),
                        ));
                    });
                }
                #[cfg(windows)]
                "zapProbe" if !preview => {
                    let cfg = c.clone();
                    let p = tx.clone();
                    let version = revision;
                    thread::spawn(move || {
                        let _ = p.send_event(Msg::Probe(
                            version,
                            json!({"zapCheck":zapret::inspect(&cfg)}),
                        ));
                    });
                }
                #[cfg(windows)]
                "download" | "zapDownload" if !preview => {
                    use windows_sys::Win32::UI::{
                        Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL,
                    };
                    let zap = text(&v, "cmd") == "zapDownload";
                    if zap {
                        check_after_download = true
                    }
                    let url: Vec<_> = (if zap {
                        "https://github.com/Flowseal/zapret-discord-youtube/releases/latest"
                    } else {
                        "https://github.com/wiresock/proxifyre/releases"
                    })
                    .encode_utf16()
                    .chain([0])
                    .collect();
                    if unsafe {
                        ShellExecuteW(
                            std::ptr::null_mut(),
                            std::ptr::null(),
                            url.as_ptr(),
                            std::ptr::null(),
                            std::ptr::null(),
                            SW_SHOWNORMAL,
                        )
                    } as isize
                        <= 32
                    {
                        send(
                            &web,
                            note(crate::i18n::t(if zap {
                                "zap.linkError"
                            } else {
                                "native.couldn_t_open_the_proxifyre_releases"
                            })),
                        );
                    }
                }
                #[cfg(windows)]
                "routing" if !preview => {
                    let settings = c.clone();
                    let sender = tx.clone();
                    let stop = flag(&v, "stop");
                    thread::spawn(move || {
                        let result = routing::apply(&settings, stop);
                        let failed = result.is_err();
                        let message = match result {
                            Ok(()) if stop => {
                                crate::i18n::t("native.traffic_interception_stopped").to_string()
                            }
                            Ok(()) => {
                                crate::i18n::t("native.rules_applied_restart_the_selected_apps")
                                    .to_string()
                            }
                            Err(e) => e,
                        };
                        let _ = sender.send_event(Msg::Report(
                            json!({"routeDone":true,"failed":failed,"note":message}),
                        ));
                        let _ = sender.send_event(Msg::Tick);
                    });
                }
                "init" => {
                    #[cfg(windows)]
                    if !preview && num(&c, "Kind") != 0 && flag(&c, "TunnelAuto") && {
                        let r = routing::status(&c);
                        r["state"] == "off" && num(&r, "count") > 0
                    } {
                        let _ = tx.send_event(Msg::Input(json!({"cmd":"routing","stop":false})));
                    }
                    #[cfg(windows)]
                    if !preview {
                        let _ = tx.send_event(Msg::Input(json!({"cmd":"probe"})));
                        let _ = tx.send_event(Msg::Input(json!({"cmd":"zapProbe"})));
                    }
                    ready = true;
                    refresh = true;
                    if num(&c, "Kind") != 0 && flag(&c, "AutoOpen") {
                        launch("open".into(), c.clone(), tx.clone());
                    }
                    let _ = tx.send_event(Msg::Tick);
                }
                "reveal" => {
                    let _ = tx.send_event(Msg::Wake);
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
                #[cfg(windows)]
                "splitExport" if !preview && num(&c, "Kind") == 0 => {
                    let result = split::directives(&c).and_then(|body| {
                        if let Some(p) = rfd::FileDialog::new()
                            .set_file_name("Flux-Happ.txt")
                            .add_filter("Happ", &["txt"])
                            .save_file()
                        {
                            fs::write(p, body).map_err(crate::i18n::io)?;
                            send(&web, note(i18n::t("split.exportDone")));
                        }
                        Ok(())
                    });
                    if let Err(e) = result {
                        send(&web, json!({"failure":e}))
                    }
                }
                #[cfg(windows)]
                "splitApply" if !preview && num(&c, "Kind") == 0 => {
                    let undo = flag(&v, "undo");
                    let title = if undo {
                        "split.undoConfirm"
                    } else {
                        "split.confirm"
                    };
                    if rfd::MessageDialog::new()
                        .set_title("Flux · Happ")
                        .set_description(i18n::t(title))
                        .set_buttons(rfd::MessageButtons::YesNo)
                        .show()
                        == rfd::MessageDialogResult::Yes
                    {
                        match split::apply(&c, undo) {
                            Ok(()) => send(&web, note(i18n::t("split.done"))),
                            Err(e) => send(&web, json!({"failure":e})),
                        }
                    }
                    let _ = tx.send_event(Msg::Input(json!({"cmd":"inspect"})));
                }
                #[cfg(windows)]
                "inspect" if !preview => {
                    let settings = c.clone();
                    let p = tx.clone();
                    let version = revision;
                    thread::spawn(move || {
                        let _ = p.send_event(Msg::Probe(
                            version,
                            json!({"inspect":happ::inspect(&settings)}),
                        ));
                    });
                }
                "run" => {
                    #[cfg(windows)]
                    if flag(&v, "fromTray") && !menu_actions.accepts(text(&v, "key")) {
                        return;
                    }
                    #[cfg(windows)]
                    if matches!(text(&v, "key"), "connect" | "disconnect") {
                        recovery.disarm();
                    }
                    #[cfg(windows)]
                    if matches!(
                        text(&v, "key"),
                        "connect" | "disconnect" | "zap" | "stopZap" | "open"
                    ) {
                        if !pending.is_empty() {
                            send(
                                &web,
                                json!({"finished":v["key"],"failed":true,"note":i18n::t("native.a_switch_is_already_in_progress")}),
                            );
                            return;
                        }
                        pending = text(&v, "key").to_string()
                    }
                    launch(text(&v, "key").to_owned(), c.clone(), tx.clone())
                }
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
                            send(&web, note(&crate::i18n::io(e)))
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
                    match change(&mut c, &v, &selected) {
                        Ok(()) => {
                            selected = Selection::default();
                            i18n::select(num(&c, "Language"));
                            refresh = true;
                            revision += 1;
                            #[cfg(windows)]
                            if VPN.iter().any(|k| c[*k] != old[*k])
                                || c["ReconnectHapp"] != old["ReconnectHapp"]
                            {
                                recovery.disarm()
                            }
                            if [
                                "AutoPing", "TcpPing", "Target", "IP", "Samples", "Timeout",
                                "TickRate", "Mask", "Rules",
                            ]
                            .iter()
                            .any(|k| c[*k] != old[*k])
                            {
                                epoch.fetch_add(1, Ordering::Relaxed);
                                next_ping = Instant::now();
                                force = false;
                            }
                            #[cfg(windows)]
                            {
                                if c["Profile"] != old["Profile"]
                                    || c["Fingerprint"] != old["Fingerprint"]
                                {
                                    zap_state.clear();
                                    let _ = tx.send_event(Msg::Input(json!({"cmd":"zapProbe"})));
                                }
                                if VPN.iter().any(|k| c[*k] != old[*k]) {
                                    tray_status = V::Null;
                                }
                            }
                            send(&web, json!({"saved":true}));
                            let _ = tx.send_event(Msg::Tick);
                        }
                        Err(e) => send(&web, json!({"failure":e})),
                    }
                }
                _ => {}
            },
            #[cfg(windows)]
            Event::UserEvent(Msg::Probe(version, v)) => {
                if version == revision {
                    if v.get("zapCheck").is_some() {
                        zap_state = text(&v["zapCheck"], "state").to_owned()
                    }
                    send(&web, v)
                } else {
                    let cmd = if v.get("zapCheck").is_some() {
                        "zapProbe"
                    } else if v.get("inspect").is_some() {
                        "inspect"
                    } else {
                        "probe"
                    };
                    let _ = tx.send_event(Msg::Input(json!({"cmd":cmd})));
                }
            }
            Event::UserEvent(Msg::Report(v)) => {
                #[cfg(windows)]
                if !pending.is_empty() && pending == text(&v, "finished") {
                    pending.clear();
                    tray_status = V::Null;
                    if flag(&v, "failed") && !win.is_visible() {
                        let _ = tx.send_event(Msg::Wake);
                    }
                }
                #[cfg(windows)]
                if text(&v, "finished") == "connect"
                    && !flag(&v, "failed")
                    && flag(&c, "ReconnectHapp")
                    && num(&c, "Kind") == 0
                {
                    recovery.connected(Instant::now());
                }
                send(&web, v)
            }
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
                            if num(&cfg, "Kind") == 0 {
                                report["happ"] = happ::overview()
                            }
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
                #[cfg(windows)]
                {
                    if !flag(&v, "clientRunning") {
                        recovery.disarm()
                    }
                    let live = flag(&v, if flag(&c, "UseHttp") { "http" } else { "socks" });
                    tray_status = v.clone();
                    if pending.is_empty() && recovery.retry(Instant::now(), live) {
                        pending = "connect".into();
                        launch("connect".into(), c.clone(), tx.clone());
                        send(&web, note(crate::i18n::t("split.retrying")));
                    }
                    v["watching"] = json!(recovery.armed());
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
        #[cfg(windows)]
        if let Some(icon) = &tray {
            if tray_status.is_object() {
                tray_status["zapInstall"] = json!(zap_state)
            }
            let actions = tray::Actions::from_status(&c, &tray_status, &pending);
            if actions != menu_actions {
                if let Ok(menu) = actions.menu() {
                    icon.set_menu(Some(Box::new(menu)));
                    menu_actions = actions;
                }
            }
        }
        if refresh {
            if win.is_always_on_top() != flag(&c, "Pinned") {
                win.set_always_on_top(flag(&c, "Pinned"));
            }
            #[cfg(windows)]
            round_window(&win, radius);
            if !preview && flag(&c, "Tray") && tray.is_none() {
                let builder = tray_icon::TrayIconBuilder::new().with_menu_on_left_click(false);
                #[cfg(windows)]
                let builder = {
                    menu_actions = tray::Actions::from_status(&c, &tray_status, &pending);
                    match menu_actions.menu() {
                        Ok(m) => builder.with_menu(Box::new(m)),
                        Err(_) => builder,
                    }
                };
                tray = builder
                    .with_tooltip(crate::i18n::t("native.flux_open"))
                    .with_icon(tray_icon::Icon::from_rgba(pixels.clone(), w, h).unwrap())
                    .build()
                    .ok();
            } else if !flag(&c, "Tray") {
                tray = None;
            }
            if let Some(icon) = &tray {
                let _ = icon.set_tooltip(Some(crate::i18n::t("native.flux_open")));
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
            // Translate legacy defaults for display only. Preserve saved button labels.
            let mut display = c.clone();
            #[cfg(windows)]
            let blocked = routing::BLOCK;
            #[cfg(not(windows))]
            let blocked = "";
            for key in ["ChatButton", "BrowserButton"] {
                if i18n::default_button(text(&display, key)) {
                    display[key] = json!("")
                }
            }
            send(
                &web,
                json!({"locale":i18n::language(),"strings":i18n::messages(),"languages":i18n::names(),"config":display,"blocked":blocked,"lookDefaults":appearance_defaults,"hasClient":std::path::Path::new(text(&c,"Happ")).exists(),"mode":mode,"mac":MAC,"preview":preview,"wallpaper":wallpaper(&c)}),
            );
        }
    };
    event_loop.run(dispatch);
}

#[cfg(test)]
mod preferences_tests {
    use super::*;
    #[test]
    fn protected_paths_require_a_native_selection() {
        let original = defaults();
        for key in [
            "Happ",
            "Browser",
            "Chat",
            "Profile",
            "Wallpaper",
            "Others",
            "Tunnels",
            "Fingerprint",
        ] {
            let msg = json!({"patch":{(key):"untrusted"}});
            assert!(update_preferences(&original, &msg, &Selection::default()).is_err());
        }
    }
    #[test]
    fn create_profile_keeps_the_old_profile_and_same_client() {
        let mut original = defaults();
        original["Happ"] = json!("client.exe");
        original["Kind"] = json!(1);
        original["AutoOpen"] = json!(true);
        let selected = Selection {
            key: "Happ".into(),
            path: "client.exe".into(),
            ..Default::default()
        };
        let msg = json!({"createProfile":true,"patch":{"Name":"Work","Happ":"client.exe","HttpPort":8081}});
        let next = update_preferences(&original, &msg, &selected).unwrap();
        assert_eq!(next["Happ"], original["Happ"]);
        assert_eq!(next["Others"][0]["AutoOpen"], true);
        assert_eq!(next["AutoOpen"], false);
        assert_eq!(next["Others"][0]["Name"], original["Name"]);
        assert_eq!(next["Others"][0]["HttpPort"], original["HttpPort"]);
        assert_eq!(next["HttpPort"], 8081);
        assert_eq!(next["Games"], original["Games"]);
    }
    #[test]
    fn replace_profile_fingerprint() {
        let mut original = defaults();
        original["Profile"] = json!("sample.bat");
        original["Fingerprint"] = json!("previous");
        let selected = Selection {
            key: "Profile".into(),
            path: "sample.bat".into(),
            fingerprint: "new".into(),
        };
        let next = update_preferences(
            &original,
            &json!({"patch":{"Profile":"sample.bat"}}),
            &selected,
        )
        .unwrap();
        assert_eq!(next["Fingerprint"], "new");
        assert_eq!(original["Fingerprint"], "previous");
    }
}
