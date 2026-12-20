use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AppConfig {
    pub de_backend: String,
    pub wc_daemon: String,
    pub history_limit: usize,

    #[serde(default = "default_walls_dir")]
    pub walls_dir: String,

    #[serde(default)]
    pub weights: HashMap<String, f64>,
}

fn default_walls_dir() -> String {
    "~/Pictures/Wallpapers".to_string()
}

pub fn expand_path(raw_path: &str, home_dir: &Path) -> PathBuf {
    if raw_path == "~" || raw_path == "$HOME" {
        home_dir.to_path_buf()
    } else if let Some(rest) = raw_path.strip_prefix("~/") {
        home_dir.join(rest)
    } else if let Some(rest) = raw_path.strip_prefix("$HOME/") {
        home_dir.join(rest)
    } else {
        PathBuf::from(raw_path)
    }
}

/* Colors */
const BOLD_RED: &str = "\x1b[1;31m";
const YELLOW: &str = "\x1b[33m";
const BOLD_BLUE: &str = "\x1b[1;34m";
const GREEN: &str = "\x1b[32m";
const RESET: &str = "\x1b[0m";

/* Loads default config, resolving the constant writes to config.toml */
/* and providing a basic configuration for every user */
pub const CONFIG_DEFAULT: &str = "/usr/local/share/wall_shuff/default.toml";

pub fn config_load_default(home_dir: &Path) -> Result<AppConfig, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(CONFIG_DEFAULT)?;
    let mut config = toml::from_str::<AppConfig>(&content)?;
    config.walls_dir = expand_path(&config.walls_dir, home_dir)
        .to_string_lossy()
        .into_owned();
    Ok(config)
}
/* Message templates */
pub fn err_tag() -> String {
    format!("{BOLD_RED}ERROR{RESET}")
}

pub fn warn_tag() -> String {
    format!("{YELLOW}WARNING{RESET}")
}

pub fn note_tag() -> String {
    format!("{BOLD_BLUE}NOTE{RESET}")
}

pub fn green(val: impl std::fmt::Display) -> String {
    format!("{GREEN}{val}{RESET}")
}

pub fn format_error(summary: &str, details: &str) -> String {
    format!("{}: {summary}:\n\n{details}", err_tag())
}

pub fn normalize_wc_daemon(raw: &str) -> Result<String, Box<dyn std::error::Error>> {
    match raw.trim().to_lowercase().as_str() {
        "dux-shell" => Ok("dux-shell".to_string()),
        "noctalia" => Ok("noctalia".to_string()),
        "awww" => Ok("awww".to_string()),
        "wpaperd" => Ok("wpaperd".to_string()),
        _ => Err(format_error(
            &format!("Unsupported wc_daemon '{}'", green(raw)),
            "Supported choices:\n   dux-shell,\n   noctalia,\n   awww,\n wpaperd",
        )
        .into()),
    }
}

pub fn config_update(
    config_path: &Path,
    dir_loader: impl FnOnce(&Path) -> Result<Vec<PathBuf>, Box<dyn std::error::Error>>,
    home_dir: &Path,
) -> Result<(), Box<dyn std::error::Error>> {
    if !config_path.exists() {
        return Err(format_error(
            &format!(
                "Config file does not exist: '{}'",
                green(config_path.display())
            ),
            &format!(
                "Run {} first to generate a default config.",
                green("wall_shuff")
            ),
        )
        .into());
    }

    let content = fs::read_to_string(config_path)?;
    let mut config = toml::from_str::<AppConfig>(&content)?;
    let root_path = expand_path(&config.walls_dir, home_dir);
    let dirs = dir_loader(&root_path)?;

    let mut added = Vec::new();
    for dir_path in dirs {
        if let Some(filename) = dir_path.file_name() {
            let dir_name = filename.to_string_lossy().into_owned();
            if !config.weights.contains_key(&dir_name) {
                config.weights.insert(dir_name.clone(), 0.0);
                added.push(dir_name);
            }
        }
    }

    if added.is_empty() {
        println!(
            "No new directories found in '{}'. '{}' is already up to date.",
            green(root_path.display()),
            green(config_path.display())
        );
        return Ok(());
    }

    added.sort();
    let toml_string = format_config_toml(&config);
    fs::write(config_path, toml_string)?;

    println!(
        "Added {} new directory weight(s) to '{}' with default weight {}:",
        green(added.len()),
        green(config_path.display()),
        green("0.0")
    );
    for name in added {
        println!("   {} = 0.0", green(name));
    }
    println!(
        "\nSet your preferred weights under {} in '{}'.",
        green("[weights]"),
        green(config_path.display())
    );

    Ok(())
}

/* Print config.toml to console for quickly checking */
pub fn config_show(config_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    if !config_path.exists() {
        return Err(format_error(
            &format!(
                "Config file does not exist: '{}'",
                green(config_path.display())
            ),
            &format!(
                "Run {} first to generate a default config.",
                green("wall_shuff")
            ),
        )
        .into());
    }

    let content = fs::read_to_string(config_path)?;
    print!("\n{content}");
    Ok(())
}

pub fn config_edit(config_path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    if !config_path.exists() {
        return Err(format_error(
            &format!("Config not found: '{}'", green(config_path.display())),
            &format!(
                "Run {} first to generate a default config.",
                green("wall_shuff [-c/--config] gen")
            ),
        )
        .into());
    }

    let editor = std::env::var("EDITOR")
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .ok_or_else(|| {
            format_error(
                &format!("{} environment variable is not set", green("$EDITOR")),
                &format!(
                    "Set {} (for example, {} or {}) before running {}.",
                    green("$EDITOR"),
                    green("export EDITOR=nvim"),
                    green("export EDITOR=nano"),
                    green("wall_shuff --config edit")
                ),
            )
        })?;

    let status = Command::new(&editor).arg(config_path).status()?;
    if !status.success() {
        return Err(format_error(
            &format!(
                "Editor '{}' exited with status {}",
                green(&editor),
                green(status)
            ),
            &format!(
                "Check '{}' manually or verify your {} configuration.",
                green(config_path.display()),
                green("EDITOR")
            ),
        )
        .into());
    }

    Ok(())
}

fn build_default_config(available_genres: &[PathBuf], wc_daemon: Option<&str>) -> AppConfig {
    let mut weights = HashMap::new();
    for path in available_genres {
        if let Some(filename) = path.file_name() {
            let dir_name = filename.to_string_lossy().into_owned();
            weights.insert(dir_name, 1.0);
        }
    }

    AppConfig {
        de_backend: "auto".to_string(),
        wc_daemon: wc_daemon.unwrap_or("N/A").to_string(),
        history_limit: 7,
        walls_dir: default_walls_dir(),
        weights,
    }
}

fn format_config_toml(config: &AppConfig) -> String {
    let mut weights_toml_buffer = String::new();
    for (dir_name, weight) in &config.weights {
        weights_toml_buffer.push_str(&format!("\"{}\" = {:.1}\n", dir_name, weight));
    }

    format!(
        "# wall_shuff Configuration\n\n\
         # Root directory containing wallpaper sub-directories.\n\
         # Supports \"~\" path expansion.\n\
         walls_dir = \"{}\"\n\n\
         # Desktop backend setting. Choices: \"auto\", \"gnome\", \"kde\", \"cinnamon\", \"budgie\"\n\
         # \"auto\" resolves dynamically using \"$XDG_CURRENT_DESKTOP\".\n\
         # Set to \"auto\" by default.\n\
         de_backend = \"{}\"\n\n\
         # Wallpaper Daemon for wayland compositors. Used if de_backend resolves to a WC.\n\
         # Supported choices: \"dux-shell\", \"noctalia\", \"awww\", \"wpaperd\" \"N/A\"\n\
         wc_daemon = \"{}\"\n\n\
         history_limit = {}\n\n\
         [weights]\n\
         # Discovered wallpaper dirs. Increase the value to make a choice more frequent.\n\
         # A weight of 0 will disable a dir from being selected.\n\
         {}",
        config.walls_dir,
        config.de_backend,
        config.wc_daemon,
        config.history_limit,
        weights_toml_buffer
    )
}

pub fn config_load(
    config_path: &Path,
    home_dir: &Path,
) -> Result<AppConfig, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(config_path)?;
    let mut config = toml::from_str::<AppConfig>(&content)?;
    config.walls_dir = expand_path(&config.walls_dir, home_dir)
        .to_string_lossy()
        .into_owned();
    Ok(config)
}
pub fn config_create(
    config_path: &Path,
    dir_loader: impl FnOnce(&Path) -> Result<Vec<PathBuf>, Box<dyn std::error::Error>>,
    home_dir: &Path,
    initial_wc_daemon: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    if config_path.exists() {
        return Err(format_error(
            &format!("config already exists: '{}'", green(config_path.display())),
            &format!(
                "Use {} to inspect it, {} to edit it\n or {} to add new dir weights.",
                green("wall_shuff -c show"),
                green("wall_shuff -c edit"),
                green("wall_shuff -c update")
            ),
        )
        .into());
    }

    let default_root = expand_path(&default_walls_dir(), home_dir);
    let wall_dirs = dir_loader(&default_root)?;
    let config = build_default_config(&wall_dirs, initial_wc_daemon);
    let toml_string = format_config_toml(&config);

    if let Some(parent) = config_path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(config_path, toml_string)?;

    println!("Config generated at '{}'.", green(config_path.display()));
    Ok(())
}
