use anyhow::{Context, Result};
use notify::{Event, RecursiveMode, Watcher};
use serde::{Deserialize, Serialize};
use std::{
    fs::{self, File},
    path::PathBuf,
    sync::mpsc,
};

use crate::service::PowerState;

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Config {
    pub battery: String,
    pub output: String,

    pub low_battery_percent: f64,
    pub poll_interval_ms: u32,
    pub debounce_ms: u32,
    pub confirm_interval_ms: u32,

    pub ac_profile: Profile,
    pub battery_profile: Profile,
    pub low_battery_profile: Profile,
}

impl Config {
    pub fn to_profile(&self, state: PowerState) -> Profile {
        match state {
            PowerState::Ac => self.ac_profile.clone(),
            PowerState::Battery => self.battery_profile.clone(),
            PowerState::LowBattery => self.low_battery_profile.clone(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub struct Profile {
    pub resolution: String,
    pub refresh_rate: String,
    pub blur: Option<bool>,
    pub opacity: Option<f32>,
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
    let config =
        config_path().and_then(|p| fs::read_to_string(p).context("Failed to read config file"))?;

    toml::from_str(&config).map_err(|e| anyhow::anyhow!(e))
}

pub fn power_profile_path() -> Result<PathBuf> {
    let xdg_dirs = xdg::BaseDirectories::with_prefix("niri");
    xdg_dirs
        .place_config_file("power-profile.generated.kdl")
        .inspect(|p| {
            if !p.exists() {
                let _ = File::create(p);
            }
        })
        .context("Failed to place kdl file")
}

pub fn watch_config_file(event_tx: mpsc::Sender<crate::Event>) -> Result<()> {
    tracing::info!("Watching config file");

    let (tx, rx) = mpsc::channel::<notify::Result<Event>>();

    let path = config_path()?;
    let mut watcher = notify::recommended_watcher(tx)?;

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
