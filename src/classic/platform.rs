//! What the desktop provides: notifications, the system colour scheme, opening folders.
//! Linux uses the freedesktop D-Bus interfaces (they also work inside a Flatpak);
//! other systems get simple fallbacks until their port is done.

use std::path::Path;
use std::sync::atomic::{AtomicU8, Ordering};

/// App id (Wayland app_id, .desktop file, Flatpak id).
pub const APP_ID: &str = "app.recipejournal.RecipeJournal";

/// 0 = unknown, 1 = prefers dark, 2 = prefers light.
static SCHEME: AtomicU8 = AtomicU8::new(0);

/// The colour scheme the desktop asks for, if it says.
pub fn system_prefers_dark() -> Option<bool> {
    match SCHEME.load(Ordering::Relaxed) {
        1 => Some(true),
        2 => Some(false),
        _ => None,
    }
}

/// Follow the desktop's light/dark setting (GNOME and KDE both publish it through the
/// XDG desktop portal). Checks every few seconds and repaints when it changes.
pub fn watch_color_scheme(ctx: eframe::egui::Context) {
    #[cfg(target_os = "linux")]
    std::thread::Builder::new()
        .name("color-scheme".into())
        .spawn(move || {
            let Ok(conn) = zbus::blocking::Connection::session() else { return };
            loop {
                let v = linux::read_color_scheme(&conn);
                let code = match v {
                    Some(1) => 1,
                    Some(2) => 2,
                    Some(_) => 2, // 0 = no preference -> light
                    None => 0,
                };
                if SCHEME.swap(code, Ordering::Relaxed) != code {
                    ctx.request_repaint();
                }
                std::thread::sleep(std::time::Duration::from_secs(3));
            }
        })
        .ok();
    #[cfg(not(target_os = "linux"))]
    let _ = ctx;
}

/// A desktop notification (timer finished). Runs in the background.
pub fn notify(summary: &str, body: &str) {
    let (summary, body) = (summary.to_string(), body.to_string());
    std::thread::spawn(move || {
        #[cfg(target_os = "linux")]
        if let Err(e) = linux::notify(&summary, &body) {
            eprintln!("Benachrichtigung nicht möglich: {e}");
        }
        #[cfg(not(target_os = "linux"))]
        let _ = (summary, body);
    });
}

/// Open a folder in the file manager.
pub fn reveal(dir: &Path) {
    let opener = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(target_os = "windows") {
        "explorer"
    } else {
        "xdg-open"
    };
    let _ = std::process::Command::new(opener).arg(dir).spawn();
}

#[cfg(target_os = "linux")]
mod linux {
    use std::collections::HashMap;

    use zbus::blocking::Connection;
    use zbus::zvariant::{OwnedValue, Value};

    pub fn read_color_scheme(conn: &Connection) -> Option<u32> {
        let call = |method: &str| {
            conn.call_method(
                Some("org.freedesktop.portal.Desktop"),
                "/org/freedesktop/portal/desktop",
                Some("org.freedesktop.portal.Settings"),
                method,
                &("org.freedesktop.appearance", "color-scheme"),
            )
        };
        // ReadOne (portal v2) answers the value; the older Read wraps it in one more variant.
        let msg = call("ReadOne").or_else(|_| call("Read")).ok()?;
        let v: OwnedValue = msg.body().deserialize().ok()?;
        unwrap_u32(&v)
    }

    fn unwrap_u32(v: &Value) -> Option<u32> {
        match v {
            Value::U32(n) => Some(*n),
            Value::Value(inner) => unwrap_u32(inner),
            _ => None,
        }
    }

    pub fn notify(summary: &str, body: &str) -> zbus::Result<()> {
        let conn = Connection::session()?;
        let mut hints: HashMap<&str, Value> = HashMap::new();
        hints.insert("urgency", Value::U8(2)); // critical: stays until dismissed
        hints.insert("sound-name", Value::from("alarm-clock-elapsed"));
        hints.insert("desktop-entry", Value::from(super::APP_ID));
        hints.insert("category", Value::from("x-recipe-journal.timer"));
        let actions: Vec<&str> = Vec::new();
        conn.call_method(
            Some("org.freedesktop.Notifications"),
            "/org/freedesktop/Notifications",
            Some("org.freedesktop.Notifications"),
            "Notify",
            &(crate::classic::i18n::t("Rezeptbuch"), 0u32, super::APP_ID, summary, body, actions, hints, -1i32),
        )?;
        Ok(())
    }
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    /// Shows a real desktop notification: `cargo test -p rezeptbuch -- --ignored notification`
    #[test]
    #[ignore]
    fn notification() {
        super::linux::notify("Recipe-Journal test", "Timer abgelaufen").expect("notification sent");
    }

    /// The desktop portal answers the colour scheme (needs a desktop session).
    #[test]
    #[ignore]
    fn color_scheme() {
        let conn = zbus::blocking::Connection::session().unwrap();
        assert!(super::linux::read_color_scheme(&conn).is_some());
    }
}
