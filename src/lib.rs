pub mod backends;
pub mod config;

use config::{format_error, green};
use rand::distributions::{Distribution, WeightedIndex};
use rand::seq::SliceRandom;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Serialize, Deserialize, Default)]
struct History {
    recent: Vec<PathBuf>,
}

pub fn get_wall_dirs_list(root_path: &Path) -> Result<Vec<PathBuf>, Box<dyn std::error::Error>> {
    if !root_path.exists() {
        return Err(format_error(
            &format!(
                "Wallpaper directory does not exist: '{}'",
                green(root_path.display())
            ),
            &format!(
                "Update '{}' in '{}' or create the directory.",
                green("walls_dir"),
                green("~/.config/wall_shuff/config.toml")
            ),
        )
        .into());
    }

    if !root_path.is_dir() {
        return Err(format_error(
            &format!(
                "Wallpaper path is not a directory: '{}'",
                green(root_path.display())
            ),
            &format!(
                "Update '{}' in '{}'.",
                green("walls_dir"),
                green("~/.config/wall_shuff/config.toml")
            ),
        )
        .into());
    }

    let wall_dirs: Vec<PathBuf> = fs::read_dir(root_path)?
        .filter_map(|res| res.ok())
        .map(|e| e.path())
        .filter(|path| path.is_dir())
        .collect();

    if wall_dirs.is_empty() {
        return Err(format_error(
            &format!("No directories found in '{}'", green(root_path.display())),
            &format!(
                "Add at least one subdirectory inside '{}'\nor update '{}' in '{}'.",
                green(root_path.display()),
                green("walls_dir"),
                green("~/.config/wall_shuff/config.toml")
            ),
        )
        .into());
    }

    Ok(wall_dirs)
}

pub fn run_shuffle() -> Result<(), Box<dyn std::error::Error>> {
    run_shuff_with_daemon(None)
}

pub fn run_shuff_with_daemon(wc_daemon: Option<&str>) -> Result<(), Box<dyn std::error::Error>> {
    let home_dir = dirs::home_dir().unwrap();

    let config_path = home_dir
        .join(".config")
        .join("wall_shuff")
        .join("config.toml");

    let (app_config, wall_dirs) =
        config::load_or_create_config(&config_path, get_wall_dirs_list, &home_dir, wc_daemon)?;

    let history_root = home_dir.join(".local").join("state").join("wall_shuff");
    let history_path = history_root.join("history.toml");

    if !history_root.exists() {
        fs::create_dir_all(&history_root)?;
    }

    let mut rng = rand::thread_rng();
    let mut weights = Vec::new();
    let mut unknown_dirs = Vec::new();

    for dir_path in &wall_dirs {
        let dir_name = dir_path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();

        match app_config.weights.get(&dir_name) {
            Some(&weight) => weights.push(weight),
            None => {
                weights.push(0.0);
                unknown_dirs.push(dir_name);
            }
        }
    }

    if !unknown_dirs.is_empty() {
        let parent_display = wall_dirs
            .first()
            .and_then(|p| p.parent())
            .map(|p| p.display().to_string())
            .unwrap_or_else(|| app_config.walls_dir.clone());

        eprintln!(
            "{}: unconfigured dir(s) in '{}': {}.\nrun `{}` or add manually to {}.",
            config::warn_tag(),
            green(parent_display),
            unknown_dirs
                .iter()
                .map(|d| format!("'{}'", green(d)))
                .collect::<Vec<_>>()
                .join(", "),
            green("wall_shuff --config update"),
            green("[weights]"),
        );
    }

    let total_weight: f64 = weights.iter().sum();

    let wall_dir = if total_weight > 0.0 {
        let dist = WeightedIndex::new(&weights)?;
        &wall_dirs[dist.sample(&mut rng)]
    } else {
        wall_dirs.choose(&mut rng).ok_or_else(|| {
            format!(
                "{}: Wall directories list was unexpectedly empty.",
                config::err_tag()
            )
        })?
    };

    let entries: Vec<PathBuf> = WalkDir::new(wall_dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_file())
        .map(|e| e.path().to_owned())
        .collect();

    if entries.is_empty() {
        return Err(format!(
            "{}: No images found in chosen directory '{}'.",
            config::err_tag(),
            green(wall_dir.display())
        )
        .into());
    }

    let mut history: History = fs::read_to_string(&history_path)
        .ok()
        .and_then(|content| toml::from_str(&content).ok())
        .unwrap_or_default();

    let fresh_options: Vec<PathBuf> = entries
        .iter()
        .filter(|p| !history.recent.contains(p))
        .cloned()
        .collect();

    let wall = if !fresh_options.is_empty() {
        fresh_options.choose(&mut rng).unwrap().clone()
    } else {
        history.recent.clear();
        entries.choose(&mut rng).unwrap().clone()
    };

    if history.recent.len() >= app_config.history_limit {
        history.recent.remove(0);
    }
    history.recent.push(wall.clone());
    fs::write(&history_path, toml::to_string_pretty(&history)?)?;

    backends::set_wallpaper(&wall, &app_config)?;

    Ok(())
}
