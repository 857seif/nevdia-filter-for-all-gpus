//! Intel DataHandler backend, using the same driver COM implementation as VibranceGoggles.
//! The small .NET Framework bridge is built with bridge/build-bridge.bat and placed beside Aether.

use super::controller::VibranceController;
use log::{debug, warn};
use std::path::PathBuf;
use std::process::Command;

pub struct IntelController {
    adapter_name: String,
    max_vibrance: i32,
    unlimited_max: i32,
    remove_limits: bool,
    bridge: PathBuf,
}

impl IntelController {
    pub fn try_create() -> Result<Option<Self>, String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let bridge = exe.parent().unwrap_or(std::path::Path::new(".")).join("AetherIntelBridge.exe");
        if !bridge.exists() {
            debug!("Intel bridge missing: {}", bridge.display());
            return Ok(None);
        }

        let output = Command::new(&bridge).arg("--probe").output()
            .map_err(|e| format!("Could not start Intel bridge: {e}"))?;
        if !output.status.success() {
            let detail = String::from_utf8_lossy(&output.stderr);
            warn!("Intel DataHandler probe failed: {detail}");
            return Ok(None);
        }
        let line = String::from_utf8_lossy(&output.stdout);
        let mut parts = line.trim().splitn(2, '|');
        let max = parts.next().and_then(|v| v.parse::<i32>().ok())
            .ok_or_else(|| format!("Invalid Intel bridge response: {}", line.trim()))?;
        let name = parts.next().unwrap_or("Intel Graphics").trim().to_string();

        Ok(Some(Self {
            adapter_name: if name.is_empty() { "Intel Graphics".into() } else { name },
            max_vibrance: max.clamp(100, 420),
            unlimited_max: 420,
            remove_limits: false,
            bridge,
        }))
    }
}

impl VibranceController for IntelController {
    fn adapter_name(&self) -> &str { &self.adapter_name }
    fn max_vibrance(&self) -> i32 { self.max_vibrance }
    fn unlimited_max(&self) -> i32 { self.unlimited_max }
    fn remove_limits(&self) -> bool { self.remove_limits }
    fn set_remove_limits(&mut self, value: bool) { self.remove_limits = value; }

    fn get_vibrance(&self) -> Result<i32, String> {
        let output = Command::new(&self.bridge).arg("--get").output()
            .map_err(|e| e.to_string())?;
        if !output.status.success() { return Err(String::from_utf8_lossy(&output.stderr).into_owned()); }
        let text = String::from_utf8_lossy(&output.stdout);
        text.trim().parse::<i32>().map_err(|e| e.to_string())
    }

    fn set_vibrance(&mut self, percent: i32) -> Result<(), String> {
        let max = if self.remove_limits { self.unlimited_max } else { self.max_vibrance };
        let value = percent.clamp(0, max);
        let output = Command::new(&self.bridge).arg("--set").arg(value.to_string()).output()
            .map_err(|e| format!("Could not run Intel color setter: {e}"))?;
        if output.status.success() { Ok(()) }
        else { Err(String::from_utf8_lossy(&output.stderr).trim().to_string()) }
    }
}
