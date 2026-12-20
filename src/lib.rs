pub mod backends;
pub mod config;

use config::{format_error, green};
use rand::distr::weighted::WeightedIndex;
use rand::distr::Distribution;
use rand::seq::IndexedRandom;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Serialize, Deserialize, Default)]
pub struct History {
    pub recent: Vec<PathBuf>,
    #[serde(default)]
    pub paused: bool,
}

pub fn wall_name_parts(path: &Path) -> (String, String) {
    let dir_name = path
        .parent()
        .and_then(|p| p.file_name())
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    let img_name = path
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned();
    (dir_name, img_name)
}

fn hist_file_path() -> PathBuf {
    dirs::home_dir()
        .unwrap()
        .join(".local")
        .join("state")
        .join("wall_shuff")
        .join("history.toml")
}

fn hist_load(hist_path: &Path) -> History {
    fs::read_to_string(hist_path)
        .ok()
        .and_then(|content| toml::from_str(&content).ok())
        .unwrap_or_default()
}

/* Print history to console. Useful for checking the last n images used, */
/* or if history is paused */
pub fn hist_show() -> Result<(), Box<dyn std::error::Error>> {
    let hist_path = hist_file_path();
    if !hist_path.exists() {
        return Err(format_error(
            &format!(
                "History file does not exist: '{}",
                green(hist_path.display())
            ),
            &format!("Run {} first to generate history.", green("wall_shuff")),
        )
        .into());
    }

    let content = fs::read_to_string(&hist_path)?;
    print!("\n{content}");
    Ok(())
}

/* Shows the current wallpaper name & the dir it is from */
pub fn hist_current() -> Result<(), Box<dyn std::error::Error>> {
    let history_path = hist_file_path();
    let history = hist_load(&history_path);

    let current_path = history.recent.last().ok_or_else(|| {
        format_error(
            "No current wallpaper found in history",
            &format!(
                "Run {} to set a wallpaper or check '{}'.",
                green("wall_shuff"),
                green(history_path.display())
            ),
        )
    })?;

    let (dir_name, img_name) = wall_name_parts(current_path);
    println!(
        "\n    ---Directory---\n    {}\n\n    ---Image---\n    {}",
        green(dir_name),
        green(img_name)
    );
    Ok(())
}

pub fn hist_pause() -> Result<(), Box<dyn std::error::Error>> {
    let hist_path = hist_file_path();
    let mut history = hist_load(&hist_path);

    if history.paused {
        println!(
            "{}: history is already paused. Run {} to resume.",
            config::note_tag(),
            green("wall_shuff -H resume")
        );
        return Ok(());
    }

    if let Some(parent) = hist_path.parent() {
        fs::create_dir_all(parent)?;
    }

    history.paused = true;
    fs::write(&hist_path, toml::to_string_pretty(&history)?)?;
    println!("Pausing history...");
    Ok(())
}

pub fn hist_resume() -> Result<(), Box<dyn std::error::Error>> {
    let hist_path = hist_file_path();
    let mut history = hist_load(&hist_path);

    if !history.paused {
        println!("{}: history is already active.", config::note_tag(),);
        return Ok(());
    }

    if let Some(parent) = hist_path.parent() {
        fs::create_dir_all(parent)?;
    }

    history.paused = false;
    fs::write(&hist_path, toml::to_string_pretty(&history)?)?;
    println!("Resuming history...");
    Ok(())
}

/* Generates a config.toml in $XDG_CONFIG_HOME/wall_shuff/config.toml. */
/* Weights for each dir inside the walls_dir are discovered and added for you */
pub fn config_gen(wc_daemon: Option<&str>) -> Result<(), Box<dyn std::error::Error>> {
    let home_dir = dirs::home_dir().unwrap();

    let config_path = home_dir
        .join(".config")
        .join(".wall_shuff")
        .join(".config.toml");

    config::config_create(&config_path, get_wall_dirs_list, &home_dir, wc_daemon)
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

    let mut app_config = if config_path.exists() {
        config::config_load(&config_path, &home_dir)?
    } else {
        config::config_load_default(&home_dir)?
    };

    if let Some(daemon) = wc_daemon {
        app_config.wc_daemon = daemon.to_string();
    }

    let walls_root = config::expand_path(&app_config.walls_dir, &home_dir);
    let wall_dirs = get_wall_dirs_list(&walls_root)?;

    let hist_root = home_dir.join(".local").join("state").join("wall_shuff");
    let hist_path = hist_root.join("history.toml");

    if !hist_root.exists() {
        fs::create_dir_all(&hist_root)?;
    }

    let mut rng = rand::rng();
    let fallback_weight = if app_config.weights.is_empty() {
        1.0
    } else {
        0.0
    };
    let mut weights = Vec::with_capacity(wall_dirs.len());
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
                weights.push(fallback_weight);
                if !app_config.weights.is_empty() {
                    unknown_dirs.push(dir_name);
                }
            }
        }
    }

    if !unknown_dirs.is_empty() {
        eprintln!(
            "{}: Unconfigured dir(s) in '{}': {}.\nRun `{}` or add manually to {}.",
            config::warn_tag(),
            green(walls_root.display()),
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

    let mut history = hist_load(&hist_path);

    let fresh_options: Vec<PathBuf> = entries
        .iter()
        .filter(|p| !history.recent.contains(p))
        .cloned()
        .collect();

    let wall = if !fresh_options.is_empty() {
        fresh_options.choose(&mut rng).unwrap().clone()
    } else {
        if !history.paused {
            history.recent.clear();
        }
        entries.choose(&mut rng).unwrap().clone()
    };

    if !history.paused {
        if history.recent.len() >= app_config.history_limit {
            history.recent.remove(0);
        }
        history.recent.push(wall.clone());
        fs::write(&hist_path, toml::to_string_pretty(&history)?)?;
    }

    backends::wall_set(&wall, &app_config)?;

    Ok(())
}
