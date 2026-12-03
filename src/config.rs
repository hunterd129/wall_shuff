use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct AppConfig {
    pub de_backend: String,
    pub wc_daemon: String,
    pub history_limit: usize,

    #[serde(default)]
    pub weights: HashMap<String, f64>,

    #[serde(default)]
    pub kde: KdeConfig,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct KdeConfig {
    #[serde(default = "default_true")]
    pub lockscreen_support: bool,
}

fn default_true() -> bool {
    true
}

impl Default for KdeConfig {
    fn default() -> Self {
        Self {
            lockscreen_support: true,
        }
    }
}

fn build_default_config(available_genres: &[PathBuf]) -> AppConfig {
    let mut weights = HashMap::new();
    for path in available_genres {
        if let Some(filename) = path.file_name() {
            let dir_name = filename.to_string_lossy().into_owned();
            weights.insert(dir_name, 1.0);
        }
    }

    AppConfig {
        de_backend: "auto".to_string(),
        wc_daemon: "N/A".to_string(),
        history_limit: 7,
        weights,
        kde: KdeConfig::default(),
    }
}

fn format_config_toml(config: &AppConfig) -> String {
    let mut weights_toml_buffer = String::new();
    for (dir_name, weight) in &config.weights {
        weights_toml_buffer.push_str(&format!("\"{}\" = {:.1}\n", dir_name, weight));
    }

    format!(
        "# Wallpaper Shuffler Configuration\n\n\
         # Desktop backend setting. Choices: \"auto\", \"gnome\", \"kde\", \"N/A\"\n\
         # \"auto\" resolves dynamically using $XDG_CURRENT_DESKTOP on Linux.\n\
         # Set to \"auto\" by default.\n\
         de_backend = \"{}\"\n\n\
         # Wallpaper Daemon for wayland compositors. Used if de_backend resolves to a WC.\n\n\
         # Supported choices: \"dux-shell\", \"noctalia\", \"swaybg\", \"awww\", \"N/A\"\n\
         wc_daemon = \"{}\"\n\n\
         history_limit = {}\n\n\
         [kde]\n\
         # Sync the lock screen background with your desktop background\n\
         # set to true by default\n\
         lockscreen_support = {}\n\n\
         [weights]\n\
         # Discovered wallpaper dirs. Increase the value to make a choice more frequent.\n\
         # A weight of 0 will disable a dir from being selected.\n\
         {}",
        config.de_backend,
        config.wc_daemon,
        config.history_limit,
        config.kde.lockscreen_support,
        weights_toml_buffer
    )
}

pub fn load_or_create_config(config_path: &Path, available_genres: &[PathBuf]) -> AppConfig {
    if config_path.exists() {
        if let Ok(content) = fs::read_to_string(config_path) {
            if let Ok(config) = toml::from_str::<AppConfig>(&content) {
                return config;
            }
        }
    }

    let config = build_default_config(available_genres);
    let toml_string = format_config_toml(&config);

    if let Some(parent) = config_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(config_path, toml_string);

    config
}
