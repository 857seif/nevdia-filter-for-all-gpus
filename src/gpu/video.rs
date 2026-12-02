#![cfg(windows)]
//! Video color enhancement via the Windows D3D11 Video Processor.
//!
//! # Architecture
//! ```
//! DXGI Desktop Duplication ──► D3D11 VideoProcessor (Brightness/Contrast/Saturation/Hue)
//!                                        ↓
//!                          Overlay Window (Topmost, Layered, WS_EX_TRANSPARENT)
//! ```
//!
//! # Limitations
//! - Requires Windows 8+ (DXGI 1.2).
//! - Protected / DRM content → black frame.
//! - Hardware filter caps depend on GPU driver.

use crate::effects::EffectProfile;
use log::{info, warn};
use std::mem::ManuallyDrop;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use std::thread;
use windows::Win32::Foundation::{BOOL, HWND};
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext, ID3D11VideoContext,
    ID3D11VideoDevice, ID3D11VideoProcessorInputView, ID3D11VideoProcessorOutputView,
    D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION,
    D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE,
    D3D11_VIDEO_PROCESSOR_COLOR_SPACE,
    D3D11_VIDEO_PROCESSOR_CONTENT_DESC,
    D3D11_VIDEO_PROCESSOR_FILTER_BRIGHTNESS,
    D3D11_VIDEO_PROCESSOR_FILTER_CONTRAST,
    D3D11_VIDEO_PROCESSOR_FILTER_HUE,
    D3D11_VIDEO_PROCESSOR_FILTER_SATURATION,
    D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC,
    D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC_0,
    D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC,
    D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC_0,
    D3D11_VIDEO_PROCESSOR_STREAM,
    D3D11_VIDEO_USAGE_PLAYBACK_NORMAL,
    D3D11_VPIV_DIMENSION_TEXTURE2D, D3D11_VPOV_DIMENSION_TEXTURE2D,
    D3D11_TEX2D_VPIV, D3D11_TEX2D_VPOV,
};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, IDXGIFactory1, IDXGIOutput1, IDXGISwapChain,
    DXGI_PRESENT_DO_NOT_WAIT, DXGI_SWAP_CHAIN_DESC, DXGI_SWAP_EFFECT_FLIP_DISCARD,
    DXGI_USAGE_RENDER_TARGET_OUTPUT,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_MODE_DESC, DXGI_RATIONAL, DXGI_SAMPLE_DESC,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, PeekMessageW,
    PostQuitMessage, RegisterClassExW, SetLayeredWindowAttributes, ShowWindow,
    CS_HREDRAW, CS_VREDRAW, LWA_ALPHA, MSG, PM_REMOVE, SW_SHOW, WNDCLASSEXW, WS_POPUP,
    WS_EX_LAYERED, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WM_DESTROY, WM_QUIT,
};
use windows::core::{Interface, PCWSTR};

// ─── Filter range helpers ─────────────────────────────────────────────────────

fn map_filter(value_pct: i32, min: i32, max: i32, neutral: i32) -> i32 {
    if value_pct == 100 {
        return neutral;
    }
    let ratio = value_pct as f32 / 100.0;
    if ratio >= 1.0 {
        let excess = ratio - 1.0;
        (neutral as f32 + excess * (max - neutral) as f32).round() as i32
    } else {
        (min as f32 + ratio * (neutral - min) as f32).round() as i32
    }
    .clamp(min, max)
}

// ─── Shared state ─────────────────────────────────────────────────────────────

#[derive(Default)]
struct VideoState {
    running: bool,
    profile: EffectProfile,
}

// ─── VideoColorLayer ──────────────────────────────────────────────────────────

pub struct VideoColorLayer {
    available: bool,
    state: Arc<Mutex<VideoState>>,
    stop_flag: Arc<AtomicBool>,
    thread: Option<thread::JoinHandle<()>>,
}

impl VideoColorLayer {
    pub fn new() -> Self {
        let available = probe_d3d11_video();
        if available {
            info!("D3D11 Video Processor path available — video color enhancement ready");
        } else {
            warn!("D3D11 Video Processor unavailable — video enhancement disabled");
        }
        Self {
            available,
            state: Arc::new(Mutex::new(VideoState {
                running: false,
                profile: EffectProfile::neutral(),
            })),
            stop_flag: Arc::new(AtomicBool::new(false)),
            thread: None,
        }
    }

    pub fn available(&self) -> bool {
        self.available
    }

    pub fn apply(&mut self, profile: &EffectProfile) {
        if !self.available {
            return;
        }
        {
            let mut s = self.state.lock().unwrap();
            s.profile = profile.clone();
            if s.running {
                return;
            }
            s.running = true;
        }
        self.stop_flag.store(false, Ordering::Relaxed);
        let state = Arc::clone(&self.state);
        let stop = Arc::clone(&self.stop_flag);
        self.thread = Some(thread::spawn(move || {
            run_video_loop(state, stop);
        }));
    }

    pub fn clear(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
        self.state.lock().unwrap().running = false;
    }
}

impl Drop for VideoColorLayer {
    fn drop(&mut self) {
        self.clear();
    }
}

// ─── Capability probe ─────────────────────────────────────────────────────────

fn probe_d3d11_video() -> bool {
    unsafe {
        let mut device: Option<ID3D11Device> = None;
        let mut _ctx: Option<ID3D11DeviceContext> = None;
        if D3D11CreateDevice(
            None,
            D3D_DRIVER_TYPE_HARDWARE,
            None,
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            Some(&mut _ctx),
        )
        .is_err()
        {
            return false;
        }
        match device {
            Some(d) => d.cast::<ID3D11VideoDevice>().is_ok(),
            None => false,
        }
    }
}

// ─── Background render loop ───────────────────────────────────────────────────

fn run_video_loop(state: Arc<Mutex<VideoState>>, stop: Arc<AtomicBool>) {
    if let Err(e) = try_run_video_loop(&state, &stop) {
        warn!("Video render loop exited: {e}");
    }
    state.lock().unwrap().running = false;
}

fn try_run_video_loop(
    state: &Arc<Mutex<VideoState>>,
    stop: &Arc<AtomicBool>,
) -> Result<(), String> {
    unsafe {
        // ── D3D11 device ──────────────────────────────────────────────────
        let mut device_opt: Option<ID3D11Device> = None;
        let mut ctx_opt: Option<ID3D11DeviceContext> = None;
        D3D11CreateDevice(
            None,
            D3D_DRIVER_TYPE_HARDWARE,
            None,
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&mut device_opt),
            None,
            Some(&mut ctx_opt),
        )
        .map_err(|e| format!("D3D11CreateDevice: {e}"))?;

        let device = device_opt.ok_or("no D3D11 device")?;
        let ctx = ctx_opt.ok_or("no D3D11 context")?;
        let video_device: ID3D11VideoDevice =
            device.cast().map_err(|e: windows_core::Error| e.to_string())?;
        let video_ctx: ID3D11VideoContext =
            ctx.cast().map_err(|e: windows_core::Error| e.to_string())?;

        // ── Discover primary output size ──────────────────────────────────
        let factory: IDXGIFactory1 =
            CreateDXGIFactory1().map_err(|e| format!("CreateDXGIFactory1: {e}"))?;
        let adapter = factory
            .EnumAdapters1(0)
            .map_err(|e| format!("EnumAdapters1: {e}"))?;
        let output = adapter
            .EnumOutputs(0)
            .map_err(|e| format!("EnumOutputs: {e}"))?;
        let desc = output.GetDesc().map_err(|e| e.to_string())?;
        let width = (desc.DesktopCoordinates.right - desc.DesktopCoordinates.left) as u32;
        let height = (desc.DesktopCoordinates.bottom - desc.DesktopCoordinates.top) as u32;

        // ── Desktop Duplication ───────────────────────────────────────────
        let output1: IDXGIOutput1 =
            output.cast().map_err(|e: windows_core::Error| e.to_string())?;
        let duplication = output1
            .DuplicateOutput(&device)
            .map_err(|e| format!("DuplicateOutput: {e}"))?;

        // ── Create overlay window ─────────────────────────────────────────
        let hwnd = create_overlay_window(width, height)
            .ok_or_else(|| "Failed to create overlay window".to_string())?;

        // ── Swap chain on the overlay window ──────────────────────────────
        let swap_desc = DXGI_SWAP_CHAIN_DESC {
            BufferDesc: DXGI_MODE_DESC {
                Width: width,
                Height: height,
                RefreshRate: DXGI_RATIONAL { Numerator: 60, Denominator: 1 },
                Format: DXGI_FORMAT_B8G8R8A8_UNORM,
                ..Default::default()
            },
            SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            OutputWindow: hwnd,
            Windowed: BOOL(1),
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
            Flags: 0,
        };
        let mut swap_opt: Option<IDXGISwapChain> = None;
        factory
            .CreateSwapChain(&device, &swap_desc, &mut swap_opt)
            .ok()
            .map_err(|e| format!("CreateSwapChain: {e}"))?;
        let swap = swap_opt.ok_or("no swapchain")?;

        // ── D3D11 Video Processor ─────────────────────────────────────────
        let content_desc = D3D11_VIDEO_PROCESSOR_CONTENT_DESC {
            InputFrameFormat: D3D11_VIDEO_FRAME_FORMAT_PROGRESSIVE,
            InputWidth: width,
            InputHeight: height,
            OutputWidth: width,
            OutputHeight: height,
            Usage: D3D11_VIDEO_USAGE_PLAYBACK_NORMAL,
            ..Default::default()
        };
        let enumerator = video_device
            .CreateVideoProcessorEnumerator(&content_desc)
            .map_err(|e| format!("CreateVideoProcessorEnumerator: {e}"))?;
        let processor = video_device
            .CreateVideoProcessor(&enumerator, 0)
            .map_err(|e| format!("CreateVideoProcessor: {e}"))?;

        // Check which filters are supported
        let mut caps = Default::default();
        enumerator.GetVideoProcessorCaps(&mut caps);
        let f = caps.FilterCaps;
        let has_bri = (f & (1 << D3D11_VIDEO_PROCESSOR_FILTER_BRIGHTNESS.0)) != 0;
        let has_con = (f & (1 << D3D11_VIDEO_PROCESSOR_FILTER_CONTRAST.0))   != 0;
        let has_sat = (f & (1 << D3D11_VIDEO_PROCESSOR_FILTER_SATURATION.0)) != 0;
        let has_hue = (f & (1 << D3D11_VIDEO_PROCESSOR_FILTER_HUE.0))        != 0;
        info!("VideoProcessor filters: brightness={has_bri} contrast={has_con} saturation={has_sat} hue={has_hue}");

        let bri_range = if has_bri {
            enumerator.GetVideoProcessorFilterRange(D3D11_VIDEO_PROCESSOR_FILTER_BRIGHTNESS).ok()
        } else { None };
        let con_range = if has_con {
            enumerator.GetVideoProcessorFilterRange(D3D11_VIDEO_PROCESSOR_FILTER_CONTRAST).ok()
        } else { None };
        let sat_range = if has_sat {
            enumerator.GetVideoProcessorFilterRange(D3D11_VIDEO_PROCESSOR_FILTER_SATURATION).ok()
        } else { None };

        // Color space
        let color_space = D3D11_VIDEO_PROCESSOR_COLOR_SPACE { _bitfield: 0 };
        video_ctx.VideoProcessorSetStreamColorSpace(&processor, 0, &color_space);
        video_ctx.VideoProcessorSetOutputColorSpace(&processor, &color_space);

        let mut last_profile = EffectProfile::neutral();

        // ── Main loop ─────────────────────────────────────────────────────
        loop {
            if stop.load(Ordering::Relaxed) { break; }

            // Pump window messages
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                if msg.message == WM_QUIT { stop.store(true, Ordering::Relaxed); break; }
                DispatchMessageW(&msg);
            }

            // Update filters if profile changed
            let profile = state.lock().unwrap().profile.clone();
            if profile != last_profile {
                if let Some(ref r) = bri_range {
                    let v = map_filter(100 + profile.brightness * 3, r.Minimum, r.Maximum, r.Default);
                    video_ctx.VideoProcessorSetStreamFilter(&processor, 0, D3D11_VIDEO_PROCESSOR_FILTER_BRIGHTNESS, BOOL(1), v);
                }
                if let Some(ref r) = con_range {
                    let v = map_filter(profile.contrast, r.Minimum, r.Maximum, r.Default);
                    video_ctx.VideoProcessorSetStreamFilter(&processor, 0, D3D11_VIDEO_PROCESSOR_FILTER_CONTRAST, BOOL(1), v);
                }
                if let Some(ref r) = sat_range {
                    let v = map_filter(profile.vibrance, r.Minimum, r.Maximum, r.Default);
                    video_ctx.VideoProcessorSetStreamFilter(&processor, 0, D3D11_VIDEO_PROCESSOR_FILTER_SATURATION, BOOL(1), v);
                }
                last_profile = profile.clone();
            }

            // Acquire next frame
            let mut frame_info = Default::default();
            let mut resource_opt = None;
            if duplication.AcquireNextFrame(16, &mut frame_info, &mut resource_opt).is_err() {
                continue;
            }
            let resource = match resource_opt {
                Some(r) => r,
                None => { let _ = duplication.ReleaseFrame(); continue; }
            };

            // Input texture
            let tex: windows::Win32::Graphics::Direct3D11::ID3D11Texture2D =
                match resource.cast() {
                    Ok(t) => t,
                    Err(_) => { let _ = duplication.ReleaseFrame(); continue; }
                };

            let iv_desc = D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC {
                FourCC: 0,
                ViewDimension: D3D11_VPIV_DIMENSION_TEXTURE2D,
                Anonymous: D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC_0 {
                    Texture2D: D3D11_TEX2D_VPIV { MipSlice: 0, ArraySlice: 0 },
                },
            };
            let mut input_view_out: Option<ID3D11VideoProcessorInputView> = None;
            if video_device
                .CreateVideoProcessorInputView(&tex, &enumerator, &iv_desc, Some(&mut input_view_out))
                .is_err()
            {
                let _ = duplication.ReleaseFrame(); continue;
            }
            let input_view = match input_view_out {
                Some(v) => v,
                None => { let _ = duplication.ReleaseFrame(); continue; }
            };

            // Output back-buffer
            let back_buf: windows::Win32::Graphics::Direct3D11::ID3D11Texture2D =
                match swap.GetBuffer(0) {
                    Ok(b) => b,
                    Err(_) => { let _ = duplication.ReleaseFrame(); continue; }
                };
            let ov_desc = D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC {
                ViewDimension: D3D11_VPOV_DIMENSION_TEXTURE2D,
                Anonymous: D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC_0 {
                    Texture2D: D3D11_TEX2D_VPOV { MipSlice: 0 },
                },
            };
            let mut output_view_out: Option<ID3D11VideoProcessorOutputView> = None;
            if video_device
                .CreateVideoProcessorOutputView(&back_buf, &enumerator, &ov_desc, Some(&mut output_view_out))
                .is_err()
            {
                let _ = duplication.ReleaseFrame(); continue;
            }
            let output_view = match output_view_out {
                Some(v) => v,
                None => { let _ = duplication.ReleaseFrame(); continue; }
            };

            // Build stream descriptor
            let stream = D3D11_VIDEO_PROCESSOR_STREAM {
                Enable: BOOL(1),
                OutputIndex: 0,
                InputFrameOrField: 0,
                PastFrames: 0,
                FutureFrames: 0,
                ppPastSurfaces: std::ptr::null_mut(),
                pInputSurface: ManuallyDrop::new(Some(input_view.clone())),
                ppFutureSurfaces: std::ptr::null_mut(),
                ppPastSurfacesRight: std::ptr::null_mut(),
                pInputSurfaceRight: ManuallyDrop::new(None),
                ppFutureSurfacesRight: std::ptr::null_mut(),
            };

            let _ = video_ctx.VideoProcessorBlt(&processor, &output_view, 0, &[stream]);
            let _ = swap.Present(0, DXGI_PRESENT_DO_NOT_WAIT);
            let _ = duplication.ReleaseFrame();
        }

        DestroyWindow(hwnd).ok();
        Ok(())
    }
}

// ─── Overlay window ───────────────────────────────────────────────────────────

unsafe fn create_overlay_window(width: u32, height: u32) -> Option<HWND> {
    // UTF-16 strings — NUL-terminated manually
    const CLASS_NAME: &[u16] = &[
        b'A' as u16, b'e' as u16, b't' as u16, b'h' as u16, b'e' as u16,
        b'r' as u16, b'V' as u16, b'i' as u16, b'd' as u16, b'e' as u16,
        b'o' as u16, b'O' as u16, b'v' as u16, b'e' as u16, b'r' as u16,
        b'l' as u16, b'a' as u16, b'y' as u16, 0u16,
    ];
    const WINDOW_NAME: &[u16] = &[
        b'A' as u16, b'e' as u16, b't' as u16, b'h' as u16, b'e' as u16,
        b'r' as u16, b' ' as u16, b'V' as u16, b'i' as u16, b'd' as u16,
        b'e' as u16, b'o' as u16, 0u16,
    ];

    unsafe extern "system" fn wnd_proc(
        hwnd: HWND, msg: u32,
        wp: windows::Win32::Foundation::WPARAM,
        lp: windows::Win32::Foundation::LPARAM,
    ) -> windows::Win32::Foundation::LRESULT {
        if msg == WM_DESTROY { PostQuitMessage(0); }
        DefWindowProcW(hwnd, msg, wp, lp)
    }

    let hinstance = GetModuleHandleW(PCWSTR::null()).unwrap_or_default();

    let wc = WNDCLASSEXW {
        cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
        style: CS_HREDRAW | CS_VREDRAW,
        lpfnWndProc: Some(wnd_proc),
        hInstance: hinstance.into(),
        lpszClassName: PCWSTR(CLASS_NAME.as_ptr()),
        ..Default::default()
    };
    RegisterClassExW(&wc);

    let hwnd = CreateWindowExW(
        WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TRANSPARENT,
        PCWSTR(CLASS_NAME.as_ptr()),
        PCWSTR(WINDOW_NAME.as_ptr()),
        WS_POPUP,
        0, 0, width as i32, height as i32,
        None, None, hinstance, None,
    );
    let hwnd = match hwnd {
        Ok(h) => h,
        Err(_) => return None,
    };
    SetLayeredWindowAttributes(hwnd, windows::Win32::Foundation::COLORREF(0), 240, LWA_ALPHA).ok()?;
    ShowWindow(hwnd, SW_SHOW);
    Some(hwnd)
}

// ─── Non-Windows stub ─────────────────────────────────────────────────────────
// Provides a no-op VideoColorLayer so the crate compiles on non-Windows targets.
#[cfg(not(windows))]
pub use self::stub::VideoColorLayer;

#[cfg(not(windows))]
mod stub {
    use crate::effects::EffectProfile;
    pub struct VideoColorLayer;
    impl VideoColorLayer {
        pub fn new() -> Self { Self }
        pub fn available(&self) -> bool { false }
        pub fn apply(&mut self, _profile: &EffectProfile) {}
        pub fn clear(&mut self) {}
    }
}
