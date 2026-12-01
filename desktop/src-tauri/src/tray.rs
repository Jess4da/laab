//! The tray icon (Windows notification area, macOS menu bar): unread count on
//! hover, click to open LAAB, menu to open or quit.
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::AppHandle;

pub const ID: &str = "main";

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let show = MenuItem::with_id(app, "show", "เปิด LAAB", true, None::<&str>)?;
    let sep = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "quit", "ออก", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &sep, &quit])?;
    let mut builder = TrayIconBuilder::with_id(ID)
        .tooltip(tooltip(None))
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "show" => crate::show_main(app),
            "quit" => crate::quit(app),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                crate::show_main(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}

/// `label` is the badge text ("3", "99+"), None with nothing unread.
pub fn set_unread(app: &AppHandle, label: Option<&str>) {
    if let Some(tray) = app.tray_by_id(ID) {
        let _ = tray.set_tooltip(Some(tooltip(label)));
    }
}

fn tooltip(label: Option<&str>) -> String {
    match label {
        None => "LAAB".into(),
        Some(n) => format!("LAAB · ยังไม่ได้อ่าน {n}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tooltip_shows_unread_label() {
        assert_eq!(tooltip(None), "LAAB");
        assert_eq!(tooltip(Some("3")), "LAAB · ยังไม่ได้อ่าน 3");
        assert_eq!(tooltip(Some("99+")), "LAAB · ยังไม่ได้อ่าน 99+");
    }
}
