#![cfg(windows)]
//! Advanced full-screen shader layer — real spatial effects.
//!
//! ```text
//! DXGI Desktop Duplication ──► D3D11 pixel shader (CAS sharpen, clarity,
//!                              grade, vignette, grain)
//!                                        ↓
//!                          Overlay window (topmost, layered, click-through)
//! ```
//!
//! HLSL is compiled at runtime with `d3dcompiler_47.dll` (shipped with Windows),
//! so no build-time shader compiler is needed. The layer hides itself whenever
//! Aether Filter's own window is in the foreground, so the UI stays usable.

use crate::effects::EffectProfile;
use log::{info, warn};
use std::ffi::CStr;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use std::thread;
use std::time::Duration;
use windows::core::{Interface, PCWSTR};
use windows::Win32::Foundation::{BOOL, COLORREF, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Direct3D::{
    D3D_DRIVER_TYPE_HARDWARE, D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST, ID3DBlob,
};
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, D3D11_BIND_CONSTANT_BUFFER, D3D11_BUFFER_DESC,
    D3D11_COMPARISON_ALWAYS, D3D11_CPU_ACCESS_WRITE, D3D11_FILTER_MIN_MAG_MIP_LINEAR,
    D3D11_SAMPLER_DESC, D3D11_TEXTURE_ADDRESS_CLAMP, D3D11_USAGE_DYNAMIC,
    D3D11_VIEWPORT, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_SDK_VERSION,
    ID3D11Buffer, ID3D11Device, ID3D11DeviceContext, ID3D11PixelShader,
    ID3D11RenderTargetView, ID3D11SamplerState, ID3D11ShaderResourceView,
    ID3D11VertexShader,
};
use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_MODE_DESC, DXGI_RATIONAL, DXGI_SAMPLE_DESC,
};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, IDXGIFactory1, IDXGIOutput1, IDXGISwapChain,
    DXGI_PRESENT_DO_NOT_WAIT, DXGI_SWAP_CHAIN_DESC, DXGI_SWAP_EFFECT_FLIP_DISCARD,
    DXGI_USAGE_RENDER_TARGET_OUTPUT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
    GetForegroundWindow, GetWindowThreadProcessId, PeekMessageW, PostQuitMessage,
    RegisterClassExW,
    SetLayeredWindowAttributes, ShowWindow, CS_HREDRAW, CS_VREDRAW, LWA_ALPHA, MSG,
    PM_REMOVE, SW_HIDE, SW_SHOW, WM_DESTROY, WM_QUIT, WNDCLASSEXW, WS_EX_LAYERED,
    WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

// ─── HLSL ─────────────────────────────────────────────────────────────────────

const SHADER_HLSL: &str = r#"
struct VSOut {
    float4 pos : SV_POSITION;
    float2 uv  : TEXCOORD0;
};

VSOut vs_main(uint id : SV_VertexID)
{
    VSOut o;
    float2 p = float2((id << 1) & 2, id & 2);
    o.pos = float4(p * 2.0 - 1.0, 0.0, 1.0);
    o.uv = float2(p.x, 1.0 - p.y);
    return o;
}

Texture2D srcTex : register(t0);
SamplerState samp : register(s0);

cbuffer Params : register(b0)
{
    float4 texInfo;  // 1/w, 1/h, w, h
    float4 eA;       // sharpen, clarity, vibrance, contrast
    float4 eB;       // brightness, gamma, temp, lift
    float4 eC;       // highlightRoll, vignette, grain, hue(degrees)
    float4 eD;       // seed, 0, 0, 0
};

static const float3 W = float3(0.2126, 0.7152, 0.0722);

float3 enhance(float3 e, float3 blur, float lmin, float lmax, float sh, float cl)
{
    float local = saturate((lmax - lmin) * 4.0);
    float3 c = e + (e - blur) * (2.0 * sh * local);
    float mid = saturate(1.0 - abs(dot(c, W) - 0.5) * 2.0);
    c += (c - blur) * (cl * mid * 1.2);
    return saturate(c);
}

float3 grade(float3 c)
{
    float lum = dot(c, W);
    c = lum + (c - lum) * eA.z;                       // vibrance + chroma

    if (abs(eC.w) > 0.01) {                            // hue rotation (YIQ)
        float i = 0.596*c.r - 0.274*c.g - 0.322*c.b;
        float q = 0.211*c.r - 0.523*c.g + 0.312*c.b;
        float a = radians(eC.w);
        float sa = sin(a);
        float ca = cos(a);
        float ni = i*ca - q*sa;
        float nq = i*sa + q*ca;
        c.r = lum + 0.956*ni + 0.621*nq;
        c.g = lum - 0.272*ni - 0.647*nq;
        c.b = lum - 1.106*ni + 1.703*nq;
    }

    c = (c - 0.5) * eA.w + 0.5;                        // contrast
    c += eB.x;                                         // brightness
    c = pow(max(c, 0.0), eB.y);                        // gamma
    c.r *= 1.0 + eB.z * 0.22;                          // temperature
    c.b *= 1.0 - eB.z * 0.28;
    c += eB.w * (1.0 - c);                             // shadow lift

    if (eC.x > 0.0) {                                  // highlight roll-off
        float3 t = saturate((c - 0.65) / 0.35);
        t = t*t*(3.0 - 2.0*t);
        c -= t * eC.x * 0.22;
    }
    return saturate(c);
}

float hash21(float2 p)
{
    return frac(sin(dot(p, float2(12.9898, 78.233))) * 43758.5453);
}

float4 ps_main(VSOut i) : SV_Target
{
    float2 uv = i.uv;
    float2 tx = texInfo.xy;

    float3 c00 = srcTex.Sample(samp, uv + float2(-tx.x, -tx.y)).rgb;
    float3 c10 = srcTex.Sample(samp, uv + float2( 0.0,  -tx.y)).rgb;
    float3 c20 = srcTex.Sample(samp, uv + float2( tx.x, -tx.y)).rgb;
    float3 c01 = srcTex.Sample(samp, uv + float2(-tx.x,  0.0)).rgb;
    float3 c11 = srcTex.Sample(samp, uv).rgb;
    float3 c21 = srcTex.Sample(samp, uv + float2( tx.x,  0.0)).rgb;
    float3 c02 = srcTex.Sample(samp, uv + float2(-tx.x,  tx.y)).rgb;
    float3 c12 = srcTex.Sample(samp, uv + float2( 0.0,   tx.y)).rgb;
    float3 c22 = srcTex.Sample(samp, uv + float2( tx.x,  tx.y)).rgb;

    float3 blur = (c00 + c10 + c20 + c01 + c11 + c21 + c02 + c12 + c22) / 9.0;

    float l[9];
    l[0] = dot(c00,W); l[1] = dot(c10,W); l[2] = dot(c20,W);
    l[3] = dot(c01,W); l[4] = dot(c11,W); l[5] = dot(c21,W);
    l[6] = dot(c02,W); l[7] = dot(c12,W); l[8] = dot(c22,W);
    float lmin = min(min(min(l[0],l[1]),min(l[2],l[3])),
                     min(min(l[4],l[5]),min(l[6],l[7])));
    lmin = min(lmin, l[8]);
    float lmax = max(max(max(l[0],l[1]),max(l[2],l[3])),
                     max(max(l[4],l[5]),max(l[6],l[7])));
    lmax = max(lmax, l[8]);

    float3 col = enhance(c11, blur, lmin, lmax, eA.x, eA.y);
    col = grade(col);

    float2 q = uv * (1.0 - uv.yx);
    float vig = pow(saturate(q.x * q.y * 15.0), 0.25);
    col *= lerp(1.0, vig, eC.y);

    col += (frac(hash21(uv * texInfo.zw) + eD.x) - 0.5) * eC.z * 0.10;

    return float4(saturate(col), 1.0);
}
"#;

// ─── Shared state ─────────────────────────────────────────────────────────────

#[derive(Default)]
struct ShaderState {
    running: bool,
    profile: EffectProfile,
}

/// Full-screen post-processing layer using a D3D11 pixel shader.
pub struct ShaderColorLayer {
    available: bool,
    state: Arc<Mutex<ShaderState>>,
    stop_flag: Arc<AtomicBool>,
    thread: Option<thread::JoinHandle<()>>,
}

impl ShaderColorLayer {
    pub fn new() -> Self {
        let available = probe_shader_support();
        if available {
            info!("D3D11 shader layer ready — real sharpening / clarity / grain enabled");
        } else {
            warn!("D3D11 shader layer unavailable — spatial effects disabled");
        }
        Self {
            available,
            state: Arc::new(Mutex::new(ShaderState {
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
            if let Err(e) = run_shader_loop(&state, &stop) {
                warn!("Shader render loop exited: {e}");
            }
            state.lock().unwrap().running = false;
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

impl Drop for ShaderColorLayer {
    fn drop(&mut self) {
        self.clear();
    }
}

// ─── Capability probe ─────────────────────────────────────────────────────────

fn probe_shader_support() -> bool {
    // A shader is only useful if we can also duplicate the desktop.
    unsafe {
        let mut device: Option<ID3D11Device> = None;
        let mut ctx: Option<ID3D11DeviceContext> = None;
        if D3D11CreateDevice(
            None,
            D3D_DRIVER_TYPE_HARDWARE,
            None,
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            Some(&mut ctx),
        )
        .is_err()
        {
            return false;
        }
        let Some(d) = device else { return false };
        let factory: IDXGIFactory1 = match CreateDXGIFactory1() {
            Ok(f) => f,
            Err(_) => return false,
        };
        let Ok(adapter) = factory.EnumAdapters1(0) else { return false };
        let Ok(output) = adapter.EnumOutputs(0) else { return false };
        let Ok(output1) = output.cast::<IDXGIOutput1>() else { return false };
        output1.DuplicateOutput(&d).is_ok()
    }
}

// ─── Shader compilation ───────────────────────────────────────────────────────

type FnD3DCompile = unsafe extern "system" fn(
    *const core::ffi::c_void, // pSrcData
    usize,                    // SrcDataSize
    *const u8,                // pSourceName
    *const core::ffi::c_void, // pDefines
    *mut core::ffi::c_void,   // pInclude
    *const u8,                // pEntrypoint
    *const u8,                // pTarget
    u32,                      // Flags1
    u32,                      // Flags2
    *mut *mut core::ffi::c_void, // ppCode
    *mut *mut core::ffi::c_void, // ppErrorMsgs
) -> i32;

unsafe fn compile_shader(entry: &[u8], target: &[u8]) -> Result<Vec<u8>, String> {
    // Loaded at runtime so no import library / SDK header is required.
    let lib = libloading::Library::new("d3dcompiler_47.dll")
        .map_err(|e| format!("d3dcompiler_47.dll not available: {e}"))?;
    let compile: libloading::Symbol<FnD3DCompile> = lib
        .get(b"D3DCompile")
        .map_err(|e| format!("D3DCompile not found: {e}"))?;

    let mut code_raw: *mut core::ffi::c_void = std::ptr::null_mut();
    let mut err_raw: *mut core::ffi::c_void = std::ptr::null_mut();
    let hr = compile(
        SHADER_HLSL.as_ptr() as *const core::ffi::c_void,
        SHADER_HLSL.len(),
        std::ptr::null(),
        std::ptr::null(),
        std::ptr::null_mut(),
        entry.as_ptr(),
        target.as_ptr(),
        0,
        0,
        &mut code_raw,
        &mut err_raw,
    );

    if !err_raw.is_null() {
        let err_blob = ID3DBlob::from_raw(err_raw);
        let ptr = err_blob.GetBufferPointer() as *const i8;
        if !ptr.is_null() {
            if let Ok(msg) = CStr::from_ptr(ptr).to_str() {
                let msg = msg.trim();
                if !msg.is_empty() {
                    warn!("HLSL {}: {}", String::from_utf8_lossy(entry), msg);
                }
            }
        }
    }

    if hr < 0 || code_raw.is_null() {
        return Err(format!("D3DCompile failed for {}: HRESULT {hr}", String::from_utf8_lossy(entry)));
    }

    let blob = ID3DBlob::from_raw(code_raw);
    let ptr = blob.GetBufferPointer() as *const u8;
    let len = blob.GetBufferSize();
    Ok(std::slice::from_raw_parts(ptr, len).to_vec())
}

// ─── Main render loop ─────────────────────────────────────────────────────────

fn run_shader_loop(
    state: &Arc<Mutex<ShaderState>>,
    stop: &Arc<AtomicBool>,
) -> Result<(), String> {
    unsafe {
        // ── D3D11 device ────────────────────────────────────────────────────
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

        // ── Shaders ─────────────────────────────────────────────────────────
        let vs_code = compile_shader(b"vs_main\0", b"vs_5_0\0")?;
        let ps_code = compile_shader(b"ps_main\0", b"ps_5_0\0")?;

        let mut vs_opt: Option<ID3D11VertexShader> = None;
        device
            .CreateVertexShader(&vs_code, None, Some(&mut vs_opt))
            .map_err(|e| format!("CreateVertexShader: {e}"))?;
        let vs = vs_opt.ok_or("no vertex shader")?;

        let mut ps_opt: Option<ID3D11PixelShader> = None;
        device
            .CreatePixelShader(&ps_code, None, Some(&mut ps_opt))
            .map_err(|e| format!("CreatePixelShader: {e}"))?;
        let ps = ps_opt.ok_or("no pixel shader")?;

        // ── Output description ─────────────────────────────────────────────
        let factory: IDXGIFactory1 =
            CreateDXGIFactory1().map_err(|e| format!("CreateDXGIFactory1: {e}"))?;
        let adapter = factory
            .EnumAdapters1(0)
            .map_err(|e| format!("EnumAdapters1: {e}"))?;
        let output = adapter.EnumOutputs(0).map_err(|e| e.to_string())?;
        let desc = output.GetDesc().map_err(|e| e.to_string())?;
        let width = (desc.DesktopCoordinates.right - desc.DesktopCoordinates.left) as u32;
        let height = (desc.DesktopCoordinates.bottom - desc.DesktopCoordinates.top) as u32;

        // ── Desktop duplication ────────────────────────────────────────────
        let output1: IDXGIOutput1 = output.cast().map_err(|e| e.to_string())?;
        let duplication = output1
            .DuplicateOutput(&device)
            .map_err(|e| format!("DuplicateOutput: {e}"))?;

        // ── Overlay window ─────────────────────────────────────────────────
        let hwnd = create_overlay_window(width, height)
            .ok_or("failed to create shader overlay window")?;

        // ── Swap chain ─────────────────────────────────────────────────────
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

        let back_buf: windows::Win32::Graphics::Direct3D11::ID3D11Texture2D =
            swap.GetBuffer(0).map_err(|e| format!("GetBuffer: {e}"))?;
        let mut rtv_opt: Option<ID3D11RenderTargetView> = None;
        device
            .CreateRenderTargetView(&back_buf, None, Some(&mut rtv_opt))
            .map_err(|e| format!("CreateRenderTargetView: {e}"))?;
        let rtv = rtv_opt.ok_or("no render target view")?;

        let viewport = D3D11_VIEWPORT {
            TopLeftX: 0.0,
            TopLeftY: 0.0,
            Width: width as f32,
            Height: height as f32,
            MinDepth: 0.0,
            MaxDepth: 1.0,
        };

        // ── Constant buffer ----────────────────────────────────────────────
        let cb_desc = D3D11_BUFFER_DESC {
            ByteWidth: 80, // 5 × float4
            Usage: D3D11_USAGE_DYNAMIC,
            BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
            CPUAccessFlags: D3D11_CPU_ACCESS_WRITE.0 as u32,
            MiscFlags: 0,
            StructureByteStride: 0,
        };
        let mut cb_opt: Option<ID3D11Buffer> = None;
        device
            .CreateBuffer(&cb_desc, None, Some(&mut cb_opt))
            .map_err(|e| format!("CreateBuffer: {e}"))?;
        let cbuffer = cb_opt.ok_or("no constant buffer")?;

        let sampler_desc = D3D11_SAMPLER_DESC {
            Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR,
            AddressU: D3D11_TEXTURE_ADDRESS_CLAMP,
            AddressV: D3D11_TEXTURE_ADDRESS_CLAMP,
            AddressW: D3D11_TEXTURE_ADDRESS_CLAMP,
            ComparisonFunc: D3D11_COMPARISON_ALWAYS,
            ..Default::default()
        };
        let mut sampler_opt: Option<ID3D11SamplerState> = None;
        device
            .CreateSamplerState(&sampler_desc, Some(&mut sampler_opt))
            .map_err(|e| format!("CreateSamplerState: {e}"))?;
        let sampler = sampler_opt.ok_or("no sampler")?;

        info!("Shader overlay streaming {width}x{height}");

        ctx.IASetPrimitiveTopology(D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST);
        ctx.VSSetShader(&vs, None);
        ctx.PSSetShader(&ps, None);
        ctx.PSSetSamplers(0, Some(&[Some(sampler)]));
        ctx.PSSetConstantBuffers(0, Some(&[Some(cbuffer.clone())]));
        ctx.OMSetRenderTargets(Some(&[Some(rtv)]), None);
        ctx.RSSetViewports(Some(&[viewport]));

        let own_pid = std::process::id();
        let mut shown = true;
        let mut frame_seed = 0.0f32;

        loop {
            if stop.load(Ordering::Relaxed) {
                break;
            }

            // Pump messages so the overlay window stays responsive.
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                if msg.message == WM_QUIT {
                    stop.store(true, Ordering::Relaxed);
                    break;
                }
                DispatchMessageW(&msg);
            }

            // Hide the overlay while our own UI is in front, otherwise the
            // topmost filtered desktop would cover the control panel.
            let fg_pid = foreground_pid();
            if fg_pid == Some(own_pid) {
                if shown {
                    let _ = ShowWindow(hwnd, SW_HIDE);
                    shown = false;
                }
                thread::sleep(Duration::from_millis(60));
                continue;
            }
            if !shown {
                let _ = ShowWindow(hwnd, SW_SHOW);
                shown = true;
            }

            // Upload parameters (profile may change at any time).
            let profile = state.lock().unwrap().profile.clone();
            let params = build_params(&profile, width, height, frame_seed);
            frame_seed = (frame_seed + 0.37) % 1024.0;
            ctx.UpdateSubresource(
                &cbuffer,
                0,
                None,
                params.as_ptr() as *const core::ffi::c_void,
                0,
                0,
            );

            // Acquire a desktop frame.
            let mut frame_info = Default::default();
            let mut resource_opt = None;
            if duplication.AcquireNextFrame(16, &mut frame_info, &mut resource_opt).is_err() {
                continue;
            }
            let resource = match resource_opt {
                Some(r) => r,
                None => {
                    let _ = duplication.ReleaseFrame();
                    continue;
                }
            };
            let tex: windows::Win32::Graphics::Direct3D11::ID3D11Texture2D =
                match resource.cast() {
                    Ok(t) => t,
                    Err(_) => {
                        let _ = duplication.ReleaseFrame();
                        continue;
                    }
                };

            let mut srv_opt: Option<ID3D11ShaderResourceView> = None;
            if device
                .CreateShaderResourceView(&tex, None, Some(&mut srv_opt))
                .is_err()
            {
                let _ = duplication.ReleaseFrame();
                continue;
            }
            let Some(srv) = srv_opt else {
                let _ = duplication.ReleaseFrame();
                continue;
            };
            ctx.PSSetShaderResources(0, Some(&[Some(srv)]));

            ctx.Draw(3, 0);
            let _ = swap.Present(0, DXGI_PRESENT_DO_NOT_WAIT);
            let _ = duplication.ReleaseFrame();
        }

        DestroyWindow(hwnd).ok();
        Ok(())
    }
}

/// Pack the effect profile into the HLSL constant buffer (5 × float4).
fn build_params(p: &EffectProfile, w: u32, h: u32, seed: f32) -> [f32; 20] {
    let mut v = [0.0f32; 20];
    v[0] = 1.0 / w as f32;
    v[1] = 1.0 / h as f32;
    v[2] = w as f32;
    v[3] = h as f32;

    v[4] = p.sharpening as f32 / 100.0;
    v[5] = p.clarity as f32 / 100.0;
    v[6] = (p.vibrance as f32 / 100.0) * (1.0 + p.chroma_boost as f32 / 200.0);
    v[7] = p.contrast as f32 / 100.0;

    v[8] = p.brightness as f32 / 200.0;
    v[9] = (p.gamma as f32 / 100.0).clamp(0.70, 1.40);
    v[10] = ((6500.0 - p.temperature as f32) / 6500.0).clamp(-0.35, 0.35);
    v[11] = (p.black_lift as f32 / 1000.0).clamp(0.0, 0.04);

    v[12] = (p.highlight_roll as f32 / 100.0).clamp(0.0, 0.6);
    v[13] = p.vignette as f32 / 100.0;
    v[14] = p.grain as f32 / 100.0;
    v[15] = p.hue_shift as f32;

    v[16] = seed;
    v
}

unsafe fn foreground_pid() -> Option<u32> {
    let hwnd = GetForegroundWindow();
    if hwnd.0.is_null() {
        return None;
    }
    let mut pid: u32 = 0;
    GetWindowThreadProcessId(hwnd, Some(&mut pid));
    if pid == 0 { None } else { Some(pid) }
}

// ─── Overlay window ───────────────────────────────────────────────────────────

unsafe fn create_overlay_window(width: u32, height: u32) -> Option<HWND> {
    const CLASS_NAME: &[u16] = &[
        b'A' as u16, b'e' as u16, b't' as u16, b'h' as u16, b'e' as u16,
        b'r' as u16, b'S' as u16, b'h' as u16, b'a' as u16, b'd' as u16,
        b'e' as u16, b'r' as u16, b'O' as u16, b'v' as u16, b'e' as u16,
        b'r' as u16, b'l' as u16, b'a' as u16, b'y' as u16, 0u16,
    ];
    const WINDOW_NAME: &[u16] = &[
        b'A' as u16, b'e' as u16, b't' as u16, b'h' as u16, b'e' as u16,
        b'r' as u16, b' ' as u16, b'S' as u16, b'h' as u16, b'a' as u16,
        b'd' as u16, b'e' as u16, b'r' as u16, 0u16,
    ];

    unsafe extern "system" fn wnd_proc(
        hwnd: HWND,
        msg: u32,
        wp: WPARAM,
        lp: LPARAM,
    ) -> LRESULT {
        if msg == WM_DESTROY {
            PostQuitMessage(0);
        }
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
        0,
        0,
        width as i32,
        height as i32,
        None,
        None,
        hinstance,
        None,
    )
    .ok()?;
    // Fully opaque: the filtered frame replaces the desktop behind it.
    SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA).ok()?;
    let _ = ShowWindow(hwnd, SW_SHOW);
    Some(hwnd)
}

// ─── Non-Windows stub ─────────────────────────────────────────────────────────

#[cfg(not(windows))]
pub use self::stub::ShaderColorLayer;

#[cfg(not(windows))]
mod stub {
    use crate::effects::EffectProfile;
    pub struct ShaderColorLayer;
    impl ShaderColorLayer {
        pub fn new() -> Self { Self }
        pub fn available(&self) -> bool { false }
        pub fn apply(&mut self, _profile: &EffectProfile) {}
        pub fn clear(&mut self) {}
    }
}
