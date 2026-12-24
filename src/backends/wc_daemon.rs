use crate::config::AppConfig;
use std::path::Path;
use std::process::Command;

pub fn wall_set(path: &Path, config: &AppConfig) -> Result<(), Box<dyn std::error::Error>> {
    let abs_path = std::fs::canonicalize(path)?;
    let image_path = abs_path.to_str().ok_or("Invalid path string conversion")?;

    let daemon_name = config.wc_daemon.as_str();

    match daemon_name {
        "noctalia" => {
            /*
            NOTE:
            Fix for Noctalia not updating visible wallpaper after wake-from-suspend.
            */
            std::thread::sleep(std::time::Duration::from_secs(3));
            let output = Command::new("noctalia")
                .args(["msg", "wallpaper-set", image_path])
                .output()?;

            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                return Err(format!("Noctalia error: {}", stderr).into());
            }
        }

        "awww" => {
            let output = Command::new("awww")
                .args(["img", image_path, "--transition-type", "center"])
                .output()?;

            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                return Err(format!("Awww error: {}", stderr).into());
            }
        }

        "dux-shell" => {
            let output = Command::new("dms")
                .args(["ipc", "call", "wallpaper", "set", image_path])
                .output()?;

            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                return Err(format!("dux-shell IPC error: {}", stderr).into());
            }
        }

        "wpaperd" => {
            let output = Command::new("wpaperctl")
                .args(["set", image_path])
                .output()?;

            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                return Err(format!("wpaperd error: {}", stderr).into());
            }
        }

        _ => {
            return Err(
                format!("Unrecognized or unconfigured WC Daemon: '{}'", daemon_name).into(),
            );
        }
    }

    Ok(())
}
