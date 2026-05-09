use std::fs;

use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    batteries: Vec<String>,
    ac_config: GeneralConfig,
    battery_config: GeneralConfig,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct GeneralConfig {
    refresh_rate: f32,
    blur: Option<bool>,
    noctalia_preformance_mode: Option<bool>,
}

fn config_file() -> Result<String> {
    let xdg_dirs = xdg::BaseDirectories::with_prefix("power_status_manager");

    match xdg_dirs.find_config_file("config.toml") {
        Some(path) => fs::read_to_string(path).map_err(|e| anyhow::anyhow!(e)),
        None => Err(anyhow::anyhow!("Config file not found")),
    }
}

pub fn load_config() -> Result<Config> {
    tracing::info!("Loading config");
    let config = config_file().inspect_err(|e| tracing::error!("{}", e))?;

    toml::from_str(&config).map_err(|e| anyhow::anyhow!(e))
}
