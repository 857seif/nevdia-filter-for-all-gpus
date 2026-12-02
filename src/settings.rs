use crate::effects::EffectProfile;
use directories::ProjectDirs;
use log::{info, warn};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

pub const SETTINGS_VERSION: u32 = 4;

fn default_strength() -> u32 {
    100
}

fn default_night_start() -> u32 {
    20
}

fn default_night_end() -> u32 {
    7
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameEntry {

    pub process: String,

    #[serde(default)]
    pub executable_path: Option<String>,
    pub enabled: bool,

    pub profile: EffectProfile,
}

impl Default for GameEntry {
    fn default() -> Self {
        Self {
            process: String::new(),
            executable_path: None,
            enabled: true,
            profile: EffectProfile::crisp_fps(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleEntry {
    pub start: u32,
    pub end: u32,
    pub preset: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {

    #[serde(default)]
    pub version: u32,

    #[serde(default = "default_strength")]
    pub strength: u32,

    #[serde(default)]
    pub game_only: bool,

    #[serde(default)]
    pub custom_presets: Vec<EffectProfile>,
    pub enabled: bool,
    pub only_when_focused: bool,
    pub start_with_windows: bool,
    pub remove_limits: bool,
    pub hotkey: String,
    pub language: String,

    #[serde(default)]
    pub video_enhance: bool,

    #[serde(default)]
    pub shader_enhance: bool,

    #[serde(default)]
    pub night_mode: bool,
    #[serde(default)]
    pub favorites: Vec<String>,
    #[serde(default)]
    pub quick_look: Option<EffectProfile>,
    #[serde(default)]
    pub slot_a: Option<EffectProfile>,
    #[serde(default)]
    pub slot_b: Option<EffectProfile>,
    #[serde(default)]
    pub schedules: Vec<ScheduleEntry>,

    #[serde(default = "default_night_start")]
    pub night_start: u32,

    #[serde(default = "default_night_end")]
    pub night_end: u32,

    #[serde(default)]
    pub screenshot_filter_enabled: bool,

    pub desktop: EffectProfile,

    pub games: Vec<GameEntry>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            version: SETTINGS_VERSION,
            strength: 100,
            custom_presets: Vec::new(),
            game_only: false,
            enabled: true,
            only_when_focused: true,
            start_with_windows: false,
            remove_limits: false,
            hotkey: "Ctrl+Alt+A".into(),
            language: String::new(),
            video_enhance: false,
            shader_enhance: false,
            night_mode: false,
            favorites: Vec::new(),
            quick_look: None,
            slot_a: None,
            slot_b: None,
            schedules: Vec::new(),
            night_start: 20,
            night_end: 7,
            screenshot_filter_enabled: false,
            desktop: EffectProfile::neutral(),
            games: Vec::new(),
        }
    }
}

pub fn set_autostart(on: bool) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;
    const KEY: &str = "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run";
    let mut cmd = Command::new("reg");
    if on {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let value = format!("\"{}\"", exe.display());
        cmd.args(["add", KEY, "/v", "GameFilter", "/t", "REG_SZ", "/d", &value, "/f"]);
    } else {
        cmd.args(["delete", KEY, "/v", "GameFilter", "/f"]);
    }
    let out = cmd.creation_flags(0x0800_0000).output().map_err(|e| e.to_string())?;
    if out.status.success() || !on {
        Ok(())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

impl AppSettings {
    fn path() -> PathBuf {
        if let Some(dirs) = ProjectDirs::from("", "GameFilter", "GameFilter") {
            dirs.config_dir().join("settings.json")
        } else {
            PathBuf::from("game-filter-settings.json")
        }
    }

    pub fn load() -> Self {
        let path = Self::path();
        if path.exists() {
            match fs::read_to_string(&path) {
                Ok(data) => match serde_json::from_str::<AppSettings>(&data) {
                    Ok(mut s) => {
                        if s.version < 2 {

                            s.shader_enhance = true;
                            s.version = SETTINGS_VERSION;
                        }
                        if s.version < 4 {

                            s.shader_enhance = false;
                            s.video_enhance = false;
                            s.version = SETTINGS_VERSION;
                        }
                        s.strength = s.strength.clamp(0, 150);
                        s.night_start = s.night_start.min(23);
                        s.night_end = s.night_end.min(23);
                        s.desktop.sanitize();
                        if let Some(q) = s.quick_look.as_mut() {
                            q.sanitize();
                        }
                        s.quick_look = None;
                        for p in &mut s.custom_presets {
                            p.sanitize();
                        }
                        for g in &mut s.games {
                            g.profile.sanitize();
                        }
                        info!("Loaded settings from {}", path.display());
                        return s;
                    }
                    Err(e) => warn!("Corrupt settings, using defaults: {e}"),
                },
                Err(e) => warn!("Could not read settings: {e}"),
            }
        }
        let fresh = Self::default();
        fresh.save();
        fresh
    }

    pub fn save(&self) {
        let path = Self::path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        match serde_json::to_string_pretty(self) {
            Ok(data) => {
                if let Err(e) = fs::write(&path, data) {
                    warn!("Could not write settings: {e}");
                }
            }
            Err(e) => warn!("Serialize failed: {e}"),
        }
    }
}
