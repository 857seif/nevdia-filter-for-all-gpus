//! AMD via ADL (atiadlxx.dll) — saturation control

use super::controller::VibranceController;
use log::{debug, info, warn};
use std::ffi::c_void;
use std::os::raw::{c_char, c_int};
use std::ptr;

const ADL_OK: c_int = 0;
const ADL_DISPLAY_COLOR_SATURATION: c_int = 1 << 2;
const ADL_DISPLAY_DISPLAYINFO_DISPLAYCONNECTED: c_int = 0x1;
const ADL_DISPLAY_DISPLAYINFO_DISPLAYMAPPED: c_int = 0x2;

#[repr(C)]
struct AdapterInfo {
    size: c_int,
    adapter_index: c_int,
    udi: [c_char; 256],
    bus_number: c_int,
    device_number: c_int,
    function_number: c_int,
    vendor_id: c_int,
    adapter_name: [c_char; 256],
    display_name: [c_char; 256],
    present: c_int,
    exist: c_int,
    driver_path: [c_char; 256],
    driver_path_ext: [c_char; 256],
    pnp_string: [c_char; 256],
    os_display_index: c_int,
}

#[repr(C)]
struct AdlDisplayId {
    display_logical_index: c_int,
    display_physical_index: c_int,
    display_logical_adapter_index: c_int,
    display_physical_adapter_index: c_int,
}

#[repr(C)]
struct AdlDisplayInfo {
    display_id: AdlDisplayId,
    display_controller_index: c_int,
    display_name: [c_char; 256],
    display_manufacturer_name: [c_char; 256],
    display_type: c_int,
    display_output_type: c_int,
    display_connector: c_int,
    display_info_mask: c_int,
    display_info_value: c_int,
}

type AdlMainControlCreate =
    unsafe extern "C" fn(Option<unsafe extern "C" fn(i32) -> *mut c_void>, c_int) -> c_int;
type AdlMainControlDestroy = unsafe extern "C" fn() -> c_int;
type AdlAdapterNumberOfAdaptersGet = unsafe extern "C" fn(*mut c_int) -> c_int;
type AdlAdapterAdapterInfoGet = unsafe extern "C" fn(*mut c_void, c_int) -> c_int;
type AdlDisplayDisplayInfoGet =
    unsafe extern "C" fn(c_int, c_int, *mut c_int, *mut *mut AdlDisplayInfo, c_int) -> c_int;
type AdlDisplayColorGet =
    unsafe extern "C" fn(c_int, c_int, c_int, *mut c_int, *mut c_int, *mut c_int, *mut c_int, *mut c_int) -> c_int;
type AdlDisplayColorSet = unsafe extern "C" fn(c_int, c_int, c_int, c_int) -> c_int;

struct Target {
    adapter: c_int,
    display: c_int,
    default: c_int,
    min: c_int,
    max: c_int,
}

pub struct AmdController {
    adapter_name: String,
    max_vibrance: i32,
    remove_limits: bool,
    targets: Vec<Target>,
    _lib: libloading::Library,
}

impl AmdController {
    /// The ADL FFI probe is opt-in until it has been validated against the
    /// user's exact Radeon driver/runtime. A malformed or incompatible ADL
    /// call can terminate the process outside Rust's panic handling.
    pub fn try_create() -> Result<Option<Self>, String> {
        if std::env::var("AETHER_ENABLE_UNSAFE_ADL").as_deref() != Ok("1") {
            info!("AMD ADL probe skipped (safe mode); using the software color layer. Set AETHER_ENABLE_UNSAFE_ADL=1 only for ADL diagnostics.");
            return Ok(None);
        }
        Self::try_create_adl()
    }

    fn try_create_adl() -> Result<Option<Self>, String> {
        let lib = match unsafe { libloading::Library::new("atiadlxx.dll") } {
            Ok(l) => l,
            Err(_) => match unsafe { libloading::Library::new("atiadlxy.dll") } {
                Ok(l) => l,
                Err(e) => {
                    debug!("ADL not found: {e}");
                    return Ok(None);
                }
            },
        };

        unsafe {
            let create: libloading::Symbol<AdlMainControlCreate> =
                lib.get(b"ADL_Main_Control_Create").map_err(|e| e.to_string())?;
            let destroy: libloading::Symbol<AdlMainControlDestroy> =
                lib.get(b"ADL_Main_Control_Destroy").map_err(|e| e.to_string())?;
            let num_adapters: libloading::Symbol<AdlAdapterNumberOfAdaptersGet> = lib
                .get(b"ADL_Adapter_NumberOfAdapters_Get")
                .map_err(|e| e.to_string())?;
            let adapter_info: libloading::Symbol<AdlAdapterAdapterInfoGet> = lib
                .get(b"ADL_Adapter_AdapterInfo_Get")
                .map_err(|e| e.to_string())?;
            let display_info: libloading::Symbol<AdlDisplayDisplayInfoGet> = lib
                .get(b"ADL_Display_DisplayInfo_Get")
                .map_err(|e| e.to_string())?;
            let color_get: libloading::Symbol<AdlDisplayColorGet> =
                lib.get(b"ADL_Display_Color_Get").map_err(|e| e.to_string())?;

            unsafe extern "C" fn adl_malloc(size: i32) -> *mut c_void {
                let layout = std::alloc::Layout::from_size_align(size as usize, 8).unwrap();
                std::alloc::alloc(layout) as *mut c_void
            }

            if create(Some(adl_malloc), 1) != ADL_OK {
                let _ = destroy();
                return Ok(None);
            }

            let mut count: c_int = 0;
            if num_adapters(&mut count) != ADL_OK || count <= 0 {
                let _ = destroy();
                return Ok(None);
            }

            let size = std::mem::size_of::<AdapterInfo>() as c_int;
            let buffer = std::alloc::alloc(
                std::alloc::Layout::from_size_align((size * count) as usize, 8).unwrap(),
            ) as *mut c_void;
            if buffer.is_null() {
                let _ = destroy();
                return Err("OOM".into());
            }
            ptr::write_bytes(buffer as *mut u8, 0, (size * count) as usize);

            if adapter_info(buffer, size * count) != ADL_OK {
                std::alloc::dealloc(
                    buffer as *mut u8,
                    std::alloc::Layout::from_size_align((size * count) as usize, 8).unwrap(),
                );
                let _ = destroy();
                return Ok(None);
            }

            let mut targets = Vec::new();
            let mut adapter_name = String::from("AMD Radeon");

            for i in 0..count {
                let adapter = &*(buffer.add((i * size) as usize) as *const AdapterInfo);
                if adapter.present == 0 {
                    continue;
                }
                let name = c_str(&adapter.adapter_name);
                if !name.is_empty() {
                    adapter_name = name;
                }

                let mut num_displays: c_int = 0;
                let mut display_list: *mut AdlDisplayInfo = ptr::null_mut();
                if display_info(adapter.adapter_index, -1, &mut num_displays, &mut display_list, 0)
                    != ADL_OK
                    || display_list.is_null()
                {
                    continue;
                }

                for d in 0..num_displays {
                    let di = &*display_list.add(d as usize);
                    let flags = di.display_info_value;
                    if (flags & ADL_DISPLAY_DISPLAYINFO_DISPLAYCONNECTED) == 0
                        || (flags & ADL_DISPLAY_DISPLAYINFO_DISPLAYMAPPED) == 0
                    {
                        continue;
                    }
                    let display_index = di.display_id.display_logical_index;
                    let mut current = 0;
                    let mut default = 0;
                    let mut min = 0;
                    let mut max = 0;
                    let mut step = 0;
                    if color_get(
                        adapter.adapter_index,
                        display_index,
                        ADL_DISPLAY_COLOR_SATURATION,
                        &mut current,
                        &mut default,
                        &mut min,
                        &mut max,
                        &mut step,
                    ) == ADL_OK
                    {
                        targets.push(Target {
                            adapter: adapter.adapter_index,
                            display: display_index,
                            default,
                            min,
                            max,
                        });
                    }
                }
            }

            std::alloc::dealloc(
                buffer as *mut u8,
                std::alloc::Layout::from_size_align((size * count) as usize, 8).unwrap(),
            );

            if targets.is_empty() {
                let _ = destroy();
                return Ok(None);
            }

            let first = &targets[0];
            let max_vibrance = if first.default > 0 {
                first.max * 100 / first.default
            } else {
                200
            };

            info!("AMD ADL — {} target(s), max ≈ {}%", targets.len(), max_vibrance);

            Ok(Some(Self {
                adapter_name,
                max_vibrance,
                remove_limits: false,
                targets,
                _lib: lib,
            }))
        }
    }
}

impl VibranceController for AmdController {
    fn adapter_name(&self) -> &str {
        &self.adapter_name
    }
    fn max_vibrance(&self) -> i32 {
        self.max_vibrance
    }
    fn unlimited_max(&self) -> i32 {
        self.max_vibrance
    }
    fn remove_limits(&self) -> bool {
        self.remove_limits
    }
    fn set_remove_limits(&mut self, value: bool) {
        self.remove_limits = value;
    }
    fn get_vibrance(&self) -> Result<i32, String> {
        let lib = &self._lib;
        unsafe {
            let color_get: libloading::Symbol<AdlDisplayColorGet> =
                lib.get(b"ADL_Display_Color_Get").map_err(|e| e.to_string())?;
            let t = &self.targets[0];
            let mut current = 0;
            let mut default = 0;
            let mut min = 0;
            let mut max = 0;
            let mut step = 0;
            if color_get(
                t.adapter,
                t.display,
                ADL_DISPLAY_COLOR_SATURATION,
                &mut current,
                &mut default,
                &mut min,
                &mut max,
                &mut step,
            ) != ADL_OK
            {
                return Err("Color_Get failed".into());
            }
            Ok(if default > 0 {
                current * 100 / default
            } else {
                100
            })
        }
    }
    fn set_vibrance(&mut self, percent: i32) -> Result<(), String> {
        let lib = &self._lib;
        unsafe {
            let color_set: libloading::Symbol<AdlDisplayColorSet> =
                lib.get(b"ADL_Display_Color_Set").map_err(|e| e.to_string())?;
            for t in &self.targets {
                let value = if t.default > 0 {
                    ((percent as i64 * t.default as i64) / 100).clamp(t.min as i64, t.max as i64)
                        as c_int
                } else {
                    percent
                };
                if color_set(t.adapter, t.display, ADL_DISPLAY_COLOR_SATURATION, value) != ADL_OK {
                    warn!("Color_Set failed adapter {} display {}", t.adapter, t.display);
                }
            }
        }
        Ok(())
    }
}

fn c_str(buf: &[c_char]) -> String {
    let bytes: Vec<u8> = buf.iter().take_while(|&&c| c != 0).map(|&c| c as u8).collect();
    String::from_utf8_lossy(&bytes).trim().to_string()
}
