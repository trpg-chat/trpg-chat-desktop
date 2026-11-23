use crate::{server, ChatOrigin, CHAT};
use tauri::{
    webview::{NewWindowResponse, WebviewBuilder, WebviewWindowBuilder},
    AppHandle, LogicalPosition, LogicalSize, Manager, Rect, Url, WebviewUrl, WebviewWindow,
};

pub const CONTENT: &str = "chat-content";
// Logical pixels, shared with the height of .titlebar in titlebar.css.
const TITLEBAR_HEIGHT: f64 = 40.0;

fn content_bounds(size: LogicalSize<f64>) -> Rect {
    Rect {
        position: LogicalPosition::new(0.0, TITLEBAR_HEIGHT).into(),
        size: LogicalSize::new(size.width, (size.height - TITLEBAR_HEIGHT).max(1.0)).into(),
    }
}

pub fn open(app: &AppHandle, origin: &ChatOrigin, url: Url) -> tauri::Result<()> {
    if let Some(chat) = app.get_webview(CONTENT) {
        chat.navigate(url)?;
        let window = chat.window();
        let _ = window.unminimize();
        let _ = window.set_focus();
        let _ = chat.set_focus();
        return Ok(());
    }

    let shell = WebviewWindowBuilder::new(app, CHAT, WebviewUrl::App("chat.html".into()))
        .title("营火 · TRPG Chat")
        .decorations(false)
        .inner_size(1240.0, 800.0 + TITLEBAR_HEIGHT)
        .min_inner_size(390.0, 420.0 + TITLEBAR_HEIGHT)
        .visible(false)
        .on_navigation(server::is_local_page)
        .on_new_window(|_, _| NewWindowResponse::Deny)
        .build()?;

    let opened = attach_content(&shell, origin, url);
    if opened.is_err() {
        let _ = shell.destroy();
    }
    opened
}

fn attach_content(shell: &WebviewWindow, origin: &ChatOrigin, url: Url) -> tauri::Result<()> {
    shell.hide_menu()?;
    let allowed = origin.0.clone();
    let builder = WebviewBuilder::new(CONTENT, WebviewUrl::External(url))
        .on_navigation(move |target| {
            allowed
                .read()
                .unwrap()
                .as_ref()
                .is_some_and(|current| server::same_origin(current, target))
        })
        .on_new_window(|_, _| NewWindowResponse::Deny);
    let window = shell.as_ref().window();
    let bounds = content_bounds(window.inner_size()?.to_logical(window.scale_factor()?));
    let chat = window.add_child(builder, bounds.position, bounds.size)?;

    // GTK packs both webviews vertically. Pin the first row and let chat expand.
    #[cfg(target_os = "linux")]
    shell.with_webview(|view| {
        use gtk::prelude::*;
        let bar = view.inner();
        if let Some(rows) = bar.parent().and_then(|w| w.downcast::<gtk::Box>().ok()) {
            rows.set_child_packing(&bar, false, true, 0, gtk::PackType::Start);
            bar.set_vexpand(false);
            bar.set_height_request(TITLEBAR_HEIGHT as i32);
        }
    })?;

    #[cfg(not(target_os = "linux"))]
    {
        use tauri::WindowEvent;
        let content = chat.clone();
        shell.on_window_event(move |event| {
            let size = match event {
                WindowEvent::Resized(size) => window.scale_factor().map(|dpi| size.to_logical(dpi)),
                WindowEvent::ScaleFactorChanged {
                    scale_factor,
                    new_inner_size,
                    ..
                } => Ok(new_inner_size.to_logical(*scale_factor)),
                _ => return,
            };
            if let Ok(size) = size {
                let _ = content.set_bounds(content_bounds(size));
            }
        });
    }
    shell.show()?;
    let _ = chat.set_focus();
    Ok(())
}
