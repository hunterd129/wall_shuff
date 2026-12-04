use std::process;

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let mut wc_daemon: Option<String> = None;

    while let Some(arg) = args.next() {
        if arg == "--wc-daemon" {
            let val = args.next().ok_or("--wc-daemon requires a daemon name")?;
            wc_daemon = Some(wall_shuff::config::normalize_wc_daemon(&val)?);
        } else if let Some(val) = arg.strip_prefix("--wc-daemon=") {
            wc_daemon = Some(wall_shuff::config::normalize_wc_daemon(val)?);
        } else {
            return Err(format!("Unknown argument: {}", arg).into());
        }
    }

    wall_shuff::run_shuff_with_daemon(wc_daemon.as_deref())
}

fn main() {
    if let Err(err) = run() {
        eprintln!("{err}");
        process::exit(1);
    }
}
