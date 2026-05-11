use std::{
    fs,
    path::{Path, PathBuf},
    process::{Command, ExitStatus},
};

use anyhow::{Context, Result};

use crate::{
    configs::{Config, power_profile_path},
    kdl::render_niri_kdl,
    service::PowerState,
};

pub fn apply(state: PowerState, config: &Config) -> Result<()> {
    let path = power_profile_path()?;
    backup_config(&path)?;

    let profile = config.to_profile(state);
    let content = render_niri_kdl(&profile);
    tracing::debug!("kdl content: {}", content);

    fs::write(&path, content)?;

    apply_display(&config.output, &profile.resolution, &profile.refresh_rate)?;

    if let Err(e) = niri_validate() {
        tracing::error!("{}", e);

        restore_backup(&path)?;
    }

    if let Some(enable) = profile.noctalia_preformance_mode {
        noctalia_performance_mode(enable)?;
    }

    Ok(())
}

fn noctalia_performance_mode(enable: bool) -> Result<ExitStatus> {
    let arg = if enable {
        "enableNoctaliaPerformance"
    } else {
        "disableNoctaliaPerformance"
    };

    Command::new("qs")
        .args(["-c", "noctalia-shell", "ipc", "call", "powerProfile", arg])
        .status()
        .context("Failed to apply noctalia performance mode")
}

fn apply_display(output: &str, resolution: &str, refresh_rate: &str) -> Result<ExitStatus> {
    Command::new("niri")
        .args([
            "msg",
            "output",
            output,
            "mode",
            &format!("{}@{}", resolution, refresh_rate),
        ])
        .status()
        .context("Failed to apply display settings")
}

fn niri_validate() -> Result<()> {
    let status = Command::new("niri")
        .arg("validate")
        .status()
        .context("Failed to run niri validate")?;

    if !status.success() {
        return Err(anyhow::anyhow!("niri validate failed"));
    }

    Ok(())
}

fn bak_path(path: &Path) -> PathBuf {
    path.with_added_extension("bak")
}

fn backup_config(path: &PathBuf) -> Result<()> {
    if path.exists() {
        let bak_path = bak_path(path);

        tracing::info!("back from {} to {}", path.display(), bak_path.display());
        fs::copy(path, bak_path).context("Failed to back kdl")?;

        return Ok(());
    }

    Err(anyhow::anyhow!(
        "Power profile file is not exist, failed to backup."
    ))
}

fn restore_backup(path: &PathBuf) -> Result<()> {
    if path.exists() {
        let bak_path = bak_path(path);

        tracing::info!(
            "restore backup from {} to {}",
            bak_path.display(),
            path.display()
        );
        fs::rename(bak_path, path)?;

        return Ok(());
    }

    Err(anyhow::anyhow!(
        "Backup file is not exist, failed to roll back."
    ))
}
