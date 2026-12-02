use crate::effects::{color_matrix_from_profile, tone_ramp, EffectProfile};
use log::{info, warn};
use std::ffi::c_void;

#[link(name = "user32")]
extern "system" {
    fn GetDC(hwnd: *mut c_void) -> *mut c_void;
    fn ReleaseDC(hwnd: *mut c_void, hdc: *mut c_void) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    fn SetDeviceGammaRamp(hdc: *mut c_void, ramp: *const c_void) -> i32;
    fn EnumDisplayDevicesW(
        lpDevice: *const u16,
        iDevNum: u32,
        lpDisplayDevice: *mut DisplayDeviceW,
        dwFlags: u32,
    ) -> i32;
    fn CreateDCW(
        pwszDriver: *const u16,
        pwszDevice: *const u16,
        pszPort: *const u16,
        pdm: *const c_void,
    ) -> *mut c_void;
    fn DeleteDC(hdc: *mut c_void) -> i32;
}

#[repr(C)]
struct DisplayDeviceW {
    cb: u32,
    device_name: [u16; 32],
    device_string: [u16; 128],
    state_flags: u32,
    device_id: [u16; 128],
    device_key: [u16; 128],
}

const DISPLAY_DEVICE_ATTACHED_TO_DESKTOP: u32 = 0x1;

fn attached_displays() -> Vec<[u16; 32]> {
    let mut out = Vec::new();
    let mut i = 0u32;
    loop {
        let mut dd = DisplayDeviceW {
            cb: std::mem::size_of::<DisplayDeviceW>() as u32,
            device_name: [0; 32],
            device_string: [0; 128],
            state_flags: 0,
            device_id: [0; 128],
            device_key: [0; 128],
        };
        let ok = unsafe { EnumDisplayDevicesW(std::ptr::null(), i, &mut dd, 0) };
        if ok == 0 {
            break;
        }
        if dd.state_flags & DISPLAY_DEVICE_ATTACHED_TO_DESKTOP != 0 {
            out.push(dd.device_name);
        }
        i += 1;
        if i > 64 {
            break;
        }
    }
    out
}

type GammaRamp = [[u16; 256]; 3];

#[repr(C)]
struct MagColorEffect {
    transform: [f32; 25],
}

type FnMagInitialize             = unsafe extern "system" fn() -> i32;
type FnMagUninitialize           = unsafe extern "system" fn() -> i32;
type FnMagSetFullscreenColorEffect =
    unsafe extern "system" fn(pEffect: *const MagColorEffect) -> i32;

struct MagApi {
    _lib:          *mut c_void,
    initialize:    FnMagInitialize,
    uninitialize:  FnMagUninitialize,
    set_effect:    FnMagSetFullscreenColorEffect,
}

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

pub struct SoftwareColorLayer {
    gdi_available: bool,
    mag:           Option<MagApi>,
    original:      GammaRamp,

    displays:      Vec<[u16; 32]>,
}

impl SoftwareColorLayer {
    pub fn new() -> Self {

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

        let displays = attached_displays();
        if displays.len() > 1 {
            info!("Gamma ramp will be applied to {} displays", displays.len());
        }
        Self { gdi_available, mag, original, displays }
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

        let ramp = tone_ramp(profile);
        self.set_ramp_all(&ramp);
    }

    fn set_ramp_all(&self, ramp: &GammaRamp) {
        let mut done = false;
        for name in &self.displays {
            let hdc = unsafe {
                CreateDCW(std::ptr::null(), name.as_ptr(), std::ptr::null(), std::ptr::null())
            };
            if hdc.is_null() {
                continue;
            }
            let ok = unsafe { SetDeviceGammaRamp(hdc, ramp.as_ptr() as *const c_void) };
            unsafe { DeleteDC(hdc) };
            if ok != 0 {
                done = true;
            }
        }
        if !done {
            set_gamma_ramp(ramp);
        }
    }

    pub fn clear(&self) {
        if let Some(ref api) = self.mag {
            let identity = identity_matrix();
            unsafe { (api.set_effect)(&identity as *const MagColorEffect) };
        }
        if self.gdi_available {
            let original = self.original;
            self.set_ramp_all(&original);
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
