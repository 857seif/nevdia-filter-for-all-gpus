use super::controller::VibranceController;
use log::{debug, info, warn};
use std::ffi::c_void;
use std::os::raw::{c_char, c_int, c_uint, c_ulong};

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

type NvPhysicalGpuHandle = *mut c_void;
type NvDisplayHandle = *mut c_void;

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct NvColorEnhancement {
    version: c_uint,
    digital_vibrance: c_int,
    hue_angle: c_int,
}

fn color_enh_version() -> c_uint {
    ((std::mem::size_of::<NvColorEnhancement>() as c_uint) << 16) | 1
}

type NvapiQueryInterface =
    unsafe extern "C" fn(function_id: c_ulong) -> *mut c_void;

struct DisplayTarget {
    handle: NvDisplayHandle,
    default_vibrance: c_int,
}

unsafe impl Send for DisplayTarget {}

pub struct NvidiaController {
    adapter_name: String,
    max_vibrance: i32,
    remove_limits: bool,
    targets: Vec<DisplayTarget>,
    _lib: libloading::Library,

    fn_get: unsafe extern "C" fn(NvDisplayHandle, *mut NvColorEnhancement) -> c_int,
    fn_set: unsafe extern "C" fn(NvDisplayHandle, *mut NvColorEnhancement) -> c_int,
    fn_unload: unsafe extern "C" fn() -> c_int,
}

impl NvidiaController {
    pub fn try_create() -> Result<Option<Self>, String> {
        if std::env::var("GAME_FILTER_DISABLE_NVAPI").as_deref() == Ok("1") {
            info!("NVAPI probe suppressed by GAME_FILTER_DISABLE_NVAPI=1");
            return Ok(None);
        }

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

        let query_interface: libloading::Symbol<NvapiQueryInterface> = lib
            .get(b"nvapi_QueryInterface")
            .map_err(|e| format!("nvapi_QueryInterface not found: {e}"))?;

        macro_rules! resolve {
            ($id:expr, $ty:ty) => {{
                let ptr = query_interface($id);
                if ptr.is_null() {
                    return Ok(None);
                }
                std::mem::transmute::<*mut c_void, $ty>(ptr)
            }};
        }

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

        if fn_init() != NVAPI_OK {
            debug!("NvAPI_Initialize failed");
            return Ok(None);
        }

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

        let mut targets: Vec<DisplayTarget> = Vec::new();
        let mut display_idx: c_uint = 0;
        loop {
            let mut display_handle: NvDisplayHandle = std::ptr::null_mut();
            let status = fn_enum_display(display_idx, &mut display_handle);
            if status != NVAPI_OK || display_handle.is_null() {
                break;
            }

            let mut enh = NvColorEnhancement {
                version: color_enh_version(),
                ..Default::default()
            };
            if fn_get(display_handle, &mut enh) == NVAPI_OK {

                let default_vib = 0;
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

        let max_vibrance = 300;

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

    fn pct_to_raw(pct: i32) -> c_int {

        let clamped = pct.clamp(0, 420);
        if clamped >= 100 {
            let excess = (clamped - 100) as f32 / 100.0;
            ((excess * 1023.0).min(1023.0)) as c_int
        } else {
            let under = (100 - clamped) as f32 / 100.0;
            (-(under * 1024.0).min(1024.0)) as c_int
        }
    }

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
        420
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
