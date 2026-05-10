use anyhow::Result;
use notify::{Event, RecursiveMode, Watcher};
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf, sync::mpsc};

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Config {
    pub battery: String,
    pub low_battery_percent: f64,
    pub poll_interval_ms: u32,
    pub debounce_ms: u32,
    pub confirm_interval_ms: u32,
    pub ac_profile: Profile,
    pub battery_profile: Profile,
    pub low_battery_profile: Profile,
}

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Profile {
    pub refresh_rate: f32,
    pub blur: Option<bool>,
    pub noctalia_preformance_mode: Option<bool>,
}

fn config_path() -> Result<PathBuf> {
    let xdg_dirs = xdg::BaseDirectories::with_prefix("power_status_manager");
    xdg_dirs
        .find_config_file("config.toml")
        .ok_or_else(|| anyhow::anyhow!("Config file not found"))
}

pub fn load_config() -> Result<Config> {
    tracing::info!("Loading config");
    let config = config_path()
        .and_then(|p| fs::read_to_string(p).map_err(|e| anyhow::anyhow!(e)))
        .inspect_err(|e| tracing::error!("{}", e))?;

    toml::from_str(&config).map_err(|e| anyhow::anyhow!(e))
}

pub fn watch_config_file(event_tx: mpsc::Sender<crate::Event>) -> Result<()> {
    tracing::info!("Watching config file");

    let (tx, rx) = mpsc::channel::<notify::Result<Event>>();

    let mut watcher = notify::recommended_watcher(tx)?;
    let path = config_path()?;

    watcher.watch(path.as_path(), RecursiveMode::Recursive)?;
    for res in rx {
        match res {
            Ok(event) if event.kind.is_modify() => {
                tracing::info!("Config file modified");
                let _ = event_tx.send(crate::Event::ConfigChanged);
            }
            Err(e) => tracing::error!("watch error: {:?}", e),
            _ => {}
        }
    }

    Ok(())
}
