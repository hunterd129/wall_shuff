use std::path::Path;
use std::process::Command;

enum GSettingsTarget {
    GnomeLike, /* GNOME & Budgie */
    Cinnamon,
}

fn set_key(schema: &str, key: &str, uri: &str) -> Result<(), Box<dyn std::error::Error>> {
    let status = Command::new("gsettings")
        .args(["set", schema, key, uri])
        .status()?;

    if !status.success() {
        return Err(format!("gsettings failed to set {schema} {key}").into());
    }
    Ok(())
}

pub fn wall_set(
    path: &Path,
    desktop_env: &str,
    backend_override: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let abs_path = std::fs::canonicalize(path)?;
    let image_path = abs_path.to_str().ok_or("Invalid path")?;
    let uri = format!("file://{image_path}");

    let selector = match backend_override {
        "gnome" | "budgie" | "cinnamon" => backend_override,
        _ => desktop_env,
    };

    let target = if selector.contains("cinnamon") {
        GSettingsTarget::Cinnamon
    } else if selector.contains("budgie") || selector.contains("gnome") {
        GSettingsTarget::GnomeLike
    } else {
        return Err(format!(
            "gsettings detected, but desktop '{}' is not mapped in gsettings backend",
            desktop_env
        )
        .into());
    };

    match target {
        GSettingsTarget::GnomeLike => {
            set_key("org.gnome.desktop.background", "picture-uri", &uri)?;
            set_key("org.gnome.desktop.background", "picture-uri-dark", &uri)?;
        }
        GSettingsTarget::Cinnamon => {
            set_key("org.cinnamon.desktop.background", "picture-uri", &uri)?;
        }
    }

    Ok(())
}
