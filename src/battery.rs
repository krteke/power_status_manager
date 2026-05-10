use std::{fs, path::PathBuf};

use anyhow::Result;

use crate::configs::Config;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatteryState {
    Charging,
    Discharging,
    Full,
    NotCharging,
    Unknown,
}

impl From<&str> for BatteryState {
    fn from(value: &str) -> Self {
        match value {
            "Charging" => BatteryState::Charging,
            "Discharging" => BatteryState::Discharging,
            "Full" => BatteryState::Full,
            "Not charging" => BatteryState::NotCharging,
            _ => BatteryState::Unknown,
        }
    }
}

#[derive(Debug)]
pub struct BatterySample {
    pub percent: f64,
    pub state: BatteryState,
}

#[derive(Debug, PartialEq)]
pub struct StatusPaths {
    pub energy_now: PathBuf,
    pub energy_full: PathBuf,
    pub status: PathBuf,
}

impl StatusPaths {
    pub fn scan_power_supply(&self) -> Result<BatterySample> {
        let energy_now = fs::read_to_string(&self.energy_now)?
            .trim()
            .parse::<u64>()?;
        let energy_full = fs::read_to_string(&self.energy_full)?
            .trim()
            .parse::<u64>()?;
        let status = fs::read_to_string(&self.status)?;

        tracing::debug!(
            "energy_now: {}, energy_full: {}, status: {}",
            energy_now,
            energy_full,
            status
        );

        let percent = (energy_now as f64 / energy_full as f64) * 100.0;
        let state = BatteryState::from(status.trim());

        Ok(BatterySample { percent, state })
    }
}

const POWER_SUPPLY_PATH: &str = "/sys/class/power_supply";

pub fn power_supply_paths(config: &Config) -> StatusPaths {
    let base_path = PathBuf::from(POWER_SUPPLY_PATH).join(&config.battery);

    StatusPaths {
        energy_now: base_path.join("energy_now"),
        energy_full: base_path.join("energy_full"),
        status: base_path.join("status"),
    }
}
