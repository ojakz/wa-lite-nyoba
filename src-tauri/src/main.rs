#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{TrayIconBuilder, TrayIconEvent, MouseButton, MouseButtonState};

fn show(app: &tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}
fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let profile = app.path().app_local_data_dir()?.join("webview-profile");
            std::fs::create_dir_all(&profile)?;
            let window = WebviewWindowBuilder::new(app, "main", WebviewUrl::External("https://web.whatsapp.com/".parse()?))
                .title("WA Lite — unofficial")
                .inner_size(1100.0, 760.0)
                .min_inner_size(400.0, 480.0)
                .data_directory(profile)
                .on_navigation(|url| url.scheme() == "https" && url.host_str() == Some("web.whatsapp.com"))
                .on_new_window(|_url, _features| tauri::webview::NewWindowResponse::Deny)
                .build()?;
            let w = window.clone();
            window.on_window_event(move |event| {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    api.prevent_close();
                    let _ = w.hide();
                }
            });
            let open = MenuItem::with_id(app, "open", "Open WA Lite", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Exit completely", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open, &quit])?;
            TrayIconBuilder::new()
                .icon(app.default_window_icon().expect("bundled icon").clone())
                .tooltip("WA Lite — unofficial")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => show(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                        show(tray.app_handle());
                    }
                })
                .build(app)?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Unable to start WA Lite");
}
