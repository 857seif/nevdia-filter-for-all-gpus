//! Settings + per-game effect profiles

use crate::effects::EffectProfile;
use directories::ProjectDirs;
use log::{info, warn};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameEntry {
    /// e.g. "cs2.exe"
    pub process: String,
    /// Optional full path selected by the user for launching the game.
    #[serde(default)]
    pub executable_path: Option<String>,
    pub enabled: bool,
    /// Full visual profile for this game
    pub profile: EffectProfile,
}

impl Default for GameEntry {
    fn default() -> Self {
        Self {
            process: String::new(),
            executable_path: None,
            enabled: true,
            profile: EffectProfile::competitive(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    pub enabled: bool,
    pub only_when_focused: bool,
    pub start_with_windows: bool,
    pub remove_limits: bool,
    pub hotkey: String,
    pub language: String,

    /// Enable the D3D11 Video Processor overlay for video playback color enhancement.
    #[serde(default)]
    pub video_enhance: bool,

    /// Enable the D3D11 shader overlay (real sharpening / clarity / grain).
    #[serde(default)]
    pub shader_enhance: bool,

    /// Apply the active color profile to screenshots captured with Ctrl+Alt+F12.
    #[serde(default)]
    pub screenshot_filter_enabled: bool,

    /// Look used on the desktop / when no game is focused
    pub desktop: EffectProfile,

    pub games: Vec<GameEntry>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            only_when_focused: true,
            start_with_windows: false,
            remove_limits: false,
            hotkey: "Ctrl+Alt+A".into(),
            language: String::new(),
            video_enhance: false,
            shader_enhance: false,
            screenshot_filter_enabled: false,
            desktop: EffectProfile::neutral(),
            games: Vec::new(),
        }
    }
}

impl AppSettings {
    fn path() -> PathBuf {
        if let Some(dirs) = ProjectDirs::from("", "Aether", "AetherFilter") {
            dirs.config_dir().join("settings.json")
        } else {
            PathBuf::from("aether-filter-settings.json")
        }
    }

    pub fn load() -> Self {
        let path = Self::path();
        if path.exists() {
            match fs::read_to_string(&path) {
                Ok(data) => match serde_json::from_str::<AppSettings>(&data) {
                    Ok(mut s) => {
                        s.desktop.sanitize();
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
