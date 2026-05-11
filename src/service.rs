use anyhow::Result;
use std::time::{Duration, Instant};

use crate::{
    battery::{BatteryState, StatusPaths, power_supply_paths},
    configs::{Config, load_config},
    utils::apply,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerState {
    Ac,
    Battery,
    LowBattery,
}

#[derive(Debug, PartialEq)]
pub struct Service {
    pub config: Config,
    pub battery: StatusPaths,
    stable_state: Option<PowerState>,
    pending_status: Option<PendingStatus>,
}

#[derive(Debug, PartialEq)]
struct PendingStatus {
    pending_state: PowerState,
    pending_since: Instant,
}

impl Service {
    pub fn new(config: Config) -> Self {
        let battery = power_supply_paths(&config);

        Self {
            config,
            battery,
            stable_state: None,
            pending_status: None,
        }
    }

    pub fn reload_config(&mut self) -> Result<()> {
        let config = load_config()?;

        if config == self.config {
            return Ok(());
        }

        let battery = power_supply_paths(&config);
        self.battery = battery;
        self.config = config;
        tracing::debug!("{:#?}", self);

        Ok(())
    }

    pub fn next_wait_duration(&self) -> Duration {
        if self.pending_status.is_some() {
            Duration::from_millis(self.config.confirm_interval_ms as u64)
        } else {
            Duration::from_millis(self.config.poll_interval_ms as u64)
        }
    }

    pub fn scan_and_try_apply(&mut self) -> Result<()> {
        let Some(power_state) = self.scan_state()? else {
            tracing::info!("Unknown battery status");
            return Ok(());
        };

        match self.stable_state {
            Some(state) if state == power_state => {
                self.clear_pending_status();
            }
            Some(_) => match &self.pending_status {
                Some(pending_status) => {
                    if pending_status.pending_state != power_state {
                        tracing::debug!(
                            "pending_state is not equal to current state: {:?} != {:?}, updating pending_state",
                            pending_status.pending_state,
                            power_state
                        );

                        self.apply_pending_status(power_state);
                    } else if Instant::now() - pending_status.pending_since
                        >= Duration::from_millis(self.config.debounce_ms as u64)
                    {
                        tracing::debug!(
                            "duration since pending_state change exceeds confirm_interval_ms, updating stable_state"
                        );

                        self.update_stable_status(power_state)?;
                    }
                }
                None => {
                    self.apply_pending_status(power_state);
                }
            },
            None => {
                self.update_stable_status(power_state)?;
            }
        }

        Ok(())
    }

    pub fn clear_pending_status(&mut self) {
        self.pending_status = None;
    }

    fn apply_pending_status(&mut self, state: PowerState) {
        self.pending_status = Some(PendingStatus {
            pending_state: state,
            pending_since: Instant::now(),
        });
    }

    fn update_stable_status(&mut self, state: PowerState) -> Result<()> {
        self.stable_state = Some(state);
        self.pending_status = None;

        apply(state, &self.config)
    }

    fn scan_state(&self) -> Result<Option<PowerState>> {
        let result = self.battery.scan_power_supply()?;

        let persent = result.percent;
        let state = result.state;
        let power_state = power_state(state, &self.config, persent);

        Ok(power_state)
    }
}

fn power_state(battery: BatteryState, config: &Config, persent: f64) -> Option<PowerState> {
    match battery {
        BatteryState::Charging | BatteryState::NotCharging | BatteryState::Full => {
            Some(PowerState::Ac)
        }
        BatteryState::Discharging if persent <= config.low_battery_percent => {
            Some(PowerState::LowBattery)
        }
        BatteryState::Discharging => Some(PowerState::Battery),
        BatteryState::Unknown => None,
    }
}
