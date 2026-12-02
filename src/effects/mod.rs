//! Visual effect profiles — what makes the image feel "next-gen"
//!
//! Two rendering paths consume these values:
//! - **D3D11 shader overlay** (preferred): real spatial CAS-style sharpening,
//!   clarity, vignette, grain and a full per-pixel color grade.
//! - **GDI + Magnification** (fallback): tone curve via the gamma ramp and a
//!   5x5 linear color matrix. Spatial effects are baked into screenshots.
//!
//! All values are normalized for the UI:
//! - vibrance: 100 = neutral, 0 = gray, 200 = double
//! - sharpening: 0 = off, 100 = strong CAS-style clarity boost
//! - clarity / micro-contrast: 0–100, peaks on midtones
//! - contrast: 100 = neutral
//! - temperature: 6500 = daylight neutral (Kelvin-like)
//! - gamma: 100 = neutral
//! - vignette / grain: 0–100

use serde::{Deserialize, Serialize};

/// One complete look that can be applied to the desktop or a specific game.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EffectProfile {
    pub name: String,

    /// Digital vibrance / saturation (driver or software). 100 = normal.
    pub vibrance: i32,

    /// Extra saturation push (software layer). 0 = none, 50 = strong.
    pub chroma_boost: i32,

    /// Real spatial sharpening (CAS-style). 0 = off, 100 = strong.
    #[serde(default)]
    pub sharpening: i32,

    /// Global contrast. 100 = neutral.
    pub contrast: i32,

    /// Micro-contrast / local clarity (midtone punch). 0–100.
    pub clarity: i32,

    /// Color temperature in Kelvin-like units (2700 warm … 6500 neutral … 10000 cool).
    pub temperature: i32,

    /// Gamma curve. 100 = neutral, lower = brighter mids, higher = darker.
    pub gamma: i32,

    /// Lift black level slightly so shadows are not crushed. 0–30.
    pub black_lift: i32,

    /// Soft highlight compression so bright areas don't clip hard. 0–50.
    pub highlight_roll: i32,

    /// Master brightness offset. 0 = neutral, negative darker, positive brighter.
    pub brightness: i32,

    /// Corner darkening. 0 = off, 100 = strong.
    #[serde(default)]
    pub vignette: i32,

    /// Analog-style film grain (animated in the shader). 0 = off, 100 = strong.
    #[serde(default)]
    pub grain: i32,

    /// Hue rotation in degrees. -180 … +180, 0 = neutral.
    #[serde(default)]
    pub hue_shift: i32,
}

impl Default for EffectProfile {
    fn default() -> Self {
        Self::neutral()
    }
}

impl EffectProfile {
    pub fn neutral() -> Self {
        Self {
            name: "Neutral".into(),
            vibrance: 100,
            chroma_boost: 0,
            sharpening: 0,
            contrast: 100,
            clarity: 0,
            temperature: 6500,
            gamma: 100,
            black_lift: 0,
            highlight_roll: 0,
            brightness: 0,
            vignette: 0,
            grain: 0,
            hue_shift: 0,
        }
    }

    /// FPS look: punchy colors and real sharpening with zero distracting grain.
    pub fn competitive() -> Self {
        Self {
            name: "Aether Boost".into(),
            vibrance: 155,
            chroma_boost: 8,
            sharpening: 48,
            contrast: 120,
            clarity: 34,
            temperature: 6100,
            gamma: 92,
            black_lift: 8,
            highlight_roll: 4,
            brightness: 2,
            vignette: 0,
            grain: 0,
            hue_shift: 0,
        }
    }

    /// Cinematic / story-driven look: gentle grade, soft roll-off, light grain.
    pub fn cinematic() -> Self {
        Self {
            name: "Cinematic".into(),
            vibrance: 120,
            chroma_boost: 6,
            sharpening: 26,
            contrast: 112,
            clarity: 20,
            temperature: 5600,
            gamma: 102,
            black_lift: 6,
            highlight_roll: 16,
            brightness: 0,
            vignette: 22,
            grain: 12,
            hue_shift: 0,
        }
    }

    /// Maximum-impact look: strong color, sharp edges, deep local contrast.
    pub fn next_gen() -> Self {
        Self {
            name: "Aether Ultra".into(),
            vibrance: 185,
            chroma_boost: 18,
            sharpening: 68,
            contrast: 130,
            clarity: 52,
            temperature: 5900,
            gamma: 87,
            black_lift: 10,
            highlight_roll: 6,
            brightness: 3,
            vignette: 12,
            grain: 8,
            hue_shift: 0,
        }
    }

    /// Saturated neon look for colorful games.
    pub fn neon() -> Self {
        Self {
            name: "Neon Nights".into(),
            vibrance: 205,
            chroma_boost: 24,
            sharpening: 58,
            contrast: 136,
            clarity: 46,
            temperature: 6200,
            gamma: 90,
            black_lift: 12,
            highlight_roll: 2,
            brightness: 2,
            vignette: 26,
            grain: 0,
            hue_shift: 0,
        }
    }

    /// Subtle, accurate look when you want almost no grading.
    pub fn natural() -> Self {
        Self {
            name: "Natural".into(),
            vibrance: 110,
            chroma_boost: 0,
            sharpening: 18,
            contrast: 105,
            clarity: 12,
            temperature: 6500,
            gamma: 100,
            black_lift: 0,
            highlight_roll: 0,
            brightness: 0,
            vignette: 0,
            grain: 0,
            hue_shift: 0,
        }
    }

    pub fn presets() -> Vec<Self> {
        vec![
            Self::neutral(),
            Self::competitive(),
            Self::cinematic(),
            Self::next_gen(),
            Self::neon(),
            Self::natural(),
        ]
    }

    /// Original 1.3 "Aether Boost" look — no spatial effects at all.
    pub fn legacy_boost() -> Self {
        Self {
            name: "Aether Boost".into(),
            vibrance: 160,
            chroma_boost: 12,
            sharpening: 0,
            contrast: 118,
            clarity: 0,
            temperature: 6100,
            gamma: 91,
            black_lift: 8,
            highlight_roll: 0,
            brightness: 2,
            vignette: 0,
            grain: 0,
            hue_shift: 0,
        }
    }

    /// Original 1.3 "Aether Ultra" look.
    pub fn legacy_ultra() -> Self {
        Self {
            name: "Aether Ultra".into(),
            vibrance: 180,
            chroma_boost: 18,
            sharpening: 0,
            contrast: 128,
            clarity: 0,
            temperature: 5900,
            gamma: 86,
            black_lift: 10,
            highlight_roll: 0,
            brightness: 3,
            vignette: 0,
            grain: 0,
            hue_shift: 0,
        }
    }

    /// Original 1.3 "Cinematic" look.
    pub fn legacy_cinematic() -> Self {
        Self {
            name: "Cinematic".into(),
            vibrance: 120,
            chroma_boost: 8,
            sharpening: 0,
            contrast: 110,
            clarity: 0,
            temperature: 5600,
            gamma: 102,
            black_lift: 6,
            highlight_roll: 0,
            brightness: 0,
            vignette: 0,
            grain: 0,
            hue_shift: 0,
        }
    }

    /// Strip every effect that did not exist in the original release.
    pub fn make_basic(&self) -> Self {
        let mut p = self.clone();
        p.sharpening = 0;
        p.clarity = 0;
        p.highlight_roll = 0;
        p.vignette = 0;
        p.grain = 0;
        p.hue_shift = 0;
        p
    }

    /// Refined "sweet spot": moderate, clean and premium. No grain / vignette
    /// so competitive play stays distraction-free.
    pub fn sweet_spot() -> Self {
        Self {
            name: "Sweet Spot".into(),
            vibrance: 135,
            chroma_boost: 5,
            sharpening: 34,
            contrast: 112,
            clarity: 22,
            temperature: 6300,
            gamma: 96,
            black_lift: 6,
            highlight_roll: 12,
            brightness: 0,
            vignette: 0,
            grain: 0,
            hue_shift: 0,
        }
    }

    /// True when the profile never had any Advanced-only effect touched.
    pub fn is_basic_untouched(&self) -> bool {
        self.sharpening == 0
            && self.clarity == 0
            && self.highlight_roll == 0
            && self.vignette == 0
            && self.grain == 0
            && self.hue_shift == 0
    }

    /// Clamp every slider to a safe range.
    pub fn sanitize(&mut self) {
        self.vibrance = self.vibrance.clamp(0, 420);
        self.chroma_boost = self.chroma_boost.clamp(0, 80);
        self.sharpening = self.sharpening.clamp(0, 100);
        self.contrast = self.contrast.clamp(50, 160);
        self.clarity = self.clarity.clamp(0, 100);
        self.temperature = self.temperature.clamp(2700, 10000);
        self.gamma = self.gamma.clamp(70, 140);
        self.black_lift = self.black_lift.clamp(0, 40);
        self.highlight_roll = self.highlight_roll.clamp(0, 60);
        self.brightness = self.brightness.clamp(-30, 30);
        self.vignette = self.vignette.clamp(0, 100);
        self.grain = self.grain.clamp(0, 100);
        self.hue_shift = self.hue_shift.clamp(-180, 180);
    }
}

/// Full per-pixel color grade. The D3D11 shader mirrors this exactly so
/// filtered screenshots match what is shown on screen.
pub fn grade_rgb(p: &EffectProfile, r0: f32, g0: f32, b0: f32) -> (f32, f32, f32) {
    const LR: f32 = 0.2126;
    const LG: f32 = 0.7152;
    const LB: f32 = 0.0722;

    let (mut r, mut g, mut b) = (r0, g0, b0);

    // Vibrance + extra chroma around Rec.709 luminance.
    let sat = (p.vibrance as f32 / 100.0) * (1.0 + p.chroma_boost as f32 / 200.0);
    let lum = LR * r + LG * g + LB * b;
    r = lum + (r - lum) * sat;
    g = lum + (g - lum) * sat;
    b = lum + (b - lum) * sat;

    // Hue rotation via YIQ.
    if p.hue_shift != 0 {
        let i = 0.596 * r - 0.274 * g - 0.322 * b;
        let q = 0.211 * r - 0.523 * g + 0.312 * b;
        let a = (p.hue_shift as f32).to_radians();
        let (sa, ca) = (a.sin(), a.cos());
        let (ni, nq) = (i * ca - q * sa, i * sa + q * ca);
        r = lum + 0.956 * ni + 0.621 * nq;
        g = lum - 0.272 * ni - 0.647 * nq;
        b = lum - 1.106 * ni + 1.703 * nq;
    }

    // Contrast around mid gray.
    let c = p.contrast as f32 / 100.0;
    r = (r - 0.5) * c + 0.5;
    g = (g - 0.5) * c + 0.5;
    b = (b - 0.5) * c + 0.5;

    // Brightness.
    let bright = p.brightness as f32 / 200.0;
    r += bright;
    g += bright;
    b += bright;

    // Gamma (exponent < 1 brightens mids).
    let exponent = (p.gamma as f32 / 100.0).clamp(0.70, 1.40);
    r = r.max(0.0).powf(exponent);
    g = g.max(0.0).powf(exponent);
    b = b.max(0.0).powf(exponent);

    // White balance.
    let warm = ((6500.0 - p.temperature as f32) / 6500.0).clamp(-0.35, 0.35);
    r *= 1.0 + warm * 0.22;
    b *= 1.0 - warm * 0.28;

    // Open up crushed shadows.
    let lift = (p.black_lift as f32 / 1000.0).clamp(0.0, 0.04);
    r += lift * (1.0 - r);
    g += lift * (1.0 - g);
    b += lift * (1.0 - b);

    // Soft highlight compression.
    let roll = (p.highlight_roll as f32 / 100.0).clamp(0.0, 0.6);
    if roll > 0.0 {
        let smooth = |x: f32| {
            let t = ((x - 0.65) / 0.35).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        r -= smooth(r) * roll * 0.22;
        g -= smooth(g) * roll * 0.22;
        b -= smooth(b) * roll * 0.22;
    }

    (
        r.clamp(0.0, 1.0),
        g.clamp(0.0, 1.0),
        b.clamp(0.0, 1.0),
    )
}

/// CAS-style spatial enhancement shared by the shader and screenshot paths.
pub fn spatial_enhance(
    center: (f32, f32, f32),
    blur: (f32, f32, f32),
    lmin: f32,
    lmax: f32,
    sharpen: f32,
    clarity: f32,
) -> (f32, f32, f32) {
    const LR: f32 = 0.2126;
    const LG: f32 = 0.7152;
    const LB: f32 = 0.0722;

    let local = ((lmax - lmin) * 4.0).clamp(0.0, 1.0);
    let k = 2.0 * sharpen * local;
    let mut r = center.0 + (center.0 - blur.0) * k;
    let mut g = center.1 + (center.1 - blur.1) * k;
    let mut b = center.2 + (center.2 - blur.2) * k;

    let luma = LR * r + LG * g + LB * b;
    let mid = (1.0 - (luma - 0.5).abs() * 2.0).clamp(0.0, 1.0);
    let kc = clarity * mid * 1.2;
    r += (r - blur.0) * kc;
    g += (g - blur.1) * kc;
    b += (b - blur.2) * kc;

    (r.clamp(0.0, 1.0), g.clamp(0.0, 1.0), b.clamp(0.0, 1.0))
}

/// Vignette factor at a normalized UV coordinate.
pub fn vignette_factor(u: f32, v: f32, amount: f32) -> f32 {
    let qx = u * (1.0 - v);
    let qy = v * (1.0 - u);
    let vig = (qx * qy * 15.0).clamp(0.0, 1.0).powf(0.25);
    1.0 + (vig - 1.0) * amount
}

/// Cheap deterministic grain matching the shader hash.
pub fn grain_value(x: f32, y: f32, seed: f32) -> f32 {
    let raw = (x * 12.9898 + y * 78.233).sin() * 43758.5453;
    (raw - raw.floor() + seed).fract() - 0.5
}

/// Build a 5×5 color matrix for the Windows Magnification API
/// (MagSetFullscreenColorEffect). This is the software path that works on
/// *any* GPU including Intel when native vibrance is missing.
///
/// Matrix is row-major 5×5 float. Last row is [0,0,0,0,1].
pub fn color_matrix_from_profile(p: &EffectProfile) -> [f32; 25] {
    let mut m = [
        1.0, 0.0, 0.0, 0.0, 0.0, //
        0.0, 1.0, 0.0, 0.0, 0.0, //
        0.0, 0.0, 1.0, 0.0, 0.0, //
        0.0, 0.0, 0.0, 1.0, 0.0, //
        0.0, 0.0, 0.0, 0.0, 1.0,
    ];

    // --- Vibrance + chroma boost as saturation around luminance ---
    let sat = (p.vibrance as f32 / 100.0) * (1.0 + p.chroma_boost as f32 / 200.0);
    let (lr, lg, lb) = (0.2126_f32, 0.7152, 0.0722);
    let inv = 1.0 - sat;
    m[0] = inv * lr + sat;
    m[1] = inv * lg;
    m[2] = inv * lb;
    m[5] = inv * lr;
    m[6] = inv * lg + sat;
    m[7] = inv * lb;
    m[10] = inv * lr;
    m[11] = inv * lg;
    m[12] = inv * lb + sat;

    // --- Contrast around 0.5 mid gray ---
    let c = p.contrast as f32 / 100.0;
    let t = (1.0 - c) * 0.5;
    for i in [0, 1, 2, 5, 6, 7, 10, 11, 12] {
        m[i] *= c;
    }
    m[4] += t;
    m[9] += t;
    m[14] += t;

    // --- Brightness ---
    let b = p.brightness as f32 / 200.0;
    m[4] += b;
    m[9] += b;
    m[14] += b;

    // --- Shadow lift approximation ---
    let lift = p.black_lift as f32 / 500.0;
    m[4] += lift;
    m[9] += lift;
    m[14] += lift;

    // --- Temperature (simple white-balance shift) ---
    let temp_k = p.temperature as f32;
    let warm = ((6500.0 - temp_k) / 6500.0).clamp(-0.35, 0.35);
    m[0] *= 1.0 + warm * 0.25;
    m[12] *= 1.0 - warm * 0.30;

    // --- Gamma approximation for the linear matrix path ---
    let g = p.gamma as f32 / 100.0;
    if (g - 1.0).abs() > 0.01 {
        let bias = (1.0 - g) * 0.08;
        m[4] += bias;
        m[9] += bias;
        m[14] += bias;
    }

    // Spatial effects (sharpening, clarity, vignette, grain) and highlight
    // roll cannot be expressed as a 5x5 matrix. They are handled by the
    // D3D11 shader overlay and baked into filtered screenshots.

    m
}
