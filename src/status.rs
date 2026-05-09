#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PowerSource {
    Ac,
    Battery,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BatteryState {
    Charging,
    Discharging,
    Full,
    NotCharging,
    Empty,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PolicyMode {
    Ac,
    Battery,
    LowBattery,
    CriticalBattery,
}

const POWER_SUPPLYPATH: &str = "/sys/class/power_supply";
