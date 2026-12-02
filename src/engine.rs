//! Background engine — apply the right EffectProfile when a game is focused

use crate::effects::EffectProfile;
use crate::gpu::GpuManager;
use crate::settings::AppSettings;
use log::{debug, info};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use sysinfo::{ProcessesToUpdate, System};

pub struct AetherEngine {
    settings: Arc<Mutex<AppSettings>>,
    gpu: Arc<Mutex<GpuManager>>,
    last_key: String,
    last_profile: Option<EffectProfile>,
    running: bool,
}

impl AetherEngine {
    pub fn new(settings: Arc<Mutex<AppSettings>>, gpu: Arc<Mutex<GpuManager>>) -> Self {
        Self {
            settings,
            gpu,
            last_key: String::new(),
            last_profile: None,
            running: true,
        }
    }

    pub fn stop(&mut self) {
        self.running = false;
    }

    pub fn run_loop(&mut self) {
        let mut sys = System::new();
        info!("Aether engine running");

        while self.running {
            let (key, profile) = self.desired_profile(&mut sys);

            if key != self.last_key || self.last_profile.as_ref() != Some(&profile) {
                debug!("Apply profile → {key}");
                self.gpu.lock().unwrap().apply_profile(&profile);
                self.last_key = key;
                self.last_profile = Some(profile);
            }

            thread::sleep(Duration::from_millis(350));
        }

        self.gpu.lock().unwrap().reset();
        info!("Aether engine stopped");
    }

    fn desired_profile(&self, sys: &mut System) -> (String, EffectProfile) {
        let (enabled, video, shader) = {
            let s = self.settings.lock().unwrap();
            (s.enabled, s.video_enhance && !s.shader_enhance, s.shader_enhance)
        };

        if !enabled {
            // Park both overlays while the engine is stopped.
            {
                let mut g = self.gpu.lock().unwrap();
                g.set_shader_enabled(false);
                g.set_video_enabled(false);
            }
            return ("disabled".into(), EffectProfile::neutral());
        }

        // Sync the optional overlay flags on every tick so UI changes take
        // effect within one engine cycle. Both setters are idempotent.
        {
            let mut g = self.gpu.lock().unwrap();
            g.set_video_enabled(video);
            g.set_shader_enabled(shader);
        }
        let settings = self.settings.lock().unwrap();

        sys.refresh_processes(ProcessesToUpdate::All, true);
        let fg = foreground_process_name(sys);

        if let Some(name) = fg {
            let lower = name.to_lowercase();
            for game in &settings.games {
                if !game.enabled { continue; }
                let g = game.process.to_lowercase();
                if lower == g || lower == format!("{g}.exe") || g == format!("{lower}.exe") {
                    info!("Foreground game matched: {name}");
                    return (format!("game:{g}"), game.profile.clone());
                }
            }
            // If a game has been selected but Windows reports a launcher,
            // helper, or overlay process as foreground, keep the chosen look
            // active instead of silently reverting to the neutral desktop look.
            if let Some(game) = settings.games.iter().find(|g| g.enabled) {
                return (format!("selected-game-fallback:{}", game.process.to_lowercase()), game.profile.clone());
            }
        } else if let Some(game) = settings.games.iter().find(|g| g.enabled) {
            return (format!("selected-game-fallback:{}", game.process.to_lowercase()), game.profile.clone());
        }

        ("desktop".into(), settings.desktop.clone())
    }
}

fn foreground_process_name(sys: &System) -> Option<String> {
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};

    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.0.is_null() {
            return None;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        if pid == 0 {
            return None;
        }
        for (pid_sys, process) in sys.processes() {
            if pid_sys.as_u32() == pid {
                return Some(process.name().to_string_lossy().into_owned());
            }
        }
    }
    None
}
