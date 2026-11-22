#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod server;
mod updates;

use server::SettingsStore;
use std::sync::{Arc, RwLock};
use tauri::{
    menu::{MenuBuilder, MenuItem, PredefinedMenuItem, SubmenuBuilder},
    webview::{NewWindowResponse, WebviewWindowBuilder},
    AppHandle, Manager, State, Url, WebviewUrl, WebviewWindow, WindowEvent,
};

const SETTINGS: &str = "settings";
const CHAT: &str = "chat";

#[derive(Default)]
struct ChatOrigin(Arc<RwLock<Option<Url>>>);

#[tauri::command]
fn server_settings(window: WebviewWindow, app: AppHandle) -> Result<String, String> {
    if window.label() != SETTINGS {
        return Err("此操作仅在服务器设置窗口可用。".into());
    }
    Ok(SettingsStore::new(&app)?.load())
}

#[tauri::command]
async fn connect(
    window: WebviewWindow,
    app: AppHandle,
    origin: State<'_, ChatOrigin>,
    address: String,
    remember: bool,
) -> Result<(), String> {
    if window.label() != SETTINGS {
        return Err("此操作仅在服务器设置窗口可用。".into());
    }

    let url = server::server_url(&address)?;
    server::verify_available(&url).await?;
    if remember {
        SettingsStore::new(&app)?.save(&url)?;
    }
    open_chat(&app, &origin, url)?;
    window.hide().map_err(|_| "无法隐藏设置窗口。".into())
}

fn open_chat(app: &AppHandle, origin: &ChatOrigin, url: Url) -> Result<(), String> {
    let previous = origin.0.write().unwrap().replace(url.clone());

    let opened = if let Some(window) = app.get_webview_window(CHAT) {
        window.navigate(url).and_then(|_| window.set_focus())
    } else {
        let allowed = origin.0.clone();
        WebviewWindowBuilder::new(app, CHAT, WebviewUrl::External(url))
            .title("营火 · TRPG Chat")
            .inner_size(1240.0, 800.0)
            .min_inner_size(390.0, 420.0)
            .on_navigation(move |target| {
                allowed
                    .read()
                    .unwrap()
                    .as_ref()
                    .is_some_and(|current| server::same_origin(current, target))
            })
            .on_new_window(|_, _| NewWindowResponse::Deny)
            .build()
            .map(|_| ())
    };

    if opened.is_err() {
        *origin.0.write().unwrap() = previous;
        return Err("无法打开聊天窗口。请重试。".into());
    }

    Ok(())
}

fn run() -> tauri::Result<()> {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(ChatOrigin::default())
        .manage(updates::UpdateCheck::default())
        .setup(|app| {
            let settings_item =
                MenuItem::with_id(app, "server-settings", "服务器设置…", true, None::<&str>)?;
            let reload = MenuItem::with_id(
                app,
                "reload-chat",
                "重新加载聊天",
                true,
                Some("CmdOrCtrl+R"),
            )?;
            let check_updates =
                MenuItem::with_id(app, "check-updates", "检查更新…", true, None::<&str>)?;
            let quit = PredefinedMenuItem::quit(app, Some("退出营火"))?;
            let menu = MenuBuilder::new(app)
                .item(
                    &SubmenuBuilder::new(app, "营火")
                        .items(&[&settings_item, &reload, &check_updates, &quit])
                        .build()?,
                )
                .item(
                    &SubmenuBuilder::new(app, "编辑")
                        .undo()
                        .redo()
                        .separator()
                        .cut()
                        .copy()
                        .paste()
                        .select_all()
                        .build()?,
                )
                .build()?;
            app.set_menu(menu)?;
            WebviewWindowBuilder::new(app, SETTINGS, WebviewUrl::App("index.html".into()))
                .title("营火 · 服务器设置")
                .inner_size(520.0, 410.0)
                .min_inner_size(400.0, 380.0)
                .center()
                .on_navigation(server::is_settings_page)
                .on_new_window(|_, _| NewWindowResponse::Deny)
                .build()?;
            updates::check(app.handle(), false);
            Ok(())
        })
        .on_menu_event(|app, event| match event.id().as_ref() {
            "server-settings" => show_settings(app),
            "check-updates" => updates::check(app, true),
            "reload-chat" => {
                if let Some(chat) = app.get_webview_window(CHAT) {
                    let _ = chat.reload();
                }
            }
            _ => {}
        })
        .on_window_event(|window, event| match (window.label(), event) {
            (SETTINGS, WindowEvent::CloseRequested { api, .. })
                if window.app_handle().get_webview_window(CHAT).is_some() =>
            {
                api.prevent_close();
                let _ = window.hide();
            }
            (CHAT, WindowEvent::Destroyed) => show_settings(window.app_handle()),
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![server_settings, connect])
        .build(tauri::generate_context!())?;

    app.run(|_, _| {});
    Ok(())
}

fn show_settings(app: &AppHandle) {
    if let Some(settings) = app.get_webview_window(SETTINGS) {
        let _ = settings.show();
        let _ = settings.set_focus();
    }
}

fn main() {
    run().expect("could not start TRPG Chat");
}
