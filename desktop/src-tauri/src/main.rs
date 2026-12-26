//! Desktop window, owned retained-Python engine and consent-gated portable updates.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod lifecycle;
use lifecycle::{Engine, Log};
use numera_desktop::updates::{self, bridge::Bridge};
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
};
use tauri::{Manager, RunEvent, WindowEvent};

struct DesktopUpdates(Mutex<Option<Bridge>>);
struct RuntimeLease(Mutex<Option<std::fs::File>>);
fn main() {
    if std::env::args().nth(1).as_deref() == Some("--build-info") {
        let identity = serde_json::json!({"schema":1,"owner":"KiaroSama","product":"Numera Browser","version":env!("CARGO_PKG_VERSION"),"source_sha":env!("NUMERA_BUILD_SOURCE_SHA"),"generation":env!("NUMERA_BUILD_GENERATION").parse::<u64>().unwrap_or(0)});
        #[cfg(feature = "update-acceptance")]
        let identity = {
            let mut value = identity;
            value["acceptance"] = true.into();
            value
        };
        println!("{identity}");
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("--numera-update-recover") {
        let result = std::env::args_os()
            .nth(2)
            .ok_or_else(|| std::io::Error::other("Recovery journal argument missing"))
            .and_then(|path| updates::recovery::rollback(std::path::Path::new(&path)));
        if result.is_err() {
            eprintln!(
                "Update recovery requires attention; authenticated files and journal retained"
            );
            std::process::exit(1);
        }
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("--numera-update-worker") {
        let result = std::env::args_os()
            .nth(2)
            .ok_or_else(|| std::io::Error::other("Update journal argument missing"))
            .and_then(|path| updates::worker::run(std::path::Path::new(&path)));
        if let Err(error) = result {
            eprintln!("Update recovery remains retained: {error}");
            std::process::exit(1);
        }
        return;
    }
    if std::env::var_os("NUMERA_UPDATE_RECOVERY").is_none() {
        if let Ok(executable) = std::env::current_exe() {
            if let Some(root) = executable.parent() {
                match updates::recovery::pending(root) {
                    Ok(Some(_)) => {
                        eprintln!("An interrupted update is retained. Run the retained update-worker with --numera-update-recover and its journal before starting this installation.");
                        std::process::exit(1);
                    }
                    Ok(None) => {}
                    Err(_) => {
                        eprintln!("Update recovery metadata is uncertain; startup refused without changing files.");
                        std::process::exit(1);
                    }
                }
            }
        }
    }
    let context = tauri::generate_context!();
    #[cfg(feature = "update-acceptance")]
    let context = {
        let mut context = context;
        for window in &mut context.config_mut().app.windows {
            window.visible = false;
            window.focus = false;
        }
        context
    };
    tauri::Builder::default()
        .setup(|app| {
            let handle = app.handle().clone();
            if let Some(window) = handle.get_webview_window("main") {
                apply_native_theme(&window, "dark");
            }
            let log: Log = Arc::new(Mutex::new(VecDeque::new()));
            let token = updates::files::nonce()?;
            let root = std::env::current_exe()?
                .parent()
                .ok_or("Desktop directory missing")?
                .to_owned();
            let portable = root.join("BUILD.sig").is_file();
            if portable {
                app.manage(RuntimeLease(Mutex::new(Some(
                    updates::install_lease::shared(&root)?,
                ))));
            }
            let update_listener = Bridge::listen()?;
            match lifecycle::start_engine(
                log.clone(),
                &token,
                update_listener.local_addr()?.port(),
                handle.path().resource_dir().ok().as_deref(),
            ) {
                Ok((child, port, reader)) => {
                    #[cfg(windows)]
                    let mut child = child;
                    #[cfg(windows)]
                    {
                        let owner = lifecycle::job::Job::new()
                            .ok_or("Could not own the engine process tree")?;
                        if !owner.adopt(&child) {
                            let _ = child.kill();
                            let _ = child.wait();
                            return Err("Engine process ownership refused".into());
                        }
                        app.manage(owner);
                    }
                    app.manage(Engine(Mutex::new(Some(child))));
                    app.manage(lifecycle::Reader(Mutex::new(reader)));
                    let root = std::env::current_exe()?
                        .parent()
                        .ok_or("Desktop directory missing")?
                        .to_owned();
                    let application = handle.clone();
                    let service = updates::Service::new(
                        root.clone(),
                        port,
                        token.clone(),
                        Arc::new(move || application.exit(0)),
                    )?;
                    let theme_app = handle.clone();
                    let bridge = Bridge::start_with_handlers(
                        service,
                        port,
                        update_listener,
                        Some(Arc::new(move |requested| {
                            let requested = requested.to_owned();
                            let app = theme_app.clone();
                            let _ = theme_app.run_on_main_thread(move || {
                                if let Some(window) = app.get_webview_window("main") {
                                    apply_native_theme(&window, &requested);
                                }
                            });
                        })),
                        Some(Arc::new(open_external_url)),
                    )?;
                    app.manage(DesktopUpdates(Mutex::new(Some(bridge))));
                    std::thread::spawn(move || match lifecycle::wait_healthy(&handle, port) {
                        Ok(()) => match updates::worker::recovery_ready(&root, port, &token) {
                            Ok(()) => {
                                if let Some(updates) = handle.try_state::<DesktopUpdates>() {
                                    if let Ok(owner) = updates.0.lock() {
                                        if let Some(bridge) = owner.as_ref() {
                                            #[cfg(feature = "update-acceptance")]
                                            if bridge.report_acceptance(&root, port).is_err()
                                                || updates::acceptance::report_ready(&root).is_err()
                                            {
                                                handle.exit(1);
                                                return;
                                            }
                                            bridge.ready();
                                        }
                                    }
                                }
                                show_dashboard(&handle, port);
                            }
                            Err(error) => {
                                show_error(&handle, &format!("Update recovery is blocked: {error}"))
                            }
                        },
                        Err(why) => {
                            show_error(&handle, &format!("{why}\n\n{}", lifecycle::tail(&log)))
                        }
                    });
                }
                Err(why) => show_error(&handle, &why),
            }
            Ok(())
        })
        .on_page_load(|window, payload| {
            if window.label() != "main" {
                return;
            }
            if let Some(updates) = window.app_handle().try_state::<DesktopUpdates>() {
                if let Ok(bridge) = updates.0.lock() {
                    if let Some(bridge) = bridge.as_ref() {
                        if payload.url().origin().ascii_serialization() == bridge.origin() {
                            let _ = window.eval(bridge.injection());
                            #[cfg(feature = "update-acceptance")]
                            if payload.event() == tauri::webview::PageLoadEvent::Finished {
                                if let Ok(executable) = std::env::current_exe() {
                                    if let Some(root) = executable.parent() {
                                        let root = root.to_owned();
                                        let handle = window.app_handle().clone();
                                        std::thread::spawn(move || {
                                            if updates::acceptance::report_webview(&root).is_err() {
                                                handle.exit(1);
                                            }
                                        });
                                    }
                                }
                            }
                        }
                    }
                }
            }
        })
        .build(context)
        .expect("failed to build the Numera Browser window")
        .run(|handle, event| match event {
            RunEvent::WindowEvent {
                label,
                event: WindowEvent::Destroyed,
                ..
            } if label == "main" => {
                shutdown(handle);
                handle.exit(0);
            }
            RunEvent::ExitRequested { .. } | RunEvent::Exit => shutdown(handle),
            _ => {}
        });
}

fn shutdown(handle: &tauri::AppHandle) {
    // Stop and reap the engine before releasing the activation
    // worker pipe; the update must never race a live old engine.
    if let Some(engine) = handle.try_state::<Engine>() {
        if let Ok(mut owner) = engine.0.lock() {
            if let Some(mut child) = owner.take() {
                let _ = child.kill();
                let _ = child.wait();
            }
        }
    }
    if let Some(reader) = handle.try_state::<lifecycle::Reader>() {
        if let Ok(mut owner) = reader.0.lock() {
            if let Some(thread) = owner.take() {
                let _ = thread.join();
            }
        }
    }
    if let Some(lease) = handle.try_state::<RuntimeLease>() {
        if let Ok(mut owner) = lease.0.lock() {
            owner.take();
        }
    }
    if let Some(updates) = handle.try_state::<DesktopUpdates>() {
        if let Ok(mut owner) = updates.0.lock() {
            if let Some(mut bridge) = owner.take() {
                bridge.stop();
            }
        }
    }
}

fn show_dashboard(handle: &tauri::AppHandle, port: u16) {
    let url = format!("http://127.0.0.1:{port}/");
    match (handle.get_webview_window("main"), tauri::Url::parse(&url)) {
        (Some(window), Ok(parsed)) => {
            if let Err(error) = window.navigate(parsed) {
                show_error(handle, &format!("Could not open dashboard: {error}"));
            }
        }
        _ => show_error(handle, "Could not open the dashboard."),
    }
}
fn show_error(handle: &tauri::AppHandle, message: &str) {
    if let Some(window) = handle.get_webview_window("main") {
        if let Ok(message) = serde_json::to_string(message) {
            let _ = window.eval(format!("window.numeraError({message})"));
        }
    }
}

fn apply_native_theme(window: &tauri::WebviewWindow, requested: &str) {
    let is_dark = requested != "light";
    let theme = if is_dark {
        tauri::Theme::Dark
    } else {
        tauri::Theme::Light
    };
    if let Err(error) = window.set_theme(Some(theme)) {
        eprintln!("Failed to set Tauri window theme to {requested}: {error}");
    }
    #[cfg(windows)]
    {
        use std::mem::size_of;
        use windows_sys::Win32::{
            Foundation::HWND,
            Graphics::Dwm::DwmSetWindowAttribute,
            UI::WindowsAndMessaging::{
                SetWindowPos, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
                SWP_NOZORDER,
            },
        };
        const DWMWA_USE_IMMERSIVE_DARK_MODE: u32 = 20;
        const DWMWA_USE_IMMERSIVE_DARK_MODE_BEFORE_20H1: u32 = 19;
        match window.hwnd() {
            Ok(raw) => {
                let hwnd = raw.0 as HWND;
                let value: i32 = i32::from(is_dark);
                // SAFETY: hwnd is a valid window handle owned by this Tauri window, and value is a stack i32.
                let mut hr = unsafe {
                    DwmSetWindowAttribute(
                        hwnd,
                        DWMWA_USE_IMMERSIVE_DARK_MODE,
                        (&value as *const i32).cast(),
                        size_of::<i32>() as u32,
                    )
                };
                if hr != 0 {
                    // Fallback for Windows 10 builds prior to 20H1.
                    hr = unsafe {
                        DwmSetWindowAttribute(
                            hwnd,
                            DWMWA_USE_IMMERSIVE_DARK_MODE_BEFORE_20H1,
                            (&value as *const i32).cast(),
                            size_of::<i32>() as u32,
                        )
                    };
                }
                if hr != 0 {
                    eprintln!(
                        "DwmSetWindowAttribute dark mode={value} failed with HRESULT {hr:#x}"
                    );
                }
                // Force immediate non-client frame repaint so the titlebar updates without resizing.
                let ok = unsafe {
                    SetWindowPos(
                        hwnd,
                        std::ptr::null_mut(),
                        0,
                        0,
                        0,
                        0,
                        SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
                    )
                };
                if ok == 0 {
                    eprintln!(
                        "SetWindowPos(SWP_FRAMECHANGED) failed while applying theme {requested}"
                    );
                }
            }
            Err(error) => eprintln!("Could not read window HWND for theme sync: {error}"),
        }
    }
}

fn open_external_url(url: &str) -> std::io::Result<()> {
    if !numera_desktop::updates::bridge::is_allowed_external_url(url) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "URL is not allowlisted",
        ));
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
        let verb: Vec<u16> = std::ffi::OsStr::new("open")
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let target: Vec<u16> = std::ffi::OsStr::new(url)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        // SAFETY: verb and target are null-terminated UTF-16 buffers valid for the call duration.
        let status = unsafe {
            ShellExecuteW(
                std::ptr::null_mut(),
                verb.as_ptr(),
                target.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                SW_SHOWNORMAL,
            )
        } as isize;
        if status <= 32 {
            return Err(std::io::Error::other(format!(
                "ShellExecuteW returned {status}"
            )));
        }
        Ok(())
    }
    #[cfg(not(windows))]
    {
        std::process::Command::new("xdg-open").arg(url).spawn()?;
        Ok(())
    }
}
