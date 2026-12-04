//! Kima desktop shell.
//!
//! The app is a single-site desktop shell: the address is entered by the user
//! on the first launch and stored in `settings.json`. It is never hardcoded.
//!
//! Two windows are created once, on the main thread, at startup:
//!
//! * `main` - hosts two webviews side by side:
//!   * `titlebar` - local, 36px tall page with the brand, the drag region and
//!     the window buttons (minimize to tray / maximize / quit);
//!   * `app` - the configured site loaded as a top level document. It is *not*
//!     wrapped in an iframe, so cookies, `window.open`, media playback and
//!     every other feature behave exactly like in a browser.
//! * `setup` - local page used on the first launch and for "change address".
//!
//! Creating webviews from an IPC command or a menu handler deadlocks WebView2
//! on Windows, so both windows are built up front and the commands only
//! navigate/hide/show them.
//!
//! The site webview is a plain web origin: it gets no Tauri IPC access at all
//! (see `capabilities/`), all native work happens in this file.

use std::{
    fs,
    path::PathBuf,
    sync::{Arc, Mutex},
};

use serde::{Deserialize, Serialize};
use tauri::{
    AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, PhysicalPosition, PhysicalSize,
    Position, Rect, Runtime, Size, State, Url, Webview, WebviewUrl, WebviewWindowBuilder,
    WindowEvent,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    utils::config::BackgroundThrottlingPolicy,
    webview::{Color, NewWindowResponse, WebviewBuilder},
};

/// Height of the custom titlebar, in logical pixels.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
const TITLEBAR_HEIGHT: f64 = 36.0;
const WINDOW_WIDTH: f64 = 1280.0;
const WINDOW_HEIGHT: f64 = 800.0;
const MIN_WINDOW_WIDTH: f64 = 900.0;
const MIN_WINDOW_HEIGHT: f64 = 600.0;
const SETUP_WIDTH: f64 = 560.0;
const SETUP_HEIGHT: f64 = 440.0;
/// Background colour of the window/titlebar (`#090a0c`), avoids a white flash.
const CHROME_COLOR: Color = Color(9, 10, 12, 255);

/// WebView2 flags shared by both webviews.
///
/// `--disable-features=...` repeats the wry defaults: setting the arguments
/// explicitly replaces them. The rest keeps a music app usable: audio keeps
/// playing (and timers keep running) while the window sits in the tray, and a
/// track is allowed to start without an extra click.
const BROWSER_ARGS: &str = concat!(
    "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection ",
    "--autoplay-policy=no-user-gesture-required ",
    "--disable-background-timer-throttling ",
    "--disable-renderer-backgrounding ",
    "--disable-backgrounding-occluded-windows"
);

/// Site address shared by the window code and the settings commands.
type SharedBase = Arc<Mutex<Option<Url>>>;

#[derive(Debug, Default, Serialize, Deserialize)]
struct Settings {
    #[serde(default)]
    url: Option<String>,
}

fn settings_file<R: Runtime>(app: &AppHandle<R>) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_config_dir()
        .map_err(|error| error.to_string())?;
    Ok(dir.join("settings.json"))
}

fn load_url<R: Runtime>(app: &AppHandle<R>) -> Option<Url> {
    let path = settings_file(app).ok()?;
    let raw = fs::read_to_string(path).ok()?;
    // Tolerate a BOM: the file may be edited by hand.
    let raw = raw.trim_start_matches('\u{feff}');
    let settings: Settings = serde_json::from_str(raw).ok()?;
    let url = Url::parse(&settings.url?).ok()?;
    matches!(url.scheme(), "http" | "https").then_some(url)
}

fn save_url<R: Runtime>(app: &AppHandle<R>, url: &Url) -> Result<(), String> {
    let path = settings_file(app)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let payload = Settings {
        url: Some(url.to_string()),
    };
    let json = serde_json::to_string_pretty(&payload).map_err(|error| error.to_string())?;
    fs::write(path, json).map_err(|error| error.to_string())
}

/// Accepts `example.com`, `example.com/app` or a full URL and returns an
/// absolute http(s) URL.
fn normalize_url(input: &str) -> Result<Url, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("Укажите адрес сайта".into());
    }
    let candidate = if trimmed.contains("://") {
        trimmed.to_string()
    } else {
        format!("https://{trimmed}")
    };
    let url = Url::parse(&candidate).map_err(|_| "Не похоже на адрес сайта".to_string())?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err("Поддерживаются только адреса http:// и https://".into());
    }
    if url.host_str().map(str::is_empty).unwrap_or(true) {
        return Err("Не похоже на адрес сайта".into());
    }
    Ok(url)
}

/// Last two labels of a host (`kima.example.com` -> `example.com`), IPs and
/// single label hosts are returned untouched.
fn registrable_domain(host: &str) -> &str {
    if host.parse::<std::net::IpAddr>().is_ok() {
        return host;
    }
    match host.rfind('.').and_then(|last| host[..last].rfind('.')) {
        Some(index) => &host[index + 1..],
        None => host,
    }
}

/// True when `url` belongs to the configured site (same host, or a sibling
/// subdomain of the same domain), so logins and redirects stay inside the app.
fn is_internal(url: &Url, base: &Url) -> bool {
    match url.scheme() {
        "http" | "https" => {}
        "about" => return true,
        _ => return false,
    }

    let (Some(host), Some(base_host)) = (url.host_str(), base.host_str()) else {
        return false;
    };
    let host = host.to_ascii_lowercase();
    let base_host = base_host.to_ascii_lowercase();
    if host == base_host {
        return true;
    }

    let domain = registrable_domain(&base_host);
    domain != base_host && (host == domain || host.ends_with(&format!(".{domain}")))
}

fn open_in_browser<R: Runtime>(app: &AppHandle<R>, url: &Url) {
    use tauri_plugin_opener::OpenerExt;

    if let Err(error) = app
        .opener()
        .open_url(url.as_str().to_string(), None::<&str>)
    {
        eprintln!("failed to open {url} in the default browser: {error}");
    }
}

fn show_main_window<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn is_configured<R: Runtime>(app: &AppHandle<R>) -> bool {
    app.state::<SharedBase>()
        .lock()
        .map(|guard| guard.is_some())
        .unwrap_or(false)
}

/// Shows the site window, or the address dialog while no address is set.
fn open_main_or_setup<R: Runtime>(app: &AppHandle<R>) {
    if is_configured(app) {
        show_main_window(app);
    } else {
        show_setup_window(app);
    }
}

fn toggle_main_window<R: Runtime>(app: &AppHandle<R>) {
    if !is_configured(app) {
        show_setup_window(app);
        return;
    }

    if let Some(window) = app.get_window("main") {
        if window.is_visible().unwrap_or(false) {
            let _ = window.hide();
        } else {
            show_main_window(app);
        }
    }
}

fn show_setup_window<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_window("setup") {
        // The local page is kept alive, so it asks for the current address when
        // it is opened again (e.g. after the address has been changed).
        let _ = app.emit_to("setup", "setup-opened", ());
        let _ = window.show();
        let _ = window.set_focus();
    }
}

/// Keeps the titlebar at the top and the site webview right below it.
///
/// Bounds are physical pixels relative to the window client area, so this has
/// to run on every resize and on every DPI change.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
fn sync_bounds<R: Runtime>(titlebar: &Webview<R>, app_webview: &Webview<R>) {
    let window = titlebar.window();
    let Ok(inner) = window.inner_size() else {
        return;
    };
    let scale_factor = window.scale_factor().unwrap_or(1.0);
    let bar_height = (TITLEBAR_HEIGHT * scale_factor).round().max(1.0) as u32;

    let _ = titlebar.set_bounds(Rect {
        position: Position::Physical(PhysicalPosition::new(0, 0)),
        size: Size::Physical(PhysicalSize::new(inner.width, bar_height)),
    });

    let _ = app_webview.set_bounds(Rect {
        position: Position::Physical(PhysicalPosition::new(0, bar_height as i32)),
        size: Size::Physical(PhysicalSize::new(
            inner.width,
            inner.height.saturating_sub(bar_height),
        )),
    });
}

/// Decides whether a link belongs to the configured site.
///
/// Links that leave the site are handed to the default browser, so the window
/// always stays on the site itself.
struct NavigationGuard<R: Runtime> {
    app: AppHandle<R>,
    base: SharedBase,
}

impl<R: Runtime> NavigationGuard<R> {
    fn new(app: &AppHandle<R>, base: &SharedBase) -> Self {
        Self {
            app: app.clone(),
            base: base.clone(),
        }
    }

    fn allows(&self, url: &Url) -> bool {
        match self
            .base
            .lock()
            .ok()
            .and_then(|guard| guard.as_ref().cloned())
        {
            Some(base) if is_internal(url, &base) => true,
            _ => {
                open_in_browser(&self.app, url);
                false
            }
        }
    }

    fn popup_response(&self, url: &Url) -> NewWindowResponse<R> {
        if self.allows(url) {
            NewWindowResponse::Allow
        } else {
            NewWindowResponse::Deny
        }
    }
}

/// Builds the main window with the custom titlebar (Windows).
///
/// The window has no system frame: a local `titlebar` webview draws the brand
/// and the window buttons, and the site lives in a second webview below it.
/// When no address is configured yet the window stays hidden and its site
/// webview sits on `about:blank` until the user submits one.
#[cfg_attr(not(target_os = "windows"), allow(dead_code))]
fn create_custom_chrome_window<R: Runtime>(
    app: &AppHandle<R>,
    base: Option<&Url>,
    shared: &SharedBase,
) -> tauri::Result<()> {
    let window = tauri::window::WindowBuilder::new(app, "main")
        .title("Kima")
        .inner_size(WINDOW_WIDTH, WINDOW_HEIGHT)
        .min_inner_size(MIN_WINDOW_WIDTH, MIN_WINDOW_HEIGHT)
        .center()
        .resizable(true)
        .decorations(false)
        .visible(false)
        .background_color(CHROME_COLOR)
        .build()?;

    let titlebar = window.add_child(
        WebviewBuilder::new("titlebar", WebviewUrl::App(PathBuf::from("index.html")))
            .background_color(CHROME_COLOR)
            .additional_browser_args(BROWSER_ARGS),
        LogicalPosition::new(0.0, 0.0),
        LogicalSize::new(WINDOW_WIDTH, TITLEBAR_HEIGHT),
    )?;

    let start_url = base
        .cloned()
        .unwrap_or_else(|| Url::parse("about:blank").expect("about:blank is a valid URL"));

    let navigation = NavigationGuard::new(app, shared);
    let popup = NavigationGuard::new(app, shared);
    let app_webview = window.add_child(
        WebviewBuilder::new("app", WebviewUrl::External(start_url))
            .background_color(Color(0, 0, 0, 255))
            .additional_browser_args(BROWSER_ARGS)
            .background_throttling(BackgroundThrottlingPolicy::Disabled)
            // Anything that leaves the configured site opens in the user's browser,
            // so the app window always stays on the app itself.
            .on_navigation(move |url| navigation.allows(url))
            // Same for `target="_blank"` / `window.open`: pages of the site are
            // allowed to open a native popup window, external links go to the browser.
            .on_new_window(move |url, _features| popup.popup_response(&url)),
        LogicalPosition::new(0.0, TITLEBAR_HEIGHT),
        LogicalSize::new(WINDOW_WIDTH, WINDOW_HEIGHT - TITLEBAR_HEIGHT),
    )?;

    let resize_titlebar = titlebar.clone();
    let resize_app = app_webview.clone();
    let exit_app = app.clone();
    window.on_window_event(move |event| match event {
        WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
            sync_bounds(&resize_titlebar, &resize_app);
        }
        // The setup window may exist in the background, so closing the main
        // window must quit explicitly instead of relying on "last window closed".
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            exit_app.exit(0);
        }
        _ => {}
    });

    sync_bounds(&titlebar, &app_webview);

    if base.is_some() {
        window.show()?;
        window.set_focus()?;
    }

    Ok(())
}

/// Builds the main window with the system titlebar (Linux and other non-Windows
/// desktops).
///
/// WebKitGTK child webviews only work on X11, so the custom titlebar approach is
/// not portable: the window keeps its native frame and hosts the site in a
/// single top level webview. The address dialog hides its own chrome when the
/// window is decorated.
#[cfg_attr(target_os = "windows", allow(dead_code))]
fn create_native_frame_window<R: Runtime>(
    app: &AppHandle<R>,
    base: Option<&Url>,
    shared: &SharedBase,
) -> tauri::Result<()> {
    let start_url = base
        .cloned()
        .unwrap_or_else(|| Url::parse("about:blank").expect("about:blank is a valid URL"));

    let navigation = NavigationGuard::new(app, shared);
    let popup = NavigationGuard::new(app, shared);
    let window = WebviewWindowBuilder::new(app, "main", WebviewUrl::External(start_url))
        .title("Kima")
        .inner_size(WINDOW_WIDTH, WINDOW_HEIGHT)
        .min_inner_size(MIN_WINDOW_WIDTH, MIN_WINDOW_HEIGHT)
        .center()
        .background_color(Color(0, 0, 0, 255))
        .additional_browser_args(BROWSER_ARGS)
        .on_navigation(move |url| navigation.allows(url))
        .on_new_window(move |url, _features| popup.popup_response(&url))
        .build()?;

    // The setup window may exist in the background, so closing the main window
    // must quit explicitly instead of relying on "last window closed".
    let exit_app = app.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::CloseRequested { api, .. } = event {
            api.prevent_close();
            exit_app.exit(0);
        }
    });

    if base.is_some() {
        window.show()?;
        window.set_focus()?;
    }

    Ok(())
}

fn create_main_window<R: Runtime>(
    app: &AppHandle<R>,
    base: Option<&Url>,
    shared: &SharedBase,
) -> tauri::Result<()> {
    #[cfg(target_os = "windows")]
    {
        create_custom_chrome_window(app, base, shared)
    }
    #[cfg(not(target_os = "windows"))]
    {
        create_native_frame_window(app, base, shared)
    }
}

/// Builds the (hidden) setup window that is used on the first launch and for
/// the "change address" tray item.
fn create_setup_window<R: Runtime>(app: &AppHandle<R>, shared: &SharedBase) -> tauri::Result<()> {
    let window =
        WebviewWindowBuilder::new(app, "setup", WebviewUrl::App(PathBuf::from("setup.html")))
            .title("Kima")
            .inner_size(SETUP_WIDTH, SETUP_HEIGHT)
            .resizable(false)
            .maximizable(false)
            .minimizable(false)
            // Windows gets the custom in-page chrome; other desktops keep the
            // native frame and the page hides its own chrome (see setup.tsx).
            .decorations(cfg!(not(target_os = "windows")))
            .visible(false)
            .center()
            .background_color(CHROME_COLOR)
            // WebView2 requires one set of browser arguments per data directory;
            // every webview of the app must use the exact same args.
            .additional_browser_args(BROWSER_ARGS)
            .build()?;

    let shared = shared.clone();
    let exit_app = app.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::CloseRequested { api, .. } = event {
            api.prevent_close();
            // Cancelling the first-run dialog quits the app, later it just
            // goes back to the site without touching the configured address.
            let configured = shared
                .lock()
                .ok()
                .map(|guard| guard.is_some())
                .unwrap_or(false);
            if configured {
                if let Some(window) = exit_app.get_window("setup") {
                    let _ = window.hide();
                }
            } else {
                exit_app.exit(0);
            }
        }
    });

    Ok(())
}

fn build_tray<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<()> {
    let show_item = MenuItem::with_id(app, "show", "Показать Kima", true, None::<&str>)?;
    let hide_item = MenuItem::with_id(app, "hide", "Свернуть в трей", true, None::<&str>)?;
    let address_item =
        MenuItem::with_id(app, "address", "Изменить адрес сайта…", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "Выход", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show_item, &hide_item, &address_item, &quit_item])?;

    let mut builder = TrayIconBuilder::with_id("kima")
        .menu(&menu)
        // Left click toggles the window, the menu is on the right click.
        .show_menu_on_left_click(false)
        .tooltip("Kima")
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => open_main_or_setup(app),
            "hide" => {
                if let Some(window) = app.get_window("main") {
                    let _ = window.hide();
                }
                if let Some(window) = app.get_window("setup") {
                    let _ = window.hide();
                }
            }
            "address" => show_setup_window(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                toggle_main_window(tray.app_handle());
            }
        });

    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }

    builder.build(app)?;

    Ok(())
}

#[tauri::command]
async fn get_app_url(state: State<'_, SharedBase>) -> Result<Option<String>, String> {
    let guard = state
        .lock()
        .map_err(|_| "Не удалось прочитать адрес".to_string())?;
    Ok(guard.as_ref().map(Url::to_string))
}

#[tauri::command]
async fn submit_app_url(
    app: AppHandle,
    state: State<'_, SharedBase>,
    url: String,
) -> Result<(), String> {
    let parsed = normalize_url(&url)?;
    save_url(&app, &parsed)?;

    {
        let mut guard = state
            .lock()
            .map_err(|_| "Не удалось сохранить адрес".to_string())?;
        *guard = Some(parsed.clone());
    }

    if let Some(webview) = app.get_webview("app").or_else(|| app.get_webview("main")) {
        webview
            .navigate(parsed)
            .map_err(|error| error.to_string())?;
    }

    if let Some(setup) = app.get_window("setup") {
        let _ = setup.hide();
    }
    show_main_window(&app);

    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(SharedBase::default())
        // Must be the first plugin: a second launch has to hand over to the
        // already running instance instead of spawning a second window.
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| {
            open_main_or_setup(app);
        }))
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![get_app_url, submit_app_url])
        .setup(|app| {
            let handle = app.handle();
            let shared = handle.state::<SharedBase>().inner().clone();

            let url = load_url(handle);
            if let Some(url) = url.as_ref()
                && let Ok(mut guard) = shared.lock()
            {
                *guard = Some(url.clone());
            }

            build_tray(handle)?;
            create_main_window(handle, url.as_ref(), &shared)?;
            create_setup_window(handle, &shared)?;

            if url.is_none() {
                show_setup_window(handle);
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
