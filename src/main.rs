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
    let usage_cmd = green("wall_shuff");
    let opt_w = green(format!("{:<28}", "-w, --wc-daemon <name>"));
    let opt_c = green(format!("{:<28}", "-c, --config <action>"));
    let opt_help = green(format!("{:<28}", "-H, --history <action>"));
    let opt_h = green(format!("{:<28}", "-h, --help"));

    println!(
        "\nUsage:\n  {usage_cmd} [OPTIONS]\n\n\
         Options:\n  \
           {opt_w}Set wc_daemon on initial config creation\n  \
           {opt_c}Manage config (update, show, edit, gen)\n  \
           {opt_help}Manage history (show, current, pause, resume)\n  \
           {opt_h}Show this help message\n\n\
         Examples:\n  \
           {usage_cmd} -w awww -c gen\n  \
           {usage_cmd} -c update\n  \
           {usage_cmd} -H current"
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
        } else if arg == "-w" || arg == "--wc-daemon" {
            let val = args.next().ok_or_else(|| {
                format_error(
                    &format!("{} requires a daemon name", green(&arg)),
                    &format!(
                        "Pass a wc_daemon name like {} or {}.",
                        green("wall_shuff -w awww"),
                        green("wall_shuff --wc-daemon dux-shell")
                    ),
                )
            })?;
            wc_daemon = Some(wall_shuff::config::normalize_wc_daemon(&val)?);
        } else if arg == "-c" || arg == "--config" {
            let subcmd = args.next().ok_or_else(|| {
                format_error(
                    &format!("{} requires a sub-cmd", green(&arg)),
                    &format!(
                        "Available sub-cmds:\n   {}\n   {}\n   {}\n  {}",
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
                        &format!("Unknown {} sub-cmd: '{}'", green(&arg), green(&subcmd)),
                        &format!(
                            "Supported sub-cmds:\n   {}\n   {}\n   {}\n  {}",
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
                    &format!("{} requires a sub-cmd", green(&arg)),
                    &format!(
                        "Available sub-cmds:\n   {}\n   {}\n   {}\n   {}",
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
                        &format!("Unknown {} sub-cmd: '{}'", green(&arg), green(&subcmd)),
                        &format!(
                            "Supported sub-cmds:\n   {}\n   {}\n   {}\n   {}",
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
                &format!("Unknown arg '{}'", green(&arg)),
                &format!(
                    "Supported args:\n   {}\n   {}\n   {}\n   {}",
                    green("-w, --wc-daemon <name>"),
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
