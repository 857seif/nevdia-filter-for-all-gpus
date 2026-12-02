//! NVIDIA Digital Vibrance via NVAPI (nvapi.dll / nvapi64.dll).
//!
//! # API surface used
//! - `NvAPI_Initialize`
//! - `NvAPI_Unload`
//! - `NvAPI_EnumPhysicalGPUs`
//! - `NvAPI_GPU_GetFullName`
//! - `NvAPI_EnumNvidiaDisplayHandle`
//! - `NvAPI_GetAssociatedNvidiaDisplayHandle`
//! - `NvAPI_Disp_GetColorEnhancement`   (vibrance + hue read)
//! - `NvAPI_Disp_SetColorEnhancement`   (vibrance + hue write)
//!
//! All functions are loaded at runtime by their NVAPI function-ID so we do not
//! need to link against a stub library or ship the SDK headers.
//!
//! # Safety
//! NVAPI is an undocumented / semi-public API.  It is opt-in by default: the
//! controller only activates when `nvapi.dll` / `nvapi64.dll` is present on the
//! system (always true on a machine with an NVIDIA driver installed).
//! Unlike AMD ADL, NVAPI does not crash-on-mismatch in practice — the worst
//! outcome is `NVAPI_ERROR` (-1) which we handle gracefully.
//!
//! The environment variable `AETHER_DISABLE_NVAPI=1` suppresses the probe for
//! diagnostic purposes.

use super::controller::VibranceController;
use log::{debug, info, warn};
use std::ffi::c_void;
use std::os::raw::{c_char, c_int, c_uint, c_ulong};

// ─── NVAPI function IDs (from public NVAPI SDK headers) ──────────────────────

const NVAPI_INITIALIZE_ID: c_ulong              = 0x0150E828;
const NVAPI_UNLOAD_ID: c_ulong                   = 0xD22BDD7E;
const NVAPI_ENUM_PHYSICAL_GPUS_ID: c_ulong       = 0xE5AC921F;
const NVAPI_GPU_GET_FULL_NAME_ID: c_ulong         = 0xCEEE8E9F;
const NVAPI_ENUM_NVIDIA_DISPLAY_HANDLE_ID: c_ulong = 0x9ABDD40D;
const NVAPI_DISP_GET_COLOR_ENHANCEMENT_ID: c_ulong = 0x8159E87A;
const NVAPI_DISP_SET_COLOR_ENHANCEMENT_ID: c_ulong = 0x601E6D3B;

const NVAPI_OK: c_int = 0;
const NVAPI_MAX_PHYSICAL_GPUS: usize = 64;
const NVAPI_SHORT_STRING_MAX: usize = 64;

// ─── NVAPI types ─────────────────────────────────────────────────────────────

type NvPhysicalGpuHandle = *mut c_void;
type NvDisplayHandle = *mut c_void;

/// Colour-enhancement parameters struct passed to Get/Set functions.
/// Layout from reverse engineering / public NVAPI community headers.
#[repr(C)]
#[derive(Default, Clone, Copy)]
struct NvColorEnhancement {
    version: c_uint,         // NV_COLOR_ENHANCEMENT_VER
    digital_vibrance: c_int, // -1024 … +1023, 0 = neutral
    hue_angle: c_int,        // –180 … +180 degrees, 0 = neutral
}

/// Version tag: struct size in upper 16 bits | API version in lower 16 bits.
fn color_enh_version() -> c_uint {
    ((std::mem::size_of::<NvColorEnhancement>() as c_uint) << 16) | 1
}

// ─── QueryInterface function pointer type ────────────────────────────────────

type NvapiQueryInterface =
    unsafe extern "C" fn(function_id: c_ulong) -> *mut c_void;

// ─── NvidiaController ────────────────────────────────────────────────────────

struct DisplayTarget {
    handle: NvDisplayHandle,
    default_vibrance: c_int,
}

// SAFETY: NvDisplayHandle is an opaque driver handle. NVAPI is internally
// thread-safe for Get/Set color-enhancement calls on the same handle.
unsafe impl Send for DisplayTarget {}

pub struct NvidiaController {
    adapter_name: String,
    max_vibrance: i32,
    remove_limits: bool,
    targets: Vec<DisplayTarget>,
    _lib: libloading::Library,
    // Cached function pointers (non-null after successful init)
    fn_get: unsafe extern "C" fn(NvDisplayHandle, *mut NvColorEnhancement) -> c_int,
    fn_set: unsafe extern "C" fn(NvDisplayHandle, *mut NvColorEnhancement) -> c_int,
    fn_unload: unsafe extern "C" fn() -> c_int,
}

impl NvidiaController {
    pub fn try_create() -> Result<Option<Self>, String> {
        if std::env::var("AETHER_DISABLE_NVAPI").as_deref() == Ok("1") {
            info!("NVAPI probe suppressed by AETHER_DISABLE_NVAPI=1");
            return Ok(None);
        }

        // Try 64-bit DLL first, then 32-bit stub.
        let lib = match unsafe { libloading::Library::new("nvapi64.dll") } {
            Ok(l) => l,
            Err(_) => match unsafe { libloading::Library::new("nvapi.dll") } {
                Ok(l) => l,
                Err(e) => {
                    debug!("NVAPI DLL not found: {e}");
                    return Ok(None);
                }
            },
        };

        unsafe { Self::init_from_lib(lib) }
    }

    unsafe fn init_from_lib(lib: libloading::Library) -> Result<Option<Self>, String> {
        // Every NVAPI function is retrieved through this single entry point.
        let query_interface: libloading::Symbol<NvapiQueryInterface> = lib
            .get(b"nvapi_QueryInterface")
            .map_err(|e| format!("nvapi_QueryInterface not found: {e}"))?;

        // ── Helper: resolve a function ID → typed fn pointer ─────────────
        macro_rules! resolve {
            ($id:expr, $ty:ty) => {{
                let ptr = query_interface($id);
                if ptr.is_null() {
                    return Ok(None); // function not in this driver version
                }
                std::mem::transmute::<*mut c_void, $ty>(ptr)
            }};
        }

        // ── Resolve all functions we need ─────────────────────────────────
        let fn_init: unsafe extern "C" fn() -> c_int =
            resolve!(NVAPI_INITIALIZE_ID, unsafe extern "C" fn() -> c_int);
        let fn_unload: unsafe extern "C" fn() -> c_int =
            resolve!(NVAPI_UNLOAD_ID, unsafe extern "C" fn() -> c_int);
        let fn_enum_gpus: unsafe extern "C" fn(
            *mut NvPhysicalGpuHandle,
            *mut c_uint,
        ) -> c_int = resolve!(
            NVAPI_ENUM_PHYSICAL_GPUS_ID,
            unsafe extern "C" fn(*mut NvPhysicalGpuHandle, *mut c_uint) -> c_int
        );
        let fn_gpu_name: unsafe extern "C" fn(
            NvPhysicalGpuHandle,
            *mut [c_char; NVAPI_SHORT_STRING_MAX],
        ) -> c_int = resolve!(
            NVAPI_GPU_GET_FULL_NAME_ID,
            unsafe extern "C" fn(
                NvPhysicalGpuHandle,
                *mut [c_char; NVAPI_SHORT_STRING_MAX],
            ) -> c_int
        );
        let fn_enum_display: unsafe extern "C" fn(c_uint, *mut NvDisplayHandle) -> c_int =
            resolve!(
                NVAPI_ENUM_NVIDIA_DISPLAY_HANDLE_ID,
                unsafe extern "C" fn(c_uint, *mut NvDisplayHandle) -> c_int
            );
        let fn_get: unsafe extern "C" fn(NvDisplayHandle, *mut NvColorEnhancement) -> c_int =
            resolve!(
                NVAPI_DISP_GET_COLOR_ENHANCEMENT_ID,
                unsafe extern "C" fn(NvDisplayHandle, *mut NvColorEnhancement) -> c_int
            );
        let fn_set: unsafe extern "C" fn(NvDisplayHandle, *mut NvColorEnhancement) -> c_int =
            resolve!(
                NVAPI_DISP_SET_COLOR_ENHANCEMENT_ID,
                unsafe extern "C" fn(NvDisplayHandle, *mut NvColorEnhancement) -> c_int
            );

        // ── Initialize NVAPI ───────────────────────────────────────────────
        if fn_init() != NVAPI_OK {
            debug!("NvAPI_Initialize failed");
            return Ok(None);
        }

        // ── Enumerate physical GPUs for name ──────────────────────────────
        let mut gpu_handles = [std::ptr::null_mut::<c_void>(); NVAPI_MAX_PHYSICAL_GPUS];
        let mut gpu_count: c_uint = 0;
        if fn_enum_gpus(gpu_handles.as_mut_ptr(), &mut gpu_count) != NVAPI_OK || gpu_count == 0 {
            fn_unload();
            return Ok(None);
        }

        let mut adapter_name = "NVIDIA GPU".to_string();
        let mut name_buf = [[0i8; NVAPI_SHORT_STRING_MAX]; 1];
        if fn_gpu_name(gpu_handles[0], &mut name_buf[0]) == NVAPI_OK {
            let bytes: Vec<u8> = name_buf[0]
                .iter()
                .take_while(|&&c| c != 0)
                .map(|&c| c as u8)
                .collect();
            let s = String::from_utf8_lossy(&bytes).trim().to_string();
            if !s.is_empty() {
                adapter_name = s;
            }
        }

        // ── Enumerate display handles and read current/default vibrance ────
        let mut targets: Vec<DisplayTarget> = Vec::new();
        let mut display_idx: c_uint = 0;
        loop {
            let mut display_handle: NvDisplayHandle = std::ptr::null_mut();
            let status = fn_enum_display(display_idx, &mut display_handle);
            if status != NVAPI_OK || display_handle.is_null() {
                break;
            }
            // Read current enhancement to record the neutral/default value.
            let mut enh = NvColorEnhancement {
                version: color_enh_version(),
                ..Default::default()
            };
            if fn_get(display_handle, &mut enh) == NVAPI_OK {
                // Reset to neutral before recording default
                let default_vib = 0; // NVAPI neutral is always 0
                targets.push(DisplayTarget {
                    handle: display_handle,
                    default_vibrance: default_vib,
                });
                info!(
                    "NVAPI display {display_idx} — current vibrance={}, hue={}",
                    enh.digital_vibrance, enh.hue_angle
                );
            } else {
                debug!("NVAPI Get color enhancement failed for display {display_idx}");
            }
            display_idx += 1;
        }

        if targets.is_empty() {
            warn!("NVAPI: no display targets with color enhancement support found");
            fn_unload();
            return Ok(None);
        }

        // Digital vibrance range: -1024 … +1023 raw.
        // We map: 100% (neutral) = 0 raw, 200% = +1023 raw, 0% = -1024 raw.
        // The UI slider goes 0–300 (or higher if remove_limits).
        let max_vibrance = 300; // safe default; allow up to 420 with remove_limits

        info!(
            "NVAPI ready — adapter: {adapter_name}, {} display(s), max_vib={max_vibrance}%",
            targets.len()
        );

        Ok(Some(Self {
            adapter_name,
            max_vibrance,
            remove_limits: false,
            targets,
            _lib: lib,
            fn_get,
            fn_set,
            fn_unload,
        }))
    }

    /// Convert our 0–420% vibrance percentage to NVAPI raw (-1024…+1023).
    fn pct_to_raw(pct: i32) -> c_int {
        // 100% → 0 (neutral)
        // 200% → +1023 (max positive)
        //   0% → -1024 (full desaturate)
        // 300% → clamp at +1023
        let clamped = pct.clamp(0, 420);
        if clamped >= 100 {
            let excess = (clamped - 100) as f32 / 100.0; // 0.0 … 3.2
            ((excess * 1023.0).min(1023.0)) as c_int
        } else {
            let under = (100 - clamped) as f32 / 100.0; // 0.0 … 1.0
            (-(under * 1024.0).min(1024.0)) as c_int
        }
    }

    /// Convert NVAPI raw back to our percentage.
    fn raw_to_pct(raw: c_int) -> i32 {
        if raw >= 0 {
            100 + ((raw as f32 / 1023.0) * 100.0).round() as i32
        } else {
            100 - (((-raw) as f32 / 1024.0) * 100.0).round() as i32
        }
    }
}

impl Drop for NvidiaController {
    fn drop(&mut self) {
        // Restore neutral vibrance on all displays before unloading.
        for t in &self.targets {
            let mut enh = NvColorEnhancement {
                version: color_enh_version(),
                digital_vibrance: t.default_vibrance,
                hue_angle: 0,
            };
            unsafe { (self.fn_set)(t.handle, &mut enh) };
        }
        unsafe { (self.fn_unload)() };
    }
}

impl VibranceController for NvidiaController {
    fn adapter_name(&self) -> &str {
        &self.adapter_name
    }

    fn max_vibrance(&self) -> i32 {
        self.max_vibrance
    }

    fn unlimited_max(&self) -> i32 {
        420 // allow pushing past 300% with remove_limits
    }

    fn remove_limits(&self) -> bool {
        self.remove_limits
    }

    fn set_remove_limits(&mut self, value: bool) {
        self.remove_limits = value;
    }

    fn get_vibrance(&self) -> Result<i32, String> {
        let t = &self.targets[0];
        let mut enh = NvColorEnhancement {
            version: color_enh_version(),
            ..Default::default()
        };
        let status = unsafe { (self.fn_get)(t.handle, &mut enh) };
        if status != NVAPI_OK {
            return Err(format!("NvAPI_Disp_GetColorEnhancement returned {status}"));
        }
        Ok(Self::raw_to_pct(enh.digital_vibrance))
    }

    fn set_vibrance(&mut self, percent: i32) -> Result<(), String> {
        let max = if self.remove_limits {
            self.unlimited_max()
        } else {
            self.max_vibrance
        };
        let clamped = percent.clamp(0, max);
        let raw = Self::pct_to_raw(clamped);

        for t in &self.targets {
            let mut enh = NvColorEnhancement {
                version: color_enh_version(),
                digital_vibrance: raw,
                hue_angle: 0,
            };
            let status = unsafe { (self.fn_set)(t.handle, &mut enh) };
            if status != NVAPI_OK {
                warn!("NvAPI_Disp_SetColorEnhancement returned {status} for display handle {:?}", t.handle);
            }
        }
        Ok(())
    }
}
