use crate::effects::EffectProfile;
use crate::settings::AppSettings;

pub const CATEGORIES: [&str; 10] = [
    "Shooter", "Racing", "Horror", "Anime", "Retro", "Film", "Mood", "Eyes", "Colour-blind", "Creative",
];

pub struct Entry {
    pub cat: &'static str,
    pub profile: EffectProfile,
}

struct B(EffectProfile);

fn b(name: &str, vib: i32, contrast: i32, gamma: i32, temp: i32, lift: i32, roll: i32, bright: i32) -> B {
    let mut p = EffectProfile::neutral();
    p.name = name.into();
    p.vibrance = vib;
    p.contrast = contrast;
    p.gamma = gamma;
    p.temperature = temp;
    p.black_lift = lift;
    p.highlight_roll = roll;
    p.brightness = bright;
    B(p)
}

impl B {
    fn tone(mut self, shadow: i32, high: i32) -> B {
        self.0.shadow_tint = shadow;
        self.0.highlight_tint = high;
        self
    }
    fn hue(mut self, h: i32) -> B {
        self.0.hue_shift = h;
        self
    }
    fn rgb(mut self, r: i32, g: i32, bl: i32) -> B {
        self.0.red_gain = r;
        self.0.green_gain = g;
        self.0.blue_gain = bl;
        self
    }
    fn chroma(mut self, c: i32) -> B {
        self.0.chroma_boost = c;
        self
    }
    fn cb(mut self, m: i32) -> B {
        self.0.cb_mode = m;
        self
    }
    fn fx(mut self, sharp: i32, clarity: i32, vig: i32, grain: i32) -> B {
        self.0.sharpening = sharp;
        self.0.clarity = clarity;
        self.0.vignette = vig;
        self.0.grain = grain;
        self
    }
}

pub fn all() -> Vec<Entry> {
    let mut v: Vec<Entry> = Vec::new();
    let mut add = |cat: &'static str, x: B| v.push(Entry { cat, profile: x.0 });

    add("Shooter", b("Clear Corners", 150, 118, 86, 6400, 16, 10, 4).fx(50, 30, 0, 0));
    add("Shooter", b("Headshot Pop", 170, 124, 88, 6300, 12, 8, 3).chroma(10).fx(60, 36, 0, 0));
    add("Shooter", b("Wall Vision", 160, 120, 82, 6500, 20, 12, 5));
    add("Shooter", b("Tactical Dark", 130, 114, 84, 6600, 18, 14, 4));
    add("Shooter", b("Arena Neon", 200, 128, 90, 6200, 10, 6, 2).tone(-25, 15).chroma(14));
    add("Shooter", b("Sniper Haze", 145, 116, 92, 6500, 10, 16, 2));
    add("Shooter", b("Snow Map", 140, 120, 96, 6800, 6, 20, -2));
    add("Shooter", b("Jungle Reveal", 165, 116, 90, 6000, 14, 10, 3).tone(10, 0));
    add("Shooter", b("Desert Contrast", 150, 122, 94, 5600, 10, 14, 1));

    add("Racing", b("Apex Speed", 165, 120, 92, 6300, 8, 10, 2).fx(40, 24, 0, 0));
    add("Racing", b("Sunset Drive", 150, 114, 98, 5200, 8, 14, 0).tone(25, 20));
    add("Racing", b("Rain Grip", 130, 118, 90, 6900, 14, 12, 3).tone(-15, 0));
    add("Racing", b("Night Street", 180, 126, 86, 6000, 14, 10, 3).tone(-30, 20));
    add("Racing", b("Arcade Racer", 215, 126, 92, 6400, 6, 6, 1).chroma(14));
    add("Racing", b("Track Day", 140, 116, 94, 6500, 8, 10, 1));

    add("Horror", b("Dread", 70, 128, 106, 7200, 0, 0, -4).tone(-25, -10));
    add("Horror", b("Found Footage", 60, 112, 104, 6000, 4, 10, -2).tone(10, 0).fx(0, 0, 30, 20));
    add("Horror", b("Blood Moon", 110, 130, 100, 6500, 0, 0, -3).rgb(20, -10, -20));
    add("Horror", b("Torch Light", 95, 122, 94, 4200, 6, 10, -3).tone(30, 10));
    add("Horror", b("Pitch Black Helper", 110, 108, 76, 6800, 30, 20, 8));
    add("Horror", b("Cold Basement", 80, 120, 100, 8200, 4, 8, -2).tone(-30, -10));

    add("Anime", b("Anime Bright", 200, 112, 94, 6600, 8, 6, 3).chroma(10));
    add("Anime", b("Pastel Dream", 130, 96, 92, 6500, 18, 20, 6).tone(10, -10));
    add("Anime", b("Cel Pop", 230, 130, 92, 6400, 6, 8, 1).chroma(16));
    add("Anime", b("Studio Soft", 135, 106, 98, 5900, 6, 14, 1).tone(10, 12));
    add("Anime", b("Manga Mono", 0, 138, 100, 6500, 0, 0, 0));
    add("Anime", b("Sakura", 150, 104, 94, 6100, 10, 12, 2).hue(-6).tone(12, 10));

    add("Retro", b("Arcade CRT", 170, 132, 98, 6200, 4, 10, 0).tone(-10, 15).fx(0, 0, 24, 6));
    add("Retro", b("Game Boy", 0, 126, 100, 6500, 0, 0, 0).rgb(-30, 8, -35).tone(10, 15));
    add("Retro", b("Sepia Tape", 40, 108, 102, 4600, 8, 14, 0).tone(30, 20));
    add("Retro", b("VHS 1987", 125, 100, 104, 5800, 12, 22, 0).hue(-6).tone(-15, 15).fx(0, 0, 18, 14));
    add("Retro", b("NES Bright", 190, 110, 96, 6500, 6, 0, 2));
    add("Retro", b("Sega Dusk", 160, 118, 96, 5600, 6, 10, 0).hue(6).tone(20, -10));
    add("Retro", b("Amber Terminal", 0, 130, 100, 6500, 0, 0, 0).rgb(30, 8, -50));
    add("Retro", b("Green Phosphor", 0, 130, 100, 6500, 0, 0, 0).rgb(-40, 30, -40));

    add("Film", b("Teal and Orange", 150, 118, 98, 6200, 8, 10, 0).tone(-35, 30));
    add("Film", b("Noir", 0, 150, 100, 6500, 0, 10, -2));
    add("Film", b("Blockbuster", 135, 124, 96, 6000, 8, 14, 0).tone(-20, 20));
    add("Film", b("Bleach Bypass", 60, 138, 98, 6700, 4, 16, 0));
    add("Film", b("Warm Kodak", 125, 108, 100, 5400, 8, 16, 0).tone(18, 12));
    add("Film", b("Cool Fuji", 115, 108, 100, 7000, 8, 14, 0).tone(-12, -8));
    add("Film", b("Matrix Green", 110, 126, 96, 6500, 0, 0, 0).rgb(-25, 10, -25));
    add("Film", b("Pastel Symmetry", 125, 98, 95, 5700, 14, 16, 2).tone(15, 10));
    add("Film", b("Cross Process", 160, 128, 98, 6500, 6, 0, 0).tone(-40, 40).rgb(10, 0, -10));
    add("Film", b("Dune Orange", 100, 118, 100, 4600, 6, 16, 0).tone(35, 25));
    add("Film", b("Silver Screen", 30, 122, 100, 6500, 6, 16, 0).tone(-8, 8));
    add("Film", b("Neo Thriller", 105, 128, 98, 7000, 8, 12, -1).tone(-30, 8));

    add("Mood", b("Golden Hour", 150, 112, 96, 5000, 6, 14, 1).tone(20, 20));
    add("Mood", b("Overcast Lift", 120, 116, 92, 6900, 10, 12, 2));
    add("Mood", b("Foggy Morning", 85, 98, 92, 7100, 22, 22, 3));
    add("Mood", b("Stormy", 90, 128, 104, 7300, 4, 10, -2).tone(-20, -10));
    add("Mood", b("Desert Heat", 145, 114, 98, 4700, 6, 18, 0).tone(25, 15));
    add("Mood", b("Arctic", 110, 114, 96, 8300, 8, 16, 2).tone(-30, -15));
    add("Mood", b("Moonlight", 80, 116, 90, 8800, 18, 10, -2).tone(-30, -20));
    add("Mood", b("Spring Bloom", 175, 106, 94, 6200, 8, 10, 2).tone(10, 10));
    add("Mood", b("Autumn", 135, 114, 98, 5100, 8, 12, 0).hue(-6).tone(20, 15));
    add("Mood", b("Midnight Blue", 100, 122, 92, 7800, 14, 10, 0).tone(-30, 0));
    add("Mood", b("Sunrise", 140, 108, 96, 5300, 10, 14, 1).tone(15, 22));
    add("Mood", b("Tropical", 190, 110, 94, 6300, 6, 8, 2).chroma(10));

    add("Eyes", b("Reading", 90, 100, 100, 4400, 4, 16, -2));
    add("Eyes", b("Late Night Dim", 95, 98, 104, 3800, 0, 20, -6));
    add("Eyes", b("Soft Contrast", 100, 92, 100, 5800, 10, 10, 0));
    add("Eyes", b("Blue Light Cut", 105, 104, 100, 3200, 4, 12, -2));
    add("Eyes", b("Gentle Day", 108, 100, 98, 5600, 6, 14, 0));
    add("Eyes", b("Low Glare", 100, 96, 100, 5200, 8, 28, -3));

    add("Colour-blind", b("Protanopia Assist", 120, 104, 98, 6500, 4, 6, 0).cb(1));
    add("Colour-blind", b("Deuteranopia Assist", 120, 104, 98, 6500, 4, 6, 0).cb(2));
    add("Colour-blind", b("Tritanopia Assist", 120, 104, 98, 6500, 4, 6, 0).cb(3));
    add("Colour-blind", b("Protan High Contrast", 140, 120, 94, 6500, 8, 8, 1).cb(1));
    add("Colour-blind", b("Deutan High Contrast", 140, 120, 94, 6500, 8, 8, 1).cb(2));

    add("Creative", b("Vaporwave", 170, 114, 96, 6500, 10, 8, 0).hue(-20).tone(-30, 35).rgb(10, 0, 15));
    add("Creative", b("Synthwave", 200, 126, 90, 6200, 8, 6, 0).hue(15).tone(-35, 30));
    add("Creative", b("Infrared", 100, 126, 96, 6500, 0, 0, 0).hue(150));
    add("Creative", b("Alien World", 140, 110, 100, 6500, 0, 0, 0).hue(120));
    add("Creative", b("Radioactive", 190, 126, 94, 6200, 6, 0, 0).hue(60).tone(-20, 30).rgb(0, 15, 0));
    add("Creative", b("Candy", 240, 104, 92, 6500, 10, 8, 2).hue(-12));
    add("Creative", b("Ice and Fire", 170, 124, 96, 6500, 6, 0, 0).tone(-45, 45));
    add("Creative", b("Toxic", 180, 122, 96, 6300, 0, 0, 0).hue(70));
    add("Creative", b("Blue Mono", 0, 120, 96, 6500, 0, 0, 0).rgb(-30, -10, 30));
    add("Creative", b("Gold Rush", 0, 116, 98, 6500, 0, 10, 0).tone(40, 40));
    add("Creative", b("Redshift", 90, 120, 98, 6500, 0, 0, 0).rgb(25, 0, -20));
    add("Creative", b("Greenhouse", 150, 108, 98, 6000, 4, 8, 1).rgb(-8, 14, -8));
    add("Creative", b("Violet Haze", 130, 108, 96, 6500, 12, 12, 0).tone(30, -20).rgb(8, -8, 14));
    add("Creative", b("Sunburn", 120, 124, 96, 5000, 4, 10, 0).rgb(18, 0, -14).tone(10, 30));
    add("Creative", b("Deep Sea", 125, 118, 92, 7600, 10, 8, 0).tone(-35, -10).rgb(-10, 4, 14));
    add("Creative", b("Negative Lift", 100, 140, 108, 6500, 0, 0, -6));
    v
}

pub fn classic_extras() -> Vec<EffectProfile> {
    EffectProfile::presets()
}

pub fn find(name: &str, settings: &AppSettings) -> Option<EffectProfile> {
    if let Some(p) = settings.custom_presets.iter().find(|p| p.name == name) {
        return Some(p.clone());
    }
    if let Some(e) = all().into_iter().find(|e| e.profile.name == name) {
        return Some(e.profile);
    }
    classic_extras().into_iter().find(|p| p.name == name)
}

pub fn cycle_list(settings: &AppSettings) -> Vec<EffectProfile> {
    let favs: Vec<EffectProfile> = settings
        .favorites
        .iter()
        .filter_map(|n| find(n, settings))
        .collect();
    if !favs.is_empty() {
        return favs;
    }
    let mut v = classic_extras();
    v.extend(all().into_iter().map(|e| e.profile));
    v
}

pub fn random_look() -> EffectProfile {
    let mut x = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(88172645463325252)
        | 1;
    let mut next = move |lo: i32, hi: i32| -> i32 {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        lo + (x % ((hi - lo + 1) as u64)) as i32
    };
    let mut p = EffectProfile::neutral();
    p.name = format!("Surprise {}", next(100, 999));
    p.vibrance = next(95, 200);
    p.chroma_boost = next(0, 14);
    p.contrast = next(96, 130);
    p.gamma = next(84, 104);
    p.temperature = next(4600, 8000);
    p.black_lift = next(0, 20);
    p.highlight_roll = next(0, 20);
    p.brightness = next(-2, 4);
    p.shadow_tint = next(-40, 40);
    p.highlight_tint = next(-40, 40);
    if next(0, 3) == 0 {
        p.hue_shift = next(-25, 25);
    }
    p.sanitize();
    p
}

pub fn guess_for_exe(exe: &str) -> EffectProfile {
    let n = exe.to_lowercase();
    let has = |keys: &[&str]| keys.iter().any(|k| n.contains(k));
    let pick = |name: &str| -> EffectProfile {
        all()
            .into_iter()
            .map(|e| e.profile)
            .chain(classic_extras())
            .find(|p| p.name == name)
            .unwrap_or_else(EffectProfile::crisp_fps)
    };
    if has(&["valorant", "cs2", "csgo", "overwatch", "apex", "r5apex", "cod", "modernwarfare", "fortnite", "pubg", "rainbow", "siege", "tarkov"]) {
        pick("Clear Corners")
    } else if has(&["forza", "nfs", "needforspeed", "assetto", "f1_", "dirt", "trackmania"]) {
        pick("Apex Speed")
    } else if has(&["resident", "re2", "re4", "silenthill", "outlast", "amnesia", "phasmo", "dead"]) {
        pick("Dread")
    } else if has(&["genshin", "honkai", "yuanshen", "persona", "naruto"]) {
        pick("Anime Bright")
    } else if has(&["witcher", "cyberpunk", "eldenring", "skyrim", "gta", "rdr", "reddead"]) {
        pick("Blockbuster")
    } else {
        EffectProfile::crisp_fps()
    }
}
