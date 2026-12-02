use crate::effects::EffectProfile;
use crate::gpu::GpuManager;
use crate::settings::AppSettings;
use log::{debug, info};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

pub struct FilterEngine {
    settings: Arc<Mutex<AppSettings>>,
    gpu: Arc<Mutex<GpuManager>>,
    last_key: String,
    last_profile: Option<EffectProfile>,
    running: bool,
}

impl FilterEngine {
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
        info!("Game Filter engine running");

        while self.running {
            let (key, profile) = self.desired_profile();

            if key != self.last_key || self.last_profile.as_ref() != Some(&profile) {
                debug!("Apply profile → {key}");
                self.gpu.lock().unwrap().apply_profile(&profile);
                self.last_key = key;
                self.last_profile = Some(profile);
            }

            self.gpu.lock().unwrap().ensure_overlay();
            thread::sleep(Duration::from_millis(350));
        }

        self.gpu.lock().unwrap().reset();
        info!("Game Filter engine stopped");
    }

    fn desired_profile(&self) -> (String, EffectProfile) {
        let (mut key, mut profile) = self.desired_profile_raw();

        {
            let s = self.settings.lock().unwrap();
            if s.enabled && key != "disabled" {
                if let Some(q) = &s.quick_look {
                    let q = q.clone();
                    drop(s);
                    return self.with_strength("quick".into(), q);
                }
                let h = local_hour();
                for e in &s.schedules {
                    let active = if e.start == e.end {
                        false
                    } else if e.start < e.end {
                        h >= e.start && h < e.end
                    } else {
                        h >= e.start || h < e.end
                    };
                    if active {
                        if let Some(p) = crate::presets::find(&e.preset, &s) {
                            key = format!("{key}:sched:{}", e.preset);
                            profile = p;
                            break;
                        }
                    }
                }
            }
        }

        let (night, start, end, enabled) = {
            let s = self.settings.lock().unwrap();
            (s.night_mode, s.night_start, s.night_end, s.enabled)
        };
        if enabled && night && key != "disabled" && night_hours_active(start, end) {
            profile = EffectProfile::warm_evening();
            return self.with_strength(format!("{key}:night"), profile);
        }

        self.with_strength(key, profile)
    }

    fn with_strength(&self, key: String, profile: EffectProfile) -> (String, EffectProfile) {
        let strength = self.settings.lock().unwrap().strength as f32 / 100.0;
        if (strength - 1.0).abs() < 0.005 {
            (key, profile)
        } else {
            (key, profile.scaled(strength))
        }
    }

    fn desired_profile_raw(&self) -> (String, EffectProfile) {
        let (enabled, video, shader) = {
            let s = self.settings.lock().unwrap();
            (s.enabled, s.video_enhance && !s.shader_enhance, s.shader_enhance)
        };

        if !enabled {

            {
                let mut g = self.gpu.lock().unwrap();
                g.set_shader_enabled(false);
                g.set_video_enabled(false);
            }
            return ("disabled".into(), EffectProfile::neutral());
        }

        {
            let mut g = self.gpu.lock().unwrap();
            g.set_video_enabled(video);
            g.set_shader_enabled(shader);
        }
        let settings = self.settings.lock().unwrap();

        let fg = foreground_process_name();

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

            if settings.game_only {
                return ("desktop".into(), settings.desktop.clone());
            }
            if let Some(game) = settings.games.iter().find(|g| g.enabled) {
                return (format!("selected-game-fallback:{}", game.process.to_lowercase()), game.profile.clone());
            }
        } else if settings.game_only {
            return ("desktop".into(), settings.desktop.clone());
        } else if let Some(game) = settings.games.iter().find(|g| g.enabled) {
            return (format!("selected-game-fallback:{}", game.process.to_lowercase()), game.profile.clone());
        }

        ("desktop".into(), settings.desktop.clone())
    }
}

fn foreground_process_name() -> Option<String> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_FORMAT,
        PROCESS_QUERY_LIMITED_INFORMATION,
    };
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
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buf = [0u16; 260];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_FORMAT(0),
            windows::core::PWSTR(buf.as_mut_ptr()),
            &mut len,
        )
        .is_ok();
        let _ = CloseHandle(handle);
        if !ok || len == 0 {
            return None;
        }
        let path = String::from_utf16_lossy(&buf[..len as usize]);

        let name = path
            .rsplit(['\\', '/'])
            .next()
            .unwrap_or(&path)
            .to_string();
        if name.is_empty() { None } else { Some(name) }
    }
}

#[cfg(windows)]
fn local_hour() -> u32 {
    use windows::Win32::System::SystemInformation::GetLocalTime;
    let st = unsafe { GetLocalTime() };
    st.wHour as u32
}

#[cfg(not(windows))]
fn local_hour() -> u32 {
    12
}

fn night_hours_active(start: u32, end: u32) -> bool {
    let h = local_hour();
    if start == end {
        return false;
    }
    if start < end {
        h >= start && h < end
    } else {
        h >= start || h < end
    }
}
