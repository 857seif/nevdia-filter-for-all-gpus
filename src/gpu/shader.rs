#![cfg(windows)]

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
    DXGI_ERROR_ACCESS_LOST, DXGI_PRESENT_DO_NOT_WAIT, DXGI_SWAP_CHAIN_DESC, DXGI_SWAP_EFFECT_FLIP_DISCARD,
    DXGI_USAGE_RENDER_TARGET_OUTPUT,
};
use windows::Win32::Graphics::Gdi::{MonitorFromWindow, MONITOR_DEFAULTTONEAREST};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::GetAsyncKeyState;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW,
    GetForegroundWindow, GetWindowThreadProcessId, PeekMessageW, PostQuitMessage,
    RegisterClassExW,
    SetLayeredWindowAttributes, SetWindowDisplayAffinity, SetWindowPos, ShowWindow,
    HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, WDA_EXCLUDEFROMCAPTURE,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, CS_HREDRAW, CS_VREDRAW, LWA_ALPHA, MSG,
    PM_REMOVE, SW_HIDE, SW_SHOW, WM_DESTROY, WM_QUIT, WNDCLASSEXW, WS_EX_LAYERED,
    WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_POPUP,
};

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
    float4 texInfo;
    float4 eA;
    float4 eB;
    float4 eC;
    float4 eD;
};

static const float3 W = float3(0.2126, 0.7152, 0.0722);

float3 fetch(float2 uv)
{
    return srcTex.SampleLevel(samp, uv, 0).rgb;
}

float3 grade(float3 c)
{
    float lum = dot(c, W);

    float mx = max(c.r, max(c.g, c.b));
    float mn = min(c.r, min(c.g, c.b));
    float satPix = saturate(mx - mn);
    float boost = eA.z;
    float k = boost > 1.0 ? 1.0 + (boost - 1.0) * (1.0 - 0.55 * satPix) : boost;
    c = lum + (c - lum) * k;

    if (abs(eC.w) > 0.01) {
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

    c = saturate(c);

    float ct = eA.w;
    c = saturate((c - 0.5) * ct + 0.5);
    float3 sc = c * c * (3.0 - 2.0 * c);
    c = lerp(c, sc, saturate((ct - 1.0) * 0.9));

    c += eB.x;
    c = pow(max(c, 0.0), eB.y);
    c.r *= 1.0 + eB.z * 0.22;
    c.b *= 1.0 - eB.z * 0.28;
    c += eB.w * (1.0 - c);

    if (eC.x > 0.0) {
        float3 t = saturate((c - 0.65) / 0.35);
        t = t*t*(3.0 - 2.0*t);
        c -= t * eC.x * 0.22;
    }

    float lum2 = dot(c, W);
    float sw = (1.0 - lum2) * (1.0 - lum2) * eD.z * 0.12;
    float hw = lum2 * lum2 * eD.w * 0.12;
    c.r += sw + hw;
    c.b -= sw + hw;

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

    float3 e = fetch(uv);
    float3 n = fetch(uv + float2(0.0, -tx.y));
    float3 s = fetch(uv + float2(0.0,  tx.y));
    float3 w = fetch(uv + float2(-tx.x, 0.0));
    float3 ea = fetch(uv + float2( tx.x, 0.0));
    float3 nw = fetch(uv + float2(-tx.x, -tx.y));
    float3 ne = fetch(uv + float2( tx.x, -tx.y));
    float3 sw = fetch(uv + float2(-tx.x,  tx.y));
    float3 se = fetch(uv + float2( tx.x,  tx.y));

    float3 mnC = min(e, min(min(n, s), min(w, ea)));
    float3 mxC = max(e, max(max(n, s), max(w, ea)));
    float3 mn = min(mnC, min(min(nw, ne), min(sw, se)));
    float3 mxv = max(mxC, max(max(nw, ne), max(sw, se)));
    float3 amp = sqrt(saturate(min(mn, 1.0 - mxv) / max(mxv, 0.0001)));
    float sh = saturate(eA.x);

    float peak = lerp(-0.125, -0.30, sh);
    float3 wgt = amp * peak;
    float3 wgtHalf = wgt * 0.5;
    float3 cas = (e + (n + s + w + ea) * wgt + (nw + ne + sw + se) * wgtHalf)
               / (1.0 + 4.0 * wgt + 4.0 * wgtHalf);
    float3 col = lerp(e, saturate(cas), saturate(sh * 2.4));

    float cl = eA.y;
    if (cl > 0.0) {
        float2 t3 = tx * 3.0;
        float3 b = (fetch(uv + float2(-t3.x, 0.0)) + fetch(uv + float2(t3.x, 0.0))
                  + fetch(uv + float2(0.0, -t3.y)) + fetch(uv + float2(0.0, t3.y))
                  + n + s + w + ea + e) / 9.0;
        float mid = saturate(1.0 - abs(dot(col, W) - 0.5) * 2.0);
        col = saturate(col + (col - b) * (cl * mid * 2.2));
    }

    col = grade(col);

    float2 q = uv * (1.0 - uv.yx);
    float vig = pow(saturate(q.x * q.y * 15.0), 0.25);
    col *= lerp(1.0, vig, eC.y);

    col += (frac(hash21(uv * texInfo.zw) + eD.x) - 0.5) * eC.z * 0.10;

    if (eD.y > 0.5 && uv.x < 0.5) {
        col = e;
    }
    return float4(saturate(col), 1.0);
}
"#;

const SHADER_HLSL_LEGACY: &str = r#"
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
    float4 texInfo;
    float4 eA;
    float4 eB;
    float4 eC;
    float4 eD;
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
    c = lum + (c - lum) * eA.z;

    if (abs(eC.w) > 0.01) {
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

    c = (c - 0.5) * eA.w + 0.5;
    c += eB.x;
    c = pow(max(c, 0.0), eB.y);
    c.r *= 1.0 + eB.z * 0.22;
    c.b *= 1.0 - eB.z * 0.28;
    c += eB.w * (1.0 - c);

    if (eC.x > 0.0) {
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

pub static STATUS: once_cell::sync::Lazy<Mutex<String>> =
    once_cell::sync::Lazy::new(|| Mutex::new("Not started".to_string()));

pub fn set_status(s: impl Into<String>) {
    if let Ok(mut g) = STATUS.lock() {
        *g = s.into();
    }
}

pub fn status() -> String {
    STATUS.lock().map(|g| g.clone()).unwrap_or_default()
}

pub static COMPARE: AtomicBool = AtomicBool::new(false);

#[derive(Default)]
struct ShaderState {
    running: bool,
    profile: EffectProfile,
}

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
                set_status(format!("Restarting: {e}"));
            }
            state.lock().unwrap().running = false;
        }));
    }

    pub fn clear(&mut self) {
        set_status("Off");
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

fn probe_shader_support() -> bool {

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

type FnD3DCompile = unsafe extern "system" fn(
    *const core::ffi::c_void,
    usize,
    *const u8,
    *const core::ffi::c_void,
    *mut core::ffi::c_void,
    *const u8,
    *const u8,
    u32,
    u32,
    *mut *mut core::ffi::c_void,
    *mut *mut core::ffi::c_void,
) -> i32;

unsafe fn compile_shader(src: &str, entry: &[u8], target: &[u8]) -> Result<Vec<u8>, String> {

    let lib = libloading::Library::new("d3dcompiler_47.dll")
        .map_err(|e| format!("d3dcompiler_47.dll not available: {e}"))?;
    let compile: libloading::Symbol<FnD3DCompile> = lib
        .get(b"D3DCompile")
        .map_err(|e| format!("D3DCompile not found: {e}"))?;

    let mut code_raw: *mut core::ffi::c_void = std::ptr::null_mut();
    let mut err_raw: *mut core::ffi::c_void = std::ptr::null_mut();
    let hr = compile(
        src.as_ptr() as *const core::ffi::c_void,
        src.len(),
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

fn run_shader_loop(
    state: &Arc<Mutex<ShaderState>>,
    stop: &Arc<AtomicBool>,
) -> Result<(), String> {
    unsafe {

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

        let (vs_code, ps_code) = match (
            compile_shader(SHADER_HLSL, b"vs_main\0", b"vs_5_0\0"),
            compile_shader(SHADER_HLSL, b"ps_main\0", b"ps_5_0\0"),
        ) {
            (Ok(v), Ok(p)) => (v, p),
            _ => {
                warn!("v2 shader failed to compile, using legacy shader");
                set_status("Running with legacy shader (v2 shader failed to compile)");
                (
                    compile_shader(SHADER_HLSL_LEGACY, b"vs_main\0", b"vs_5_0\0")?,
                    compile_shader(SHADER_HLSL_LEGACY, b"ps_main\0", b"ps_5_0\0")?,
                )
            }
        };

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

        let factory: IDXGIFactory1 =
            CreateDXGIFactory1().map_err(|e| format!("CreateDXGIFactory1: {e}"))?;
        let adapter = factory
            .EnumAdapters1(0)
            .map_err(|e| format!("EnumAdapters1: {e}"))?;

        let wanted = MonitorFromWindow(GetForegroundWindow(), MONITOR_DEFAULTTONEAREST);
        let mut output = adapter.EnumOutputs(0).map_err(|e| e.to_string())?;
        let mut idx = 0u32;
        while let Ok(o) = adapter.EnumOutputs(idx) {
            if let Ok(d) = o.GetDesc() {
                if d.Monitor == wanted {
                    output = o;
                    break;
                }
            }
            idx += 1;
        }
        let desc = output.GetDesc().map_err(|e| e.to_string())?;
        let chosen_monitor = desc.Monitor;
        let origin_x = desc.DesktopCoordinates.left;
        let origin_y = desc.DesktopCoordinates.top;
        let width = (desc.DesktopCoordinates.right - desc.DesktopCoordinates.left) as u32;
        let height = (desc.DesktopCoordinates.bottom - desc.DesktopCoordinates.top) as u32;

        let output1: IDXGIOutput1 = output.cast().map_err(|e| e.to_string())?;
        let duplication = output1
            .DuplicateOutput(&device)
            .map_err(|e| format!("DuplicateOutput: {e}"))?;

        let hwnd = create_overlay_window(origin_x, origin_y, width, height)
            .ok_or("failed to create shader overlay window")?;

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

        let cb_desc = D3D11_BUFFER_DESC {
            ByteWidth: 80,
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
        if !status().starts_with("Running with legacy") {
            set_status(format!("Running  {width}x{height}"));
        }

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
        let mut tick: u32 = 0;
        let mut key_was_down = false;
        let mut mon_mismatch = 0u32;
        let mut last_params = [f32::NAN; 20];

        loop {
            if stop.load(Ordering::Relaxed) {
                break;
            }

            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                if msg.message == WM_QUIT {
                    stop.store(true, Ordering::Relaxed);
                    break;
                }
                DispatchMessageW(&msg);
            }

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

            let key_down = GetAsyncKeyState(0x11) < 0
                && GetAsyncKeyState(0x12) < 0
                && GetAsyncKeyState(0x42) < 0;
            if key_down && !key_was_down {
                COMPARE.fetch_xor(true, Ordering::Relaxed);
            }
            key_was_down = key_down;

            if tick % 20 == 0 {
                let now_mon = MonitorFromWindow(GetForegroundWindow(), MONITOR_DEFAULTTONEAREST);
                if now_mon != chosen_monitor && !now_mon.0.is_null() {
                    mon_mismatch += 1;
                    if mon_mismatch >= 3 {
                        DestroyWindow(hwnd).ok();
                        return Err("focused window moved to another monitor, restarting".into());
                    }
                } else {
                    mon_mismatch = 0;
                }
            }

            tick = tick.wrapping_add(1);
            if tick % 120 == 0 {
                let _ = SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
            }

            let profile = state.lock().unwrap().profile.clone();
            let params = build_params(&profile, width, height, frame_seed);
            if profile.grain > 0 {
                frame_seed = (frame_seed + 0.37) % 1024.0;
            }
            if params != last_params {
                ctx.UpdateSubresource(
                    &cbuffer,
                    0,
                    None,
                    params.as_ptr() as *const core::ffi::c_void,
                    0,
                    0,
                );
                last_params = params;
            }

            let mut frame_info = Default::default();
            let mut resource_opt = None;
            if let Err(e) = duplication.AcquireNextFrame(16, &mut frame_info, &mut resource_opt) {
                if e.code() == DXGI_ERROR_ACCESS_LOST {

                    DestroyWindow(hwnd).ok();
                    return Err("desktop duplication lost, restarting".into());
                }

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
    v[17] = if COMPARE.load(Ordering::Relaxed) { 1.0 } else { 0.0 };
    v[18] = p.shadow_tint as f32 / 100.0;
    v[19] = p.highlight_tint as f32 / 100.0;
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

unsafe fn create_overlay_window(x: i32, y: i32, width: u32, height: u32) -> Option<HWND> {
    const CLASS_NAME: &[u16] = &[
        b'L' as u16, b'e' as u16, b'x' as u16, b'i' as u16, b'S' as u16,
        b'h' as u16, b'a' as u16, b'd' as u16, b'e' as u16, b'r' as u16,
        b'O' as u16, b'v' as u16, b'e' as u16, b'r' as u16, b'l' as u16,
        b'a' as u16, b'y' as u16, 0u16,
    ];
    const WINDOW_NAME: &[u16] = &[
        b'L' as u16, b'e' as u16, b'x' as u16, b'i' as u16, b' ' as u16,
        b'S' as u16, b'h' as u16, b'a' as u16, b'd' as u16, b'e' as u16,
        b'r' as u16, 0u16,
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
        WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TRANSPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
        PCWSTR(CLASS_NAME.as_ptr()),
        PCWSTR(WINDOW_NAME.as_ptr()),
        WS_POPUP,
        x,
        y,
        width as i32,
        height as i32,
        None,
        None,
        hinstance,
        None,
    )
    .ok()?;

    SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA).ok()?;

    if SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE).is_err() {
        warn!("SetWindowDisplayAffinity failed (needs Windows 10 2004+); overlay may re-capture itself");
    }
    let _ = ShowWindow(hwnd, SW_SHOW);
    Some(hwnd)
}

pub fn set_compare(on: bool) {
    COMPARE.store(on, Ordering::Relaxed);
}

pub fn compare_on() -> bool {
    COMPARE.load(Ordering::Relaxed)
}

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
