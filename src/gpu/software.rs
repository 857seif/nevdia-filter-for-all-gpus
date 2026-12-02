//! Software color layer — two complementary paths:
//!
//!  1. **Windows GDI Gamma Ramp** (`SetDeviceGammaRamp`)
//!     Applies tone-curve changes: contrast, brightness, gamma, shadow lift,
//!     and color-temperature white balance.  Works on the whole desktop.
//!     Does NOT support saturation.
//!
//!  2. **Windows Magnification API** (`MagSetFullscreenColorEffect`)
//!     Applies a 5×5 color matrix to the entire desktop composition layer.
//!     Loaded at runtime from `Magnification.dll` — no import-lib needed,
//!     so this compiles with TDM-GCC / MinGW without `-lMagnification`.
//!
//! Both paths are applied together so the final result includes:
//!   - Vibrance / saturation (Magnification matrix)
//!   - Contrast, brightness, gamma, shadow lift, temperature (GDI ramp)

use crate::effects::{color_matrix_from_profile, EffectProfile};
use log::{info, warn};
use std::ffi::c_void;

// ─── GDI gamma ramp (user32 / gdi32 always present) ─────────────────────────

#[link(name = "user32")]
extern "system" {
    fn GetDC(hwnd: *mut c_void) -> *mut c_void;
    fn ReleaseDC(hwnd: *mut c_void, hdc: *mut c_void) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    fn SetDeviceGammaRamp(hdc: *mut c_void, ramp: *const c_void) -> i32;
}

type GammaRamp = [[u16; 256]; 3];

// ─── Magnification API — runtime-loaded (avoids -lMagnification) ─────────────

/// 5×5 row-major color-effect matrix used by MagSetFullscreenColorEffect.
#[repr(C)]
struct MagColorEffect {
    transform: [f32; 25],
}

type FnMagInitialize             = unsafe extern "system" fn() -> i32;
type FnMagUninitialize           = unsafe extern "system" fn() -> i32;
type FnMagSetFullscreenColorEffect =
    unsafe extern "system" fn(pEffect: *const MagColorEffect) -> i32;

struct MagApi {
    _lib:          *mut c_void,   // HMODULE — kept alive
    initialize:    FnMagInitialize,
    uninitialize:  FnMagUninitialize,
    set_effect:    FnMagSetFullscreenColorEffect,
}

// SAFETY: We only call these from the same thread that owns SoftwareColorLayer.
unsafe impl Send for MagApi {}
unsafe impl Sync for MagApi {}

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryA(lpLibFileName: *const u8) -> *mut c_void;
    fn GetProcAddress(hModule: *mut c_void, lpProcName: *const u8) -> *mut c_void;
    fn FreeLibrary(hModule: *mut c_void) -> i32;
}

impl MagApi {
    fn load() -> Option<Self> {
        unsafe {
            let lib = LoadLibraryA(b"Magnification.dll\0".as_ptr());
            if lib.is_null() {
                return None;
            }
            macro_rules! proc {
                ($name:literal, $ty:ty) => {{
                    let p = GetProcAddress(lib, concat!($name, "\0").as_bytes().as_ptr());
                    if p.is_null() {
                        FreeLibrary(lib);
                        return None;
                    }
                    std::mem::transmute::<*mut c_void, $ty>(p)
                }};
            }
            let initialize   = proc!("MagInitialize",             FnMagInitialize);
            let uninitialize = proc!("MagUninitialize",           FnMagUninitialize);
            let set_effect   = proc!("MagSetFullscreenColorEffect", FnMagSetFullscreenColorEffect);
            Some(MagApi { _lib: lib, initialize, uninitialize, set_effect })
        }
    }
}

impl Drop for MagApi {
    fn drop(&mut self) {
        unsafe { FreeLibrary(self._lib) };
    }
}

/// Identity matrix — no color change.
fn identity_matrix() -> MagColorEffect {
    MagColorEffect {
        transform: [
            1.0, 0.0, 0.0, 0.0, 0.0,
            0.0, 1.0, 0.0, 0.0, 0.0,
            0.0, 0.0, 1.0, 0.0, 0.0,
            0.0, 0.0, 0.0, 1.0, 0.0,
            0.0, 0.0, 0.0, 0.0, 1.0,
        ],
    }
}

// ─── Main struct ─────────────────────────────────────────────────────────────

pub struct SoftwareColorLayer {
    gdi_available: bool,
    mag:           Option<MagApi>,   // Some → Magnification is live
    original:      GammaRamp,
}

impl SoftwareColorLayer {
    pub fn new() -> Self {
        // ── GDI init ──────────────────────────────────────────────────────
        // The neutral baseline is always the *identity* ramp, never the
        // ramp left behind by a previous instance that was force-killed.
        // This guarantees that "clear" restores the Windows default look.
        let mut original = [[0u16; 256]; 3];
        for channel in &mut original {
            for (i, value) in channel.iter_mut().enumerate() {
                *value = ((i as f32 / 255.0) * 65535.0).round() as u16;
            }
        }
        let hdc = unsafe { GetDC(std::ptr::null_mut()) };
        let gdi_available = if hdc.is_null() {
            warn!("GDI GetDC failed — desktop gamma path unavailable");
            false
        } else {
            // Probe support and immediately restore the neutral ramp.
            let ok =
                unsafe { SetDeviceGammaRamp(hdc, original.as_ptr() as *const c_void) } != 0;
            if ok {
                info!("Windows GDI gamma-ramp path ready (neutral baseline)");
            } else {
                warn!("SetDeviceGammaRamp not supported by driver — tone path inactive");
            }
            unsafe { ReleaseDC(std::ptr::null_mut(), hdc) };
            ok
        };

        // ── Magnification init ────────────────────────────────────────────
        let mag = match MagApi::load() {
            None => {
                warn!("Magnification.dll not found — saturation path unavailable");
                None
            }
            Some(api) => unsafe {
                if (api.initialize)() != 0 {
                    let identity = identity_matrix();
                    let ok = (api.set_effect)(&identity as *const MagColorEffect) != 0;
                    if ok {
                        info!("Windows Magnification saturation path ready (AMD vibrance)");
                        Some(api)
                    } else {
                        warn!("MagSetFullscreenColorEffect failed — RDP or policy restriction");
                        (api.uninitialize)();
                        None
                    }
                } else {
                    warn!("MagInitialize failed");
                    None
                }
            },
        };

        Self { gdi_available, mag, original }
    }

    pub fn available(&self) -> bool {
        self.gdi_available || self.mag.is_some()
    }

    pub fn path_description(&self) -> String {
        match (self.gdi_available, self.mag.is_some()) {
            (true, true)   => "GDI gamma + Mag saturation".into(),
            (true, false)  => "GDI gamma only".into(),
            (false, true)  => "Mag saturation only".into(),
            (false, false) => "none".into(),
        }
    }

    pub fn apply(&self, profile: &EffectProfile) {
        self.apply_mag_saturation(profile);
        self.apply_gdi_tone(profile);
    }

    fn apply_mag_saturation(&self, profile: &EffectProfile) {
        let Some(ref api) = self.mag else { return };
        let matrix_data = color_matrix_from_profile(profile);
        let effect = MagColorEffect { transform: matrix_data };
        unsafe {
            if (api.set_effect)(&effect as *const MagColorEffect) == 0 {
                warn!("MagSetFullscreenColorEffect failed during apply");
            }
        }
    }

    fn apply_gdi_tone(&self, profile: &EffectProfile) {
        if !self.gdi_available { return; }
        let mut ramp = self.original;

        let contrast   = (profile.contrast    as f32 / 100.0).clamp(0.5, 1.6);
        let brightness = (profile.brightness  as f32 / 200.0).clamp(-0.30, 0.30);
        let exponent   = (profile.gamma       as f32 / 100.0).clamp(0.70, 1.40);
        let lift       = (profile.black_lift  as f32 / 1000.0).clamp(0.0, 0.04);
        let temp_delta = ((6500.0 - profile.temperature as f32) / 6500.0).clamp(-0.35, 0.35);
        let gains = [
            (1.0 + temp_delta * 0.22_f32).clamp(0.90, 1.10),
            1.0_f32,
            (1.0 - temp_delta * 0.28_f32).clamp(0.88, 1.12),
        ];

        for channel in 0..3 {
            for i in 0..256 {
                let base = self.original[channel][i] as f32 / 65535.0;
                let mut v = base.powf(exponent);
                v = (v - 0.5) * contrast + 0.5;
                v = (v + brightness + lift) * gains[channel];
                ramp[channel][i] = (v.clamp(0.0, 1.0) * 65535.0).round() as u16;
            }
        }
        set_gamma_ramp(&ramp);
    }

    pub fn clear(&self) {
        if let Some(ref api) = self.mag {
            let identity = identity_matrix();
            unsafe { (api.set_effect)(&identity as *const MagColorEffect) };
        }
        if self.gdi_available {
            set_gamma_ramp(&self.original);
        }
    }
}

impl Drop for SoftwareColorLayer {
    fn drop(&mut self) {
        self.clear();
        if let Some(ref api) = self.mag {
            unsafe { (api.uninitialize)() };
        }
    }
}

fn set_gamma_ramp(ramp: &GammaRamp) {
    let hdc = unsafe { GetDC(std::ptr::null_mut()) };
    if hdc.is_null() { return; }
    let ok = unsafe { SetDeviceGammaRamp(hdc, ramp.as_ptr() as *const c_void) };
    if ok == 0 {
        warn!("SetDeviceGammaRamp failed");
    }
    unsafe { ReleaseDC(std::ptr::null_mut(), hdc) };
}
