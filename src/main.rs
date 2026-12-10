use std::process;
use wall_shuff::config::{format_error, green};

enum ConfigAction {
    Update,
    Show,
    Edit,
    Gen,
}

enum HistAction {
    Show,
    Current,
    Pause,
    Resume,
}

fn print_help() {
    println!(
        "{} — Linux wallpaper shuffler\n\n\
         Usage:\n\
            {} [OPTIONS]\n\n\
         Options:\n\
            {} <name>                  Set Wayland daemon on initial config creation\n\
                                           (also supports {} and {})\n\
            {} <subcommand>            Manage configuration ({}, {}, {})\n\
            {} <subcommand>            Manage history & pause state ({}, {}, {}, {})\n\
            {}                         Show this help message,
            {} <subcommand>            Generate configuration",
        green("wall_shuff"),
        green("wall_shuff"),
        green("-w, --wayland-daemon"),
        green("--wc-daemon <name>"),
        green("--wc-daemon=<name>"),
        green("-c, --config"),
        green("update"),
        green("show"),
        green("edit"),
        green("gen"),
        green("-H, --history"),
        green("show"),
        green("current"),
        green("pause"),
        green("resume"),
        green("-h, --help"),
    );
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let mut wc_daemon: Option<String> = None;
    let mut config_action: Option<ConfigAction> = None;
    let mut hist_action: Option<HistAction> = None;

    while let Some(arg) = args.next() {
        if arg == "-h" || arg == "--help" {
            print_help();
            return Ok(());
        } else if arg == "-w" || arg == "--wayland-daemon" || arg == "--wc-daemon" {
            let val = args.next().ok_or_else(|| {
                format_error(
                    &format!("{} requires a daemon name", green(&arg)),
                    &format!(
                        "Pass a daemon name like {} or {}.",
                        green("wall_shuff -w swaybg"),
                        green("wall_shuff --wayland-daemon awww")
                    ),
                )
            })?;
            wc_daemon = Some(wall_shuff::config::normalize_wc_daemon(&val)?);
        } else if let Some(val) = arg
            .strip_prefix("--wayland-daemon=")
            .or_else(|| arg.strip_prefix("--wc-daemon="))
        {
            wc_daemon = Some(wall_shuff::config::normalize_wc_daemon(val)?);
        } else if arg == "-c" || arg == "--config" {
            let subcmd = args.next().ok_or_else(|| {
                format_error(
                    &format!("{} requires a subcommand", green(&arg)),
                    &format!(
                        "Available subcommands:\n   {}\n   {}\n   {}\n  {}",
                        green("update"),
                        green("show"),
                        green("edit"),
                        green("gen")
                    ),
                )
            })?;

            match subcmd.as_str() {
                "update" => config_action = Some(ConfigAction::Update),
                "show" => config_action = Some(ConfigAction::Show),
                "edit" => config_action = Some(ConfigAction::Edit),
                "gen" => config_action = Some(ConfigAction::Gen),
                _ => {
                    return Err(format_error(
                        &format!("Unknown {} subcommand '{}'", green(&arg), green(&subcmd)),
                        &format!(
                            "Supported subcommands:\n   {}\n   {}\n   {}\n  {}",
                            green("update"),
                            green("show"),
                            green("edit"),
                            green("gen")
                        ),
                    )
                    .into());
                }
            }
        } else if arg == "-H" || arg == "--history" {
            let subcmd = args.next().ok_or_else(|| {
                format_error(
                    &format!("{} requires a subcommand", green(&arg)),
                    &format!(
                        "Available subcommands:\n   {}\n   {}\n   {}\n   {}",
                        green("show"),
                        green("current"),
                        green("pause"),
                        green("resume")
                    ),
                )
            })?;

            match subcmd.as_str() {
                "show" => hist_action = Some(HistAction::Show),
                "current" => hist_action = Some(HistAction::Current),
                "pause" => hist_action = Some(HistAction::Pause),
                "resume" => hist_action = Some(HistAction::Resume),
                _ => {
                    return Err(format_error(
                        &format!("Unknown {} subcommand '{}'", green(&arg), green(&subcmd)),
                        &format!(
                            "Supported subcommands:\n   {}\n   {}\n   {}\n   {}",
                            green("show"),
                            green("current"),
                            green("pause"),
                            green("resume")
                        ),
                    )
                    .into());
                }
            }
        } else {
            return Err(format_error(
                &format!("Unknown argument '{}'", green(&arg)),
                &format!(
                    "Supported options:\n   {}\n   {}\n   {}\n   {}",
                    green("-w, --wayland-daemon <name>"),
                    green("-c, --config update|show|edit|gen"),
                    green("-H, --history show|current|pause|resume"),
                    green("-h, --help")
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
            ConfigAction::Gen => wall_shuff::config::config_create(
                &config_path,
                wall_shuff::get_wall_dirs_list,
                &home_dir,
                wc_daemon.as_deref(),
            )?,
        }

        return Ok(());
    }

    if let Some(action) = hist_action {
        match action {
            HistAction::Show => wall_shuff::hist_show()?,
            HistAction::Current => wall_shuff::hist_current()?,
            HistAction::Pause => wall_shuff::hist_pause()?,
            HistAction::Resume => wall_shuff::hist_resume()?,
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
