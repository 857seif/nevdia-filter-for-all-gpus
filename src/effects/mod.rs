use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EffectProfile {
    pub name: String,

    pub vibrance: i32,

    pub chroma_boost: i32,

    #[serde(default)]
    pub sharpening: i32,

    pub contrast: i32,

    pub clarity: i32,

    pub temperature: i32,

    pub gamma: i32,

    pub black_lift: i32,

    pub highlight_roll: i32,

    pub brightness: i32,

    #[serde(default)]
    pub vignette: i32,

    #[serde(default)]
    pub grain: i32,

    #[serde(default)]
    pub hue_shift: i32,

    #[serde(default)]
    pub shadow_tint: i32,

    #[serde(default)]
    pub highlight_tint: i32,

    #[serde(default)]
    pub red_gain: i32,
    #[serde(default)]
    pub green_gain: i32,
    #[serde(default)]
    pub blue_gain: i32,
    #[serde(default)]
    pub cb_mode: i32,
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
            shadow_tint: 0,
            highlight_tint: 0, red_gain: 0, green_gain: 0, blue_gain: 0, cb_mode: 0,
        }
    }

    pub fn competitive() -> Self {
        Self {
            name: "Boost".into(),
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
            shadow_tint: 0,
            highlight_tint: 0, red_gain: 0, green_gain: 0, blue_gain: 0, cb_mode: 0,
        }
    }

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
            shadow_tint: 0,
            highlight_tint: 0, red_gain: 0, green_gain: 0, blue_gain: 0, cb_mode: 0,
        }
    }

    pub fn next_gen() -> Self {
        Self {
            name: "Game Filter Ultra".into(),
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
            shadow_tint: 0,
            highlight_tint: 0, red_gain: 0, green_gain: 0, blue_gain: 0, cb_mode: 0,
        }
    }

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
            shadow_tint: 0,
            highlight_tint: 0, red_gain: 0, green_gain: 0, blue_gain: 0, cb_mode: 0,
        }
    }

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
            shadow_tint: 0,
            highlight_tint: 0, red_gain: 0, green_gain: 0, blue_gain: 0, cb_mode: 0,
        }
    }

    pub fn crisp_fps() -> Self {
        Self {
            name: "Crisp FPS".into(),
            vibrance: 150, chroma_boost: 8, sharpening: 62, contrast: 118,
            clarity: 40, temperature: 6300, gamma: 90, black_lift: 10,
            highlight_roll: 8, brightness: 2, vignette: 0, grain: 0, hue_shift: 0, shadow_tint: 0, highlight_tint: 0, red_gain: 0, green_gain: 0, blue_gain: 0, cb_mode: 0,
        }
    }

    pub fn vivid() -> Self {
        Self {
            name: "Vivid".into(),
            vibrance: 190, chroma_boost: 16, sharpening: 46, contrast: 114,
            clarity: 30, temperature: 6200, gamma: 94, black_lift: 6,
            highlight_roll: 10, brightness: 1, vignette: 0, grain: 0, hue_shift: 0, shadow_tint: 0, highlight_tint: 0, red_gain: 0, green_gain: 0, blue_gain: 0, cb_mode: 0,
        }
    }

    pub fn night() -> Self {
        Self {
            name: "Night".into(),
            vibrance: 135, chroma_boost: 6, sharpening: 52, contrast: 108,
            clarity: 36, temperature: 6800, gamma: 80, black_lift: 24,
            highlight_roll: 18, brightness: 6, vignette: 0, grain: 0, hue_shift: 0, shadow_tint: 0, highlight_tint: 0, red_gain: 0, green_gain: 0, blue_gain: 0, cb_mode: 0,
        }
    }

    pub fn max_pop() -> Self {
        Self {
            name: "Max Pop".into(),
            vibrance: 230, chroma_boost: 24, sharpening: 80, contrast: 130,
            clarity: 58, temperature: 6000, gamma: 86, black_lift: 12,
            highlight_roll: 12, brightness: 3, vignette: 10, grain: 0, hue_shift: 0, shadow_tint: 0, highlight_tint: 0, red_gain: 0, green_gain: 0, blue_gain: 0, cb_mode: 0,
        }
    }

    pub fn sharp_only() -> Self {
        Self {
            name: "Sharp Only".into(),
            vibrance: 100, chroma_boost: 0, sharpening: 70, contrast: 100,
            clarity: 34, temperature: 6500, gamma: 100, black_lift: 0,
            highlight_roll: 0, brightness: 0, vignette: 0, grain: 0, hue_shift: 0, shadow_tint: 0, highlight_tint: 0, red_gain: 0, green_gain: 0, blue_gain: 0, cb_mode: 0,
        }
    }

    pub fn warm_evening() -> Self {
        Self {
            name: "Warm Evening".into(),
            vibrance: 112, chroma_boost: 0, sharpening: 28, contrast: 104,
            clarity: 14, temperature: 4800, gamma: 100, black_lift: 4,
            highlight_roll: 12, brightness: -2, vignette: 0, grain: 0, hue_shift: 0, shadow_tint: 0, highlight_tint: 0, red_gain: 0, green_gain: 0, blue_gain: 0, cb_mode: 0,
        }
    }

    pub fn high_vis() -> Self {
        Self {
            name: "High Vis".into(),
            vibrance: 165, chroma_boost: 12, sharpening: 66, contrast: 126,
            clarity: 48, temperature: 6400, gamma: 84, black_lift: 18,
            highlight_roll: 14, brightness: 4, vignette: 0, grain: 0, hue_shift: 0, shadow_tint: 0, highlight_tint: 0, red_gain: 0, green_gain: 0, blue_gain: 0, cb_mode: 0,
        }
    }

    pub fn scaled(&self, f: f32) -> Self {
        let n = Self::neutral();
        let l = |a: i32, b: i32| -> i32 { (b as f32 + (a - b) as f32 * f).round() as i32 };
        let mut p = self.clone();
        p.vibrance = l(self.vibrance, n.vibrance);
        p.chroma_boost = l(self.chroma_boost, n.chroma_boost);
        p.sharpening = l(self.sharpening, n.sharpening);
        p.contrast = l(self.contrast, n.contrast);
        p.clarity = l(self.clarity, n.clarity);
        p.temperature = l(self.temperature, n.temperature);
        p.gamma = l(self.gamma, n.gamma);
        p.black_lift = l(self.black_lift, n.black_lift);
        p.highlight_roll = l(self.highlight_roll, n.highlight_roll);
        p.brightness = l(self.brightness, n.brightness);
        p.vignette = l(self.vignette, n.vignette);
        p.grain = l(self.grain, n.grain);
        p.hue_shift = l(self.hue_shift, n.hue_shift);
        p.shadow_tint = l(self.shadow_tint, n.shadow_tint);
        p.highlight_tint = l(self.highlight_tint, n.highlight_tint);
        p.red_gain = l(self.red_gain, 0);
        p.green_gain = l(self.green_gain, 0);
        p.blue_gain = l(self.blue_gain, 0);
        p.sanitize();
        p
    }

    pub fn presets() -> Vec<Self> {
        vec![
            Self::crisp_fps(),
            Self::vivid(),
            Self::cinematic(),
            Self::night(),
            Self::natural(),
            Self::max_pop(),
            Self::sharp_only(),
            Self::high_vis(),
            Self::warm_evening(),
            Self::cyberpunk(),
            Self::dehaze(),
            Self::retro_film(),
        ]
    }

    pub fn cyberpunk() -> Self {
        Self {
            name: "Cyberpunk".into(),
            vibrance: 195, chroma_boost: 20, sharpening: 0, contrast: 124,
            clarity: 0, temperature: 6400, gamma: 92, black_lift: 10,
            highlight_roll: 10, brightness: 1, vignette: 0, grain: 0,
            hue_shift: 0, shadow_tint: -35, highlight_tint: 25, red_gain: 0, green_gain: 0, blue_gain: 0, cb_mode: 0,
        }
    }

    pub fn dehaze() -> Self {
        Self {
            name: "Daylight Dehaze".into(),
            vibrance: 145, chroma_boost: 10, sharpening: 0, contrast: 122,
            clarity: 0, temperature: 6600, gamma: 95, black_lift: 4,
            highlight_roll: 16, brightness: 0, vignette: 0, grain: 0,
            hue_shift: 0, shadow_tint: 0, highlight_tint: 8, red_gain: 0, green_gain: 0, blue_gain: 0, cb_mode: 0,
        }
    }

    pub fn retro_film() -> Self {
        Self {
            name: "Retro Film".into(),
            vibrance: 118, chroma_boost: 0, sharpening: 0, contrast: 106,
            clarity: 0, temperature: 5400, gamma: 104, black_lift: 10,
            highlight_roll: 22, brightness: 0, vignette: 0, grain: 0,
            hue_shift: -8, shadow_tint: 30, highlight_tint: 18, red_gain: 0, green_gain: 0, blue_gain: 0, cb_mode: 0,
        }
    }

    pub fn legacy_boost() -> Self {
        Self {
            name: "Game Filter Boost".into(),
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
            shadow_tint: 0,
            highlight_tint: 0, red_gain: 0, green_gain: 0, blue_gain: 0, cb_mode: 0,
        }
    }

    pub fn legacy_ultra() -> Self {
        Self {
            name: "Game Filter Ultra".into(),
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
            shadow_tint: 0,
            highlight_tint: 0, red_gain: 0, green_gain: 0, blue_gain: 0, cb_mode: 0,
        }
    }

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
            shadow_tint: 0,
            highlight_tint: 0, red_gain: 0, green_gain: 0, blue_gain: 0, cb_mode: 0,
        }
    }

    pub fn make_basic(&self) -> Self {
        let mut p = self.clone();
        p.sharpening = 0;
        p.clarity = 0;
        p.highlight_roll = 0;
        p.vignette = 0;
        p.grain = 0;
        p.hue_shift = 0;
        p.shadow_tint = 0;
        p.highlight_tint = 0;
        p
    }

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
            shadow_tint: 0,
            highlight_tint: 0, red_gain: 0, green_gain: 0, blue_gain: 0, cb_mode: 0,
        }
    }

    pub fn is_basic_untouched(&self) -> bool {
        self.sharpening == 0
            && self.clarity == 0
            && self.highlight_roll == 0
            && self.vignette == 0
            && self.grain == 0
            && self.hue_shift == 0
            && self.shadow_tint == 0
            && self.highlight_tint == 0
    }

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
        self.shadow_tint = self.shadow_tint.clamp(-100, 100);
        self.highlight_tint = self.highlight_tint.clamp(-100, 100);
        self.red_gain = self.red_gain.clamp(-50, 50);
        self.green_gain = self.green_gain.clamp(-50, 50);
        self.blue_gain = self.blue_gain.clamp(-50, 50);
        self.cb_mode = self.cb_mode.clamp(0, 3);
    }
}

pub fn grade_rgb(p: &EffectProfile, r0: f32, g0: f32, b0: f32) -> (f32, f32, f32) {
    const LR: f32 = 0.2126;
    const LG: f32 = 0.7152;
    const LB: f32 = 0.0722;

    let (mut r, mut g, mut b) = (r0, g0, b0);

    let sat = (p.vibrance as f32 / 100.0) * (1.0 + p.chroma_boost as f32 / 200.0);
    let lum = LR * r + LG * g + LB * b;
    r = lum + (r - lum) * sat;
    g = lum + (g - lum) * sat;
    b = lum + (b - lum) * sat;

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

    let c = p.contrast as f32 / 100.0;
    r = (r - 0.5) * c + 0.5;
    g = (g - 0.5) * c + 0.5;
    b = (b - 0.5) * c + 0.5;

    let bright = p.brightness as f32 / 200.0;
    r += bright;
    g += bright;
    b += bright;

    let exponent = (p.gamma as f32 / 100.0).clamp(0.70, 1.40);
    r = r.max(0.0).powf(exponent);
    g = g.max(0.0).powf(exponent);
    b = b.max(0.0).powf(exponent);

    let warm = ((6500.0 - p.temperature as f32) / 6500.0).clamp(-0.35, 0.35);
    r *= 1.0 + warm * 0.22;
    b *= 1.0 - warm * 0.28;

    let lift = (p.black_lift as f32 / 1000.0).clamp(0.0, 0.04);
    r += lift * (1.0 - r);
    g += lift * (1.0 - g);
    b += lift * (1.0 - b);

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

    let lum2 = LR * r + LG * g + LB * b;
    let (sw, hw) = split_tone_terms(p, lum2);
    r += sw + hw;
    b -= sw + hw;

    r *= 1.0 + p.red_gain as f32 / 100.0;
    g *= 1.0 + p.green_gain as f32 / 100.0;
    b *= 1.0 + p.blue_gain as f32 / 100.0;

    if p.cb_mode != 0 {
        let m = cb_matrix(p.cb_mode);
        let (nr, ng, nb) = (
            m[0] * r + m[1] * g + m[2] * b,
            m[3] * r + m[4] * g + m[5] * b,
            m[6] * r + m[7] * g + m[8] * b,
        );
        r = nr;
        g = ng;
        b = nb;
    }

    (
        r.clamp(0.0, 1.0),
        g.clamp(0.0, 1.0),
        b.clamp(0.0, 1.0),
    )
}

pub fn cb_matrix(mode: i32) -> [f32; 9] {
    let sim: [f32; 9] = match mode {
        1 => [0.567, 0.433, 0.0, 0.558, 0.442, 0.0, 0.0, 0.242, 0.758],
        2 => [0.625, 0.375, 0.0, 0.7, 0.3, 0.0, 0.0, 0.3, 0.7],
        3 => [0.95, 0.05, 0.0, 0.0, 0.433, 0.567, 0.0, 0.475, 0.525],
        _ => return [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
    };
    let id = [1.0f32, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    let mut e = [0.0f32; 9];
    for i in 0..9 {
        e[i] = id[i] - sim[i];
    }
    let shift = [0.0f32, 0.0, 0.0, 0.7, 1.0, 0.0, 0.7, 0.0, 1.0];
    let mut out = id;
    for row in 0..3 {
        for col in 0..3 {
            let mut acc = 0.0;
            for k in 0..3 {
                acc += shift[row * 3 + k] * e[k * 3 + col];
            }
            out[row * 3 + col] += acc;
        }
    }
    out
}

pub fn blend(a: &EffectProfile, b: &EffectProfile, t: f32) -> EffectProfile {
    let l = |x: i32, y: i32| -> i32 { (x as f32 + (y - x) as f32 * t).round() as i32 };
    let mut p = if t < 0.5 { a.clone() } else { b.clone() };
    p.vibrance = l(a.vibrance, b.vibrance);
    p.chroma_boost = l(a.chroma_boost, b.chroma_boost);
    p.sharpening = l(a.sharpening, b.sharpening);
    p.contrast = l(a.contrast, b.contrast);
    p.clarity = l(a.clarity, b.clarity);
    p.temperature = l(a.temperature, b.temperature);
    p.gamma = l(a.gamma, b.gamma);
    p.black_lift = l(a.black_lift, b.black_lift);
    p.highlight_roll = l(a.highlight_roll, b.highlight_roll);
    p.brightness = l(a.brightness, b.brightness);
    p.vignette = l(a.vignette, b.vignette);
    p.grain = l(a.grain, b.grain);
    p.hue_shift = l(a.hue_shift, b.hue_shift);
    p.shadow_tint = l(a.shadow_tint, b.shadow_tint);
    p.highlight_tint = l(a.highlight_tint, b.highlight_tint);
    p.red_gain = l(a.red_gain, b.red_gain);
    p.green_gain = l(a.green_gain, b.green_gain);
    p.blue_gain = l(a.blue_gain, b.blue_gain);
    p.name = format!("Blend {}/{}", a.name, b.name);
    p.sanitize();
    p
}

pub fn split_tone_terms(p: &EffectProfile, lum: f32) -> (f32, f32) {
    let lum = lum.clamp(0.0, 1.0);
    let sw = (1.0 - lum) * (1.0 - lum) * (p.shadow_tint as f32 / 100.0) * 0.12;
    let hw = lum * lum * (p.highlight_tint as f32 / 100.0) * 0.12;
    (sw, hw)
}

pub fn tone_ramp(p: &EffectProfile) -> [[u16; 256]; 3] {
    let contrast = (p.contrast as f32 / 100.0).clamp(0.5, 1.6);
    let s_mix = ((contrast - 1.0) * 0.9).clamp(0.0, 1.0);
    let brightness = (p.brightness as f32 / 200.0).clamp(-0.30, 0.30);
    let exponent = (p.gamma as f32 / 100.0).clamp(0.70, 1.40);
    let lift = (p.black_lift as f32 / 1000.0).clamp(0.0, 0.04);
    let temp = ((6500.0 - p.temperature as f32) / 6500.0).clamp(-0.35, 0.35);
    let roll = (p.highlight_roll as f32 / 100.0).clamp(0.0, 0.6);
    let gains = [
        (1.0 + temp * 0.22).clamp(0.90, 1.10) * (1.0 + p.red_gain as f32 / 100.0),
        1.0 + p.green_gain as f32 / 100.0,
        (1.0 - temp * 0.28).clamp(0.88, 1.12) * (1.0 + p.blue_gain as f32 / 100.0),
    ];
    let smooth = |x: f32| {
        let t = ((x - 0.65) / 0.35).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };

    let mut ramp = [[0u16; 256]; 3];
    for ch in 0..3 {
        for (i, entry) in ramp[ch].iter_mut().enumerate() {
            let mut v = i as f32 / 255.0;

            v = ((v - 0.5) * contrast + 0.5).clamp(0.0, 1.0);
            let sc = v * v * (3.0 - 2.0 * v);
            v = v + (sc - v) * s_mix;

            v += brightness;

            v = v.max(0.0).powf(exponent);

            v *= gains[ch];

            v += lift * (1.0 - v);

            if roll > 0.0 {
                v -= smooth(v) * roll * 0.22;
            }

            let (sw, hw) = split_tone_terms(p, v);
            match ch {
                0 => v += sw + hw,
                2 => v -= sw + hw,
                _ => {}
            }
            *entry = (v.clamp(0.0, 1.0) * 65535.0).round() as u16;
        }
    }
    ramp
}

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

pub fn vignette_factor(u: f32, v: f32, amount: f32) -> f32 {
    let qx = u * (1.0 - v);
    let qy = v * (1.0 - u);
    let vig = (qx * qy * 15.0).clamp(0.0, 1.0).powf(0.25);
    1.0 + (vig - 1.0) * amount
}

pub fn grain_value(x: f32, y: f32, seed: f32) -> f32 {
    let raw = (x * 12.9898 + y * 78.233).sin() * 43758.5453;
    (raw - raw.floor() + seed).fract() - 0.5
}

fn hue_matrix(deg: i32) -> [f32; 9] {
    if deg == 0 {
        return [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    }
    const LR: f32 = 0.2126;
    const LG: f32 = 0.7152;
    const LB: f32 = 0.0722;
    let a = (deg as f32).to_radians();
    let (sa, ca) = (a.sin(), a.cos());
    let mut h = [0.0f32; 9];

    for (col, &(r, g, b)) in [(1.0f32, 0.0f32, 0.0f32), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0)].iter().enumerate() {
        let lum = LR * r + LG * g + LB * b;
        let i = 0.596 * r - 0.274 * g - 0.322 * b;
        let q = 0.211 * r - 0.523 * g + 0.312 * b;
        let (ni, nq) = (i * ca - q * sa, i * sa + q * ca);
        h[col] = lum + 0.956 * ni + 0.621 * nq;
        h[3 + col] = lum - 0.272 * ni - 0.647 * nq;
        h[6 + col] = lum - 1.106 * ni + 1.703 * nq;
    }
    h
}

pub fn color_matrix_from_profile(p: &EffectProfile) -> [f32; 25] {
    let mut m = [
        1.0, 0.0, 0.0, 0.0, 0.0,
        0.0, 1.0, 0.0, 0.0, 0.0,
        0.0, 0.0, 1.0, 0.0, 0.0,
        0.0, 0.0, 0.0, 1.0, 0.0,
        0.0, 0.0, 0.0, 0.0, 1.0,
    ];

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

    if p.hue_shift != 0 {
        let h = hue_matrix(p.hue_shift);
        let old3 = [m[0], m[1], m[2], m[5], m[6], m[7], m[10], m[11], m[12]];
        for row in 0..3 {
            for col in 0..3 {
                let mut acc = 0.0;
                for k in 0..3 {
                    acc += h[row * 3 + k] * old3[k * 3 + col];
                }
                let idx = match (row, col) {
                    (0, c) => c,
                    (1, c) => 5 + c,
                    (_, c) => 10 + c,
                };
                m[idx] = acc;
            }
        }
    }

    if p.cb_mode != 0 {
        let c = cb_matrix(p.cb_mode);
        let old3 = [m[0], m[1], m[2], m[5], m[6], m[7], m[10], m[11], m[12]];
        for row in 0..3 {
            for col in 0..3 {
                let mut acc = 0.0;
                for k in 0..3 {
                    acc += c[row * 3 + k] * old3[k * 3 + col];
                }
                let idx = match row {
                    0 => col,
                    1 => 5 + col,
                    _ => 10 + col,
                };
                m[idx] = acc;
            }
        }
    }

    m
}
