//! Optional filtered screenshot capture.
//! Ctrl+Alt+F12 captures the desktop and applies the active profile to pixels
//! before saving, so the result does not depend on display gamma/composition.
use crate::effects::{
    grain_value, grade_rgb, spatial_enhance, vignette_factor, EffectProfile,
};
use crate::settings::AppSettings;
use log::{error, info};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[repr(C)]
struct Point {
    x: i32,
    y: i32,
}

#[link(name = "user32")]
extern "system" {
    fn GetAsyncKeyState(vkey: i32) -> i16;
    fn GetCursorPos(point: *mut Point) -> i32;
}

const VK_CONTROL: i32 = 0x11;
const VK_MENU: i32 = 0x12;
const VK_F12: i32 = 0x7B;

pub fn start_screenshot_worker(settings: Arc<Mutex<AppSettings>>) {
    thread::Builder::new()
        .name("aether-screenshot".into())
        .spawn(move || {
            let mut was_down = false;
            loop {
                let down = unsafe {
                    (GetAsyncKeyState(VK_CONTROL) as u16 & 0x8000 != 0)
                        && (GetAsyncKeyState(VK_MENU) as u16 & 0x8000 != 0)
                        && (GetAsyncKeyState(VK_F12) as u16 & 0x8000 != 0)
                };

                if down && !was_down {
                    let (enabled, profile) = {
                        let s = settings.lock().unwrap();
                        let profile = s.games.iter()
                            .find(|g| g.enabled)
                            .map(|g| g.profile.clone())
                            .unwrap_or_else(|| s.desktop.clone());
                        (s.screenshot_filter_enabled, profile)
                    };

                    if enabled {
                        if let Err(e) = capture_filtered(&profile) {
                            error!("Filtered screenshot failed: {e}");
                        }
                    }
                }
                was_down = down;
                thread::sleep(Duration::from_millis(35));
            }
        })
        .expect("failed to start screenshot worker");
}

fn capture_filtered(profile: &EffectProfile) -> Result<(), String> {
    // Capture the monitor currently containing the mouse cursor, which is
    // normally the monitor where the game is being played.
    let mut cursor = Point { x: 0, y: 0 };
    if unsafe { GetCursorPos(&mut cursor) } == 0 {
        return Err("could not determine cursor monitor".into());
    }
    let screen = screenshots::Screen::from_point(cursor.x, cursor.y)
        .map_err(|e| format!("find monitor: {e}"))?;
    let mut rgba = screen.capture().map_err(|e| format!("screen capture: {e}"))?;

    // Snapshot the untouched image so the 3x3 neighbourhood is stable while
    // we write enhanced pixels back.
    let width = rgba.width() as usize;
    let height = rgba.height() as usize;
    let src: Vec<[f32; 3]> = rgba
        .pixels()
        .map(|p| [p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0])
        .collect();

    let sharpen = profile.sharpening as f32 / 100.0;
    let clarity = profile.clarity as f32 / 100.0;
    let vignette = profile.vignette as f32 / 100.0;
    let grain = profile.grain as f32 / 100.0;
    const W: [f32; 3] = [0.2126, 0.7152, 0.0722];
    let luma = |c: [f32; 3]| c[0] * W[0] + c[1] * W[1] + c[2] * W[2];

    for (i, px) in rgba.pixels_mut().enumerate() {
        let x = i % width;
        let y = i / width;

        // 3x3 neighbourhood (edge-clamped).
        let mut blur = [0.0f32; 3];
        let mut lmin = f32::INFINITY;
        let mut lmax = f32::NEG_INFINITY;
        let mut center = [0.0f32; 3];
        for dy in -1isize..=1 {
            for dx in -1isize..=1 {
                let sx = (x as isize + dx).clamp(0, width as isize - 1) as usize;
                let sy = (y as isize + dy).clamp(0, height as isize - 1) as usize;
                let c = src[sy * width + sx];
                blur[0] += c[0];
                blur[1] += c[1];
                blur[2] += c[2];
                let l = luma(c);
                lmin = lmin.min(l);
                lmax = lmax.max(l);
                if dx == 0 && dy == 0 {
                    center = c;
                }
            }
        }
        blur[0] /= 9.0;
        blur[1] /= 9.0;
        blur[2] /= 9.0;

        let enhanced = spatial_enhance(
            (center[0], center[1], center[2]),
            (blur[0], blur[1], blur[2]),
            lmin,
            lmax,
            sharpen,
            clarity,
        );
        let graded = grade_rgb(profile, enhanced.0, enhanced.1, enhanced.2);

        let u = x as f32 / width.saturating_sub(1).max(1) as f32;
        let v = y as f32 / height.saturating_sub(1).max(1) as f32;
        let vig = vignette_factor(u, v, vignette);
        let noise = grain_value(x as f32, y as f32, 1.0) * grain * 0.10;

        px[0] = ((graded.0 * vig + noise).clamp(0.0, 1.0) * 255.0).round() as u8;
        px[1] = ((graded.1 * vig + noise).clamp(0.0, 1.0) * 255.0).round() as u8;
        px[2] = ((graded.2 * vig + noise).clamp(0.0, 1.0) * 255.0).round() as u8;
    }

    let mut folder = dirs_for_screenshots();
    std::fs::create_dir_all(&folder).map_err(|e| format!("create screenshot folder: {e}"))?;
    let stamp = chrono_stamp();
    folder.push(format!("Aether_{stamp}.png"));
    rgba.save(&folder).map_err(|e| format!("save PNG: {e}"))?;
    info!("Filtered screenshot saved: {}", folder.display());
    Ok(())
}

fn dirs_for_screenshots() -> PathBuf {
    if let Some(pictures) = std::env::var_os("USERPROFILE") {
        PathBuf::from(pictures).join("Pictures").join("Aether Filter")
    } else {
        PathBuf::from("Aether Screenshots")
    }
}

fn chrono_stamp() -> String {
    // No extra date/time dependency: use a collision-resistant monotonic-ish
    // timestamp from SystemTime.
    let ticks = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    format!("{ticks}")
}
