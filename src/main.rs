use std::process;
use wall_shuff::config::{format_error, green};

enum ConfigAction {
    Update,
    Show,
    Edit,
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let mut wc_daemon: Option<String> = None;
    let mut config_action: Option<ConfigAction> = None;

    while let Some(arg) = args.next() {
        if arg == "--wc-daemon" {
            let val = args.next().ok_or_else(|| {
                format_error(
                    &format!("{} requires a daemon name", green("--wc-daemon")),
                    &format!(
                        "Pass a daemon name like {} or {}.",
                        green("wall_shuff --wc-daemon swaybg"),
                        green("wall_shuff --wc-daemon=awww")
                    ),
                )
            })?;
            wc_daemon = Some(wall_shuff::config::normalize_wc_daemon(&val)?);
        } else if let Some(val) = arg.strip_prefix("--wc-daemon=") {
            wc_daemon = Some(wall_shuff::config::normalize_wc_daemon(val)?);
        } else if arg == "--config" {
            let subcmd = args.next().ok_or_else(|| {
                format_error(
                    &format!("{} requires a subcommand", green("--config")),
                    &format!(
                        "Available subcommands:\n   {}\n   {}\n   {}",
                        green("update"),
                        green("show"),
                        green("edit")
                    ),
                )
            })?;

            match subcmd.as_str() {
                "update" => config_action = Some(ConfigAction::Update),
                "show" => config_action = Some(ConfigAction::Show),
                "edit" => config_action = Some(ConfigAction::Edit),
                _ => {
                    return Err(format_error(
                        &format!(
                            "Unknown {} subcommand '{}'",
                            green("--config"),
                            green(&subcmd)
                        ),
                        &format!(
                            "Supported subcommands:\n   {}\n   {}\n   {}",
                            green("update"),
                            green("show"),
                            green("edit")
                        ),
                    )
                    .into());
                }
            }
        } else {
            return Err(format_error(
                &format!("Unknown argument '{}'", green(&arg)),
                &format!(
                    "Supported options:\n   {}\n   {}",
                    green("--wc-daemon <name>"),
                    green("--config update|show|edit")
                ),
            )
            .into());
        }
    }

    if let Some(action) = config_action {
        let home_dir = dirs::home_dir().unwrap();
        let config_path = home_dir
            .join(".config")
            .join("wall_shuff")
            .join("config.toml");

        match action {
            ConfigAction::Update => wall_shuff::config::config_update(
                &config_path,
                wall_shuff::get_wall_dirs_list,
                &home_dir,
            )?,
            ConfigAction::Show => wall_shuff::config::config_show(&config_path)?,
            ConfigAction::Edit => wall_shuff::config::config_edit(&config_path)?,
        }

        return Ok(());
    }

    wall_shuff::run_shuff_with_daemon(wc_daemon.as_deref())
}

fn main() {
    if let Err(err) = run() {
        eprintln!("{err}");
        process::exit(1);
    }
}
