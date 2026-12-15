use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Clone, PartialEq, Debug)]
enum RotationInterval {
    Hourly,
    Daily,
    Weekly,
}

fn get_next_trigger_time(interval: &RotationInterval) -> chrono::DateTime<chrono::Local> {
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
    history_paused: Arc<Mutex<bool>>,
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

        let paused = *self.history_paused.lock().unwrap();
        let paused_store = Arc::clone(&self.history_paused);

        let history_toggle_item = StandardItem {
            label: if paused {
                "* History Paused".into()
            } else {
                "Pause History".into()
            },
            activate: Box::new(move |_: &mut Self| {
                if let Ok(mut state) = paused_store.lock() {
                    if *state {
                        if let Err(e) = wall_shuff::hist_resume() {
                            eprintln!("Error resuming history: {}", e);
                            return;
                        }
                        *state = false;
                    } else {
                        if let Err(e) = wall_shuff::hist_pause() {
                            eprintln!("Error pausing history: {}", e);
                            return;
                        }
                        *state = true;
                    }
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
                            eprintln!("Error generating config: {}", e);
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
                            eprintln!("Error updating config: {}", e);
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
            history_toggle_item.into(),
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
    let current_interval = Arc::new(Mutex::new(RotationInterval::Daily));
    let history_paused = Arc::new(Mutex::new(false));

    let tray = WallShuffTray {
        selected_interval: Arc::clone(&current_interval),
        history_paused: Arc::clone(&history_paused),
    };

    let service = ksni::TrayService::new(tray);
    let _handle = service.handle();
    service.spawn();

    let mut last_interval = current_interval.lock().unwrap().clone();
    let mut next_trigger_time = get_next_trigger_time(&last_interval);

    loop {
        std::thread::sleep(Duration::from_secs(1));

        let active_preset = current_interval.lock().unwrap().clone();

        if active_preset != last_interval {
            last_interval = active_preset.clone();
            next_trigger_time = get_next_trigger_time(&active_preset);
            println!("Interval changed to {:?}", active_preset);
        }

        if chrono::Local::now() >= next_trigger_time {
            next_trigger_time = get_next_trigger_time(&active_preset);

            if let Err(e) = wall_shuff::run_shuffle() {
                eprintln!("Error during scheduled shuffle: {}", e);
            }
        }
    }
}
