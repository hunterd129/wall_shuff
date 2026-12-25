use ksni::blocking::TrayMethods;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Clone, PartialEq, Debug)]
enum RotationInterval {
    Hourly,
    Daily,
    Weekly,
}

static HIST_SIGNALED: AtomicBool = AtomicBool::new(false);

extern "C" fn handle_sigusr1(_sig: libc::c_int) {
    HIST_SIGNALED.store(true, Ordering::SeqCst);
}

fn install_hist_signal_handler() {
    unsafe {
        let mut sa: libc::sigaction = std::mem::zeroed();
        sa.sa_sigaction = handle_sigusr1 as *const () as usize;
        sa.sa_flags = libc::SA_RESTART;
        libc::sigemptyset(&mut sa.sa_mask);
        libc::sigaction(libc::SIGUSR1, &sa, std::ptr::null_mut());
    }
}

fn pid_file_path() -> Option<PathBuf> {
    std::env::var_os("XDG_RUNTIME_DIR")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .map(|dir| dir.join("wall_shuffd.pid"))
}

struct PidGuard(Option<PathBuf>);

impl PidGuard {
    fn acquire() -> Self {
        let Some(path) = pid_file_path() else {
            return Self(None);
        };
        let _ = fs::write(&path, format!("{}\n", std::process::id()));
        Self(Some(path))
    }
}

impl Drop for PidGuard {
    fn drop(&mut self) {
        if let Some(path) = &self.0 {
            let _ = fs::remove_file(path);
        }
    }
}

fn strip_ansi(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();

    while let Some(c) = chars.next() {
        if c == '\x1b' && chars.peek() == Some(&'[') {
            chars.next();
            while let Some(&next) = chars.peek() {
                chars.next();
                if next.is_ascii_alphabetic() {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }

    out
}

fn notify_err(summary: &str, err: &dyn std::fmt::Display) {
    let raw = err.to_string();
    eprintln!("{raw}");

    let plain = strip_ansi(&raw);
    let notif_body = plain.lines().next().unwrap_or(plain.as_str()).trim();

    let _ = notify_rust::Notification::new()
        .summary(summary)
        .body(notif_body)
        .appname("Wall Shuff")
        .icon("/usr/local/share/icons/wall_shuff/wall_shuff-error.svg")
        .timeout(5000)
        .show();
}

fn trigger_time_get_next(interval: &RotationInterval) -> chrono::DateTime<chrono::Local> {
    use chrono::{Duration as ChronoDuration, Local, LocalResult, Timelike};

    let now = Local::now();

    match interval {
        RotationInterval::Hourly => {
            let top_of_the_hour = now
                .with_minute(0)
                .and_then(|dt| dt.with_second(0))
                .and_then(|dt| dt.with_nanosecond(0));

            match top_of_the_hour {
                Some(dt) => dt + ChronoDuration::hours(1),
                None => now + ChronoDuration::hours(1),
            }
        }
        RotationInterval::Daily => {
            let tomorrow = (now.date_naive() + chrono::Days::new(1))
                .and_hms_opt(0, 0, 0)
                .unwrap();

            match tomorrow.and_local_timezone(Local) {
                LocalResult::Single(dt) => dt,
                _ => now + ChronoDuration::days(1),
            }
        }
        RotationInterval::Weekly => now + ChronoDuration::weeks(1),
    }
}

struct WallShuffTray {
    selected_interval: Arc<Mutex<RotationInterval>>,
    hist_paused: Arc<Mutex<bool>>,
}

impl ksni::Tray for WallShuffTray {
    fn id(&self) -> String {
        "com.github.wall_shuff".into()
    }

    fn category(&self) -> ksni::Category {
        ksni::Category::ApplicationStatus
    }

    fn icon_name(&self) -> String {
        "/usr/local/share/icons/wall_shuff/wall_shuff-shuffle.svg".into()
    }

    fn title(&self) -> String {
        "Wall Shuff".into()
    }

    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        use ksni::menu::*;

        let current = self.selected_interval.lock().unwrap().clone();
        let selected_interval = Arc::clone(&self.selected_interval);

        let paused = wall_shuff::hist_toml_state();
        if let Ok(mut guard) = self.hist_paused.lock() {
            *guard = paused;
        }
        let paused_store = Arc::clone(&self.hist_paused);

        let hist_toggle_item = StandardItem {
            label: if paused {
                "Resume History".into()
            } else {
                "Pause History".into()
            },
            activate: Box::new(move |_: &mut Self| {
                let res = if paused {
                    wall_shuff::hist_resume()
                } else {
                    wall_shuff::hist_pause()
                };
                if let Err(e) = res {
                    notify_err("Wall Shuff: hist Error", &e);
                    return;
                }

                if let Ok(mut state) = paused_store.lock() {
                    *state = wall_shuff::hist_toml_state();
                }
            }),
            ..Default::default()
        };

        let config_submenu = SubMenu {
            label: "Configuration".into(),
            submenu: vec![
                StandardItem {
                    label: "Generate Config".into(),
                    activate: Box::new(|_: &mut Self| {
                        let home_dir = dirs::home_dir().unwrap();
                        let config_path = home_dir
                            .join(".config")
                            .join("wall_shuff")
                            .join("config.toml");
                        if let Err(e) = wall_shuff::config::config_create(
                            &config_path,
                            wall_shuff::get_wall_dirs_list,
                            &home_dir,
                            None,
                        ) {
                            notify_err("Wall Shuff: Config Error", &e);
                        }
                    }),
                    ..Default::default()
                }
                .into(),
                StandardItem {
                    label: "Update Config".into(),
                    activate: Box::new(|_: &mut Self| {
                        let home_dir = dirs::home_dir().unwrap();
                        let config_path = home_dir
                            .join(".config")
                            .join("wall_shuff")
                            .join("config.toml");
                        if let Err(e) = wall_shuff::config::config_update(
                            &config_path,
                            wall_shuff::get_wall_dirs_list,
                            &home_dir,
                        ) {
                            notify_err("Wall Shuff: Config Error", &e);
                        }
                    }),
                    ..Default::default()
                }
                .into(),
            ],
            ..Default::default()
        };

        let make_interval_item = |label: &'static str, target: RotationInterval| {
            let selected = current == target;
            let interval_store = Arc::clone(&selected_interval);

            StandardItem {
                label: if selected {
                    format!("* {}", label)
                } else {
                    format!("  {}", label)
                },
                activate: Box::new(move |_| {
                    if let Ok(mut lock) = interval_store.lock() {
                        *lock = target.clone();
                    }
                }),
                ..Default::default()
            }
        };

        vec![
            StandardItem {
                label: "Shuffle Now".into(),
                activate: Box::new(|_| {
                    if let Err(e) = wall_shuff::run_shuffle() {
                        eprintln!("Error shuffling: {}", e);
                    }
                }),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            hist_toggle_item.into(),
            MenuItem::Separator,
            config_submenu.into(),
            MenuItem::Separator,
            SubMenu {
                label: "Rotation Frequency".into(),
                submenu: vec![
                    make_interval_item("Daily (00:00:00)", RotationInterval::Daily).into(),
                    make_interval_item("Hourly", RotationInterval::Hourly).into(),
                    make_interval_item("Weekly", RotationInterval::Weekly).into(),
                    MenuItem::Separator,
                ],
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: "Quit".into(),
                activate: Box::new(|_| {
                    std::process::exit(0);
                }),
                ..Default::default()
            }
            .into(),
        ]
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    install_hist_signal_handler();
    let _pid_guard = PidGuard::acquire();

    let current_interval = Arc::new(Mutex::new(RotationInterval::Daily));
    let hist_paused = Arc::new(Mutex::new(wall_shuff::hist_toml_state()));

    let tray = WallShuffTray {
        selected_interval: Arc::clone(&current_interval),
        hist_paused: Arc::clone(&hist_paused),
    };

    let handle = tray.spawn()?;

    let mut last_interval = current_interval.lock().unwrap().clone();
    let mut trigger_time_next = trigger_time_get_next(&last_interval);

    loop {
        std::thread::sleep(Duration::from_secs(1));

        if HIST_SIGNALED.swap(false, Ordering::SeqCst) {
            let paused = wall_shuff::hist_toml_state();
            if let Ok(mut guard) = hist_paused.lock() {
                *guard = paused;
            }
            handle.update(|_| {});
        }

        let preset_active = current_interval.lock().unwrap().clone();

        if preset_active != last_interval {
            last_interval = preset_active.clone();
            trigger_time_next = trigger_time_get_next(&preset_active);
            println!("Interval changed to {:?}", preset_active);
        }

        if chrono::Local::now() >= trigger_time_next {
            trigger_time_next = trigger_time_get_next(&preset_active);

            if let Err(e) = wall_shuff::run_shuffle() {
                eprintln!("Error during scheduled shuffle: {}", e);
            }
        }
    }
}
