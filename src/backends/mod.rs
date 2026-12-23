use crate::config::{self, AppConfig};
use notify_rust::Notification;
use std::path::Path;
use which::which;

pub mod gsettings;
pub mod kde;
pub mod wc_daemon;

fn notif_success(path: &Path) {
    let absol_path = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let image_path = absol_path.to_str().unwrap_or_default();

    let dir_name = path
        .parent()
        .and_then(|p| p.file_name())
        .unwrap_or_default()
        .to_string_lossy();
    let img_name = path.file_name().unwrap_or_default().to_string_lossy();

    let body_string = format!(
        "<b>Directory:</b> {} | <b>Image:</b> {}",
        dir_name, img_name
    );

    let _ = Notification::new()
        .summary("Wallpaper Updated")
        .body(&body_string)
        .appname("Wall Shuff")
        .icon("/usr/local/share/icons/wall_shuff/wall_shuff-shuffle.svg")
        .image_path(image_path)
        .timeout(5000)
        .show();
}

fn notif_err(err_msg: &str) {
    let _ = Notification::new()
        .summary("Wall Shuff: Error")
        .body(err_msg)
        .appname("Wall Shuff")
        .icon("/usr/local/share/icons/wall_shuff/wall_shuff-error.svg")
        .timeout(5000)
        .show();
}

fn detected_wc_daemon_bin() -> Option<&'static str> {
    ["awww", "wpaperd", "noctalia", "dux-shell"]
        .into_iter()
        .find(|bin| which(bin).is_ok())
}

fn is_supported_de(desktop_env: &str) -> bool {
    desktop_env.contains("kde")
        || desktop_env.contains("plasma")
        || desktop_env.contains("gnome")
        || desktop_env.contains("cinnamon")
        || desktop_env.contains("budgie")
}

pub fn wall_set(path: &Path, config: &AppConfig) -> Result<(), Box<dyn std::error::Error>> {
    let desktop_env = std::env::var("XDG_CURRENT_DESKTOP")
        .unwrap_or_else(|_| "unknown".to_string())
        .to_lowercase();

    let backend_override = config.de_backend.trim().to_lowercase();
    let daemon = config.wc_daemon.trim().to_lowercase();

    let has_gsettings = which("gsettings").is_ok();
    let has_wc_daemon = !daemon.is_empty()
        && daemon != "n/a"
        && matches!(
            daemon.as_str(),
            "dux-shell" | "noctalia" | "awww" | "wpaperd"
        );

    let on_supported_de = is_supported_de(&desktop_env);
    if backend_override == "auto" && on_supported_de {
        if let Some(bin) = detected_wc_daemon_bin() {
            eprintln!(
                "{}: Detected wc_daemon '{}' in PATH while using desktop '{}'.\nDefaulting to de_backend.",
                config::warn_tag(),
                bin,
                desktop_env
            );
        }
    }

    let backend = match backend_override.as_str() {
        "auto" => {
            if desktop_env.contains("kde") || desktop_env.contains("plasma") {
                "kde"
            } else if desktop_env.contains("gnome")
                || desktop_env.contains("cinnamon")
                || desktop_env.contains("budgie")
            {
                if has_gsettings {
                    "gsettings"
                } else {
                    "wc_daemon"
                }
            } else if has_wc_daemon {
                "wc_daemon"
            } else if has_gsettings {
                "gsettings"
            } else {
                "wc_daemon"
            }
        }
        "kde" | "plasma" => "kde",
        "wc_daemon" => "wc_daemon",
        "gnome" | "cinnamon" | "budgie" | "gsettings" if has_gsettings => "gsettings",
        _ => "wc_daemon",
    };

    let result = match backend {
        "kde" => kde::wall_set(path),
        "gsettings" => gsettings::wall_set(path, &desktop_env, &backend_override),
        "wc_daemon" if has_wc_daemon => wc_daemon::wall_set(path, config),
        _ => {
            let msg = format!(
                "Failed to update wallpaper. Are you using a wayland compositor?
                - Desktop: '{}',
                - de_backend: '{}',
                - wc_daemon: '{}'.",
                desktop_env, config.de_backend, config.wc_daemon
            );
            Err(msg.into())
        }
    };

    match result {
        Ok(_) => {
            notif_success(path);
            Ok(())
        }
        Err(e) => {
            notif_err(&e.to_string());
            Err(e)
        }
    }
}
