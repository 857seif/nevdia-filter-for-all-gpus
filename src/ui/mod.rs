use crate::effects::{grade_rgb, spatial_enhance, vignette_factor, EffectProfile};
use crate::engine::FilterEngine;
use crate::gpu::GpuManager;
use crate::settings::{AppSettings, GameEntry};
use eframe::egui::{self, Color32, RichText, Slider};
use std::{
    path::Path,
    process::Command,
    sync::{Arc, Mutex},
};

pub const BG: Color32 = Color32::from_rgb(11, 12, 18);
pub const CARD: Color32 = Color32::from_rgb(20, 22, 32);
pub const CARD_HI: Color32 = Color32::from_rgb(28, 30, 44);
pub const LINE: Color32 = Color32::from_rgb(38, 41, 58);
pub const ACCENT: Color32 = Color32::from_rgb(124, 92, 255);
pub const ACCENT_DIM: Color32 = Color32::from_rgb(52, 40, 110);
pub const MINT: Color32 = Color32::from_rgb(0, 214, 180);
pub const TEXT: Color32 = Color32::from_rgb(232, 234, 242);
pub const MUTED: Color32 = Color32::from_rgb(125, 130, 150);

pub fn apply_theme(ctx: &egui::Context) {
    use egui::{FontFamily, FontId, Rounding, Stroke, TextStyle};
    let mut style = (*ctx.style()).clone();
    let mut v = egui::Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = CARD;
    v.extreme_bg_color = Color32::from_rgb(8, 9, 14);
    v.faint_bg_color = CARD;
    v.override_text_color = Some(TEXT);
    v.selection.bg_fill = ACCENT;
    v.selection.stroke = Stroke::new(1.0, TEXT);
    v.hyperlink_color = MINT;
    let r = Rounding::same(10.0);
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.rounding = r;
    }
    v.widgets.noninteractive.bg_fill = CARD;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
    v.widgets.inactive.bg_fill = Color32::from_rgb(30, 32, 46);
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(30, 32, 46);
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, LINE);
    v.widgets.hovered.bg_fill = Color32::from_rgb(44, 40, 84);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(44, 40, 84);
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
    v.widgets.active.bg_fill = ACCENT;
    v.widgets.active.weak_bg_fill = ACCENT_DIM;
    v.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT);
    style.visuals = v;
    style.spacing.item_spacing = egui::vec2(10.0, 9.0);
    style.spacing.button_padding = egui::vec2(14.0, 7.0);
    style.spacing.slider_width = 230.0;
    style.spacing.interact_size.y = 26.0;
    style.text_styles.insert(TextStyle::Heading, FontId::new(26.0, FontFamily::Proportional));
    style.text_styles.insert(TextStyle::Body, FontId::new(14.5, FontFamily::Proportional));
    style.text_styles.insert(TextStyle::Button, FontId::new(14.5, FontFamily::Proportional));
    style.text_styles.insert(TextStyle::Small, FontId::new(12.0, FontFamily::Proportional));
    ctx.set_style(style);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Filter,
    Games,
    Settings,
}

pub struct FilterApp {
    settings: Arc<Mutex<AppSettings>>,
    gpu: Arc<Mutex<GpuManager>>,
    #[allow(dead_code)]
    engine: Arc<Mutex<FilterEngine>>,
    status: String,
    page: Page,
    preview_base: Vec<[f32; 3]>,
    preview_tex: Option<egui::TextureHandle>,
    preview_for: Option<EffectProfile>,

    selected: usize,
    new_preset_name: String,
    confirm_reset: bool,
    search: String,
    cat: usize,
    blend_t: f32,
    sched_preset: String,
    sched_from: u32,
    sched_to: u32,
}

const PW: usize = 360;
const PH: usize = 190;

fn make_preview_base() -> Vec<[f32; 3]> {
    let mut v = vec![[0.0f32; 3]; PW * PH];
    for y in 0..PH {
        for x in 0..PW {
            let (fx, fy) = (x as f32 / PW as f32, y as f32 / PH as f32);

            let mut c = [0.33 + 0.25 * fy, 0.38 + 0.12 * fy, 0.55 - 0.12 * fy];
            let (dx, dy) = (fx - 0.78, fy - 0.24);
            if dx * dx * 2.2 + dy * dy * 4.0 < 0.012 {
                c = [0.85, 0.78, 0.55];
            }
            let ridge = 0.62 + 0.10 * (fx * 9.0).sin() + 0.05 * (fx * 23.0).sin();
            if fy > ridge {
                c = [0.30 + 0.06 * fy, 0.42, 0.33];
            }
            if fx > 0.12 && fx < 0.30 && fy > 0.38 {
                c = [0.36, 0.36, 0.42];
                if ((x / 6) + (y / 6)) % 2 == 0 && (x % 6) < 3 && (y % 6) < 3 && fy < 0.9 {
                    c = [0.62, 0.58, 0.40];
                }
            }
            if fy > 0.86 && fx > 0.4 && fx < 0.9 && (y % 4) < 2 {
                c = [0.75, 0.75, 0.78];
            }
            v[y * PW + x] = c;
        }
    }
    v
}

fn build_preview(base: &[[f32; 3]], p: &EffectProfile) -> egui::ColorImage {
    const W: [f32; 3] = [0.2126, 0.7152, 0.0722];
    let luma = |c: [f32; 3]| c[0] * W[0] + c[1] * W[1] + c[2] * W[2];
    let sharpen = p.sharpening as f32 / 100.0;
    let clarity = p.clarity as f32 / 100.0;
    let mut out = vec![0u8; PW * PH * 3];
    for y in 0..PH {
        for x in 0..PW {
            let mut px = base[y * PW + x];
            if x >= PW / 2 {
                let mut blur = [0.0f32; 3];
                let (mut lmin, mut lmax) = (f32::INFINITY, f32::NEG_INFINITY);
                for dy in -1isize..=1 {
                    for dx in -1isize..=1 {
                        let sx = (x as isize + dx).clamp(0, PW as isize - 1) as usize;
                        let sy = (y as isize + dy).clamp(0, PH as isize - 1) as usize;
                        let c = base[sy * PW + sx];
                        for k in 0..3 {
                            blur[k] += c[k] / 9.0;
                        }
                        let l = luma(c);
                        lmin = lmin.min(l);
                        lmax = lmax.max(l);
                    }
                }
                let e = spatial_enhance((px[0], px[1], px[2]), (blur[0], blur[1], blur[2]), lmin, lmax, sharpen, clarity);
                let g = grade_rgb(p, e.0, e.1, e.2);
                let vf = vignette_factor(x as f32 / PW as f32, y as f32 / PH as f32, p.vignette as f32 / 100.0);
                px = [g.0 * vf, g.1 * vf, g.2 * vf];
            }
            let i = (y * PW + x) * 3;
            for k in 0..3 {
                out[i + k] = (px[k].clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            }
        }
    }
    egui::ColorImage::from_rgb([PW, PH], &out)
}

fn card<R>(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::none()
        .fill(CARD)
        .stroke(egui::Stroke::new(1.0, LINE))
        .rounding(14.0)
        .inner_margin(egui::Margin::same(16.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(title).size(11.5).strong().color(MUTED));
            ui.add_space(4.0);
            add(ui)
        })
        .inner
}

fn pill_button(ui: &mut egui::Ui, text: &str, fill: Color32, fg: Color32) -> egui::Response {
    ui.add(
        egui::Button::new(RichText::new(text).strong().color(fg))
            .fill(fill)
            .rounding(10.0)
            .min_size(egui::vec2(0.0, 32.0)),
    )
}

impl FilterApp {
    pub fn new(
        settings: Arc<Mutex<AppSettings>>,
        gpu: Arc<Mutex<GpuManager>>,
        engine: Arc<Mutex<FilterEngine>>,
    ) -> Self {
        {
            let s = settings.lock().unwrap();
            let mut g = gpu.lock().unwrap();
            g.set_video_enabled(s.video_enhance);
            g.set_shader_enabled(s.shader_enhance);
        }
        Self {
            settings,
            gpu,
            engine,
            status: String::new(),
            page: Page::Filter,
            preview_base: make_preview_base(),
            preview_tex: None,
            preview_for: None,
            selected: 0,
            new_preset_name: String::new(),
            confirm_reset: false,
            search: String::new(),
            cat: 0,
            blend_t: 50.0,
            sched_preset: "Warm Evening".into(),
            sched_from: 18,
            sched_to: 23,
        }
    }

    fn nav_item(ui: &mut egui::Ui, label: &str, active: bool) -> bool {
        let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 38.0), egui::Sense::click());
        let fill = if active {
            Color32::from_rgb(36, 30, 70)
        } else if resp.hovered() {
            Color32::from_rgb(26, 28, 40)
        } else {
            Color32::TRANSPARENT
        };
        ui.painter().rect_filled(rect, 10.0, fill);
        if active {
            ui.painter()
                .circle_filled(egui::pos2(rect.left() + 16.0, rect.center().y), 4.5, ACCENT);
        }
        ui.painter().text(
            egui::pos2(rect.left() + 32.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(15.0),
            if active { TEXT } else { MUTED },
        );
        resp.clicked()
    }

    fn sidebar(&mut self, ctx: &egui::Context) {
        egui::SidePanel::left("nav")
            .exact_width(190.0)
            .resizable(false)
            .frame(
                egui::Frame::none()
                    .fill(Color32::from_rgb(15, 16, 24))
                    .inner_margin(egui::Margin::same(14.0)),
            )
            .show(ctx, |ui| {
                ui.add_space(6.0);
                ui.label(RichText::new("GAME FILTER").size(22.0).strong().color(TEXT));
                ui.label(RichText::new("GAME FILTER").size(11.0).strong().color(ACCENT));
                ui.add_space(18.0);
                for (p, name) in [
                    (Page::Filter, "Filter"),
                    (Page::Games, "Games"),
                    (Page::Settings, "Settings"),
                ] {
                    if Self::nav_item(ui, name, self.page == p) {
                        self.page = p;
                    }
                }
                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    let (on, shader_on) = {
                        let s = self.settings.lock().unwrap();
                        (s.enabled, s.shader_enhance)
                    };
                    egui::Frame::none()
                        .fill(if on { Color32::from_rgb(16, 40, 38) } else { Color32::from_rgb(40, 22, 28) })
                        .rounding(12.0)
                        .inner_margin(egui::Margin::symmetric(12.0, 10.0))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            let (txt, col) = if on { ("Filter ACTIVE", MINT) } else { ("Filter OFF", Color32::from_rgb(255, 120, 140)) };
                            ui.label(RichText::new(format!("●  {txt}")).strong().color(col));
                            let engine_line = if shader_on {
                                crate::gpu::shader::status()
                            } else {
                                "Classic engine (vibrance + gamma + matrix)".to_string()
                            };
                            ui.label(RichText::new(engine_line).small().color(MUTED));
                        });
                });
            });
    }

    fn preview_card(&mut self, ui: &mut egui::Ui) {
        let profile = {
            let s = self.settings.lock().unwrap();
            let p = s.games.get(self.selected).map(|g| g.profile.clone()).unwrap_or_else(|| s.desktop.clone());
            let p = s.quick_look.clone().unwrap_or(p);
            p.scaled(s.strength as f32 / 100.0)
        };
        if self.preview_for.as_ref() != Some(&profile) || self.preview_tex.is_none() {
            let img = build_preview(&self.preview_base, &profile);
            match &mut self.preview_tex {
                Some(t) => t.set(img, egui::TextureOptions::LINEAR),
                None => self.preview_tex = Some(ui.ctx().load_texture("preview", img, egui::TextureOptions::LINEAR)),
            }
            self.preview_for = Some(profile);
        }
        card(ui, "LIVE PREVIEW  (left: original, right: filtered)", |ui| {
            if let Some(tex) = &self.preview_tex {
                let w = ui.available_width().min(560.0);
                let size = egui::vec2(w, w * PH as f32 / PW as f32);
                let resp = ui.add(egui::Image::new((tex.id(), size)).rounding(10.0));
                let r = resp.rect;
                ui.painter().line_segment(
                    [egui::pos2(r.center().x, r.top()), egui::pos2(r.center().x, r.bottom())],
                    egui::Stroke::new(2.0, Color32::WHITE),
                );
                ui.painter().text(r.left_top() + egui::vec2(10.0, 8.0), egui::Align2::LEFT_TOP, "BEFORE", egui::FontId::proportional(11.0), Color32::WHITE);
                ui.painter().text(r.right_top() + egui::vec2(-10.0, 8.0), egui::Align2::RIGHT_TOP, "AFTER", egui::FontId::proportional(11.0), Color32::WHITE);
            }
            ui.label(RichText::new("Preview is a quick approximation of the full look. On the classic engine the ※ effects (sharpness, clarity, vignette, grain) are not applied on screen.").small().color(MUTED));
        });
        ui.add_space(10.0);
    }

    fn page_filter(&mut self, ui: &mut egui::Ui) {
        self.preview_card(ui);
        let mut start = false;
        let mut stop = false;
        let mut chosen: Option<EffectProfile> = None;
        let mut changed = false;
        let mut compare_toggle = false;
        let mut strength_changed = false;
        let mut io_action: Option<bool> = None;
        let mut presets_changed = false;
        let mut io_msg: Option<String> = None;
        {
            let mut settings = self.settings.lock().unwrap();
            let sel = self.selected;
            let enabled = settings.enabled;
            let target_name = settings
                .games
                .get(sel)
                .map(|g| g.process.clone())
                .unwrap_or_else(|| "Desktop".into());

            card(ui, "STATUS", |ui| {
                ui.horizontal(|ui| {
                    if enabled {
                        if pill_button(ui, "■  Turn filter off", Color32::from_rgb(52, 30, 40), Color32::from_rgb(255, 150, 165)).clicked() {
                            stop = true;
                        }
                    } else if pill_button(ui, "▶  Turn filter on", ACCENT, Color32::WHITE).clicked() {
                        start = true;
                    }
                    let cmp = crate::gpu::shader::compare_on();
                    if pill_button(
                        ui,
                        if cmp { "◐  Compare: ON" } else { "◐  Before / After" },
                        if cmp { ACCENT_DIM } else { CARD_HI },
                        TEXT,
                    )
                    .clicked()
                    {
                        compare_toggle = true;
                    }
                    ui.label(RichText::new("Ctrl+Alt+B").small().color(MUTED));
                });
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    ui.label("Strength");
                    let mut st = settings.strength as i32;
                    if ui
                        .add(Slider::new(&mut st, 0..=150).suffix("%").trailing_fill(true))
                        .changed()
                    {
                        settings.strength = st as u32;
                        strength_changed = true;
                    }
                });
                if let Some(q) = settings.quick_look.clone() {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("⚡ Quick look active: {}", q.name)).color(MINT));
                        if ui.button("Back to my look").clicked() {
                            settings.quick_look = None;
                            strength_changed = true;
                        }
                    });
                }
                ui.label(
                    RichText::new(format!("Look for: {target_name}.  Strength scales the whole look, 100% = as designed."))
                        .small()
                        .color(MUTED),
                );
            });
            ui.add_space(10.0);

            let AppSettings { desktop, games, custom_presets, favorites, slot_a, slot_b, .. } = &mut *settings;
            let profile = if let Some(game) = games.get_mut(sel) { &mut game.profile } else { desktop };

            card(ui, "PRESETS", |ui| {
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.search).hint_text("Search looks").desired_width(200.0));
                    if pill_button(ui, "🎲  Surprise me", ACCENT, Color32::WHITE).clicked() {
                        chosen = Some(crate::presets::random_look());
                    }
                    if ui.add(egui::Button::new("↺ Reset").rounding(10.0).min_size(egui::vec2(80.0, 32.0))).clicked() {
                        chosen = Some(EffectProfile::neutral());
                    }
                });
                ui.horizontal_wrapped(|ui| {
                    let mut labels: Vec<String> = vec!["All".into(), "♥ Favorites".into(), "★ Mine".into()];
                    labels.extend(crate::presets::CATEGORIES.iter().map(|c| c.to_string()));
                    for (i, l) in labels.iter().enumerate() {
                        let on = self.cat == i;
                        let btn = egui::Button::new(RichText::new(l).color(if on { Color32::WHITE } else { MUTED }))
                            .fill(if on { ACCENT_DIM } else { Color32::TRANSPARENT })
                            .stroke(egui::Stroke::new(1.0, if on { ACCENT } else { LINE }))
                            .rounding(14.0);
                        if ui.add(btn).clicked() {
                            self.cat = i;
                        }
                    }
                });
                let q = self.search.to_lowercase();
                let lib = crate::presets::all();
                let mut items: Vec<EffectProfile> = Vec::new();
                match self.cat {
                    0 => {
                        items.extend(EffectProfile::presets());
                        items.extend(lib.iter().map(|e| e.profile.clone()));
                    }
                    1 => {
                        let classic = EffectProfile::presets();
                        for n in favorites.iter() {
                            if let Some(p) = custom_presets.iter().find(|p| &p.name == n) {
                                items.push(p.clone());
                            } else if let Some(e) = lib.iter().find(|e| &e.profile.name == n) {
                                items.push(e.profile.clone());
                            } else if let Some(p) = classic.iter().find(|p| &p.name == n) {
                                items.push(p.clone());
                            }
                        }
                    }
                    2 => items.extend(custom_presets.iter().cloned()),
                    n => {
                        let cat = crate::presets::CATEGORIES[n - 3];
                        items.extend(lib.iter().filter(|e| e.cat == cat).map(|e| e.profile.clone()));
                    }
                }
                if !q.is_empty() {
                    items.retain(|p| p.name.to_lowercase().contains(&q));
                }
                if items.is_empty() {
                    ui.label(RichText::new("Nothing here yet.").small().color(MUTED));
                }
                let mut del: Option<String> = None;
                let mut fav_toggle: Option<String> = None;
                egui::ScrollArea::vertical().max_height(260.0).id_salt("presets_scroll").show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        for p in &items {
                            let sel = profile.name == p.name;
                            let fav = favorites.contains(&p.name);
                            let label = if fav { format!("♥ {}", p.name) } else { p.name.clone() };
                            let text = RichText::new(label).strong().color(if sel { Color32::WHITE } else { TEXT });
                            let btn = egui::Button::new(text)
                                .fill(if sel { ACCENT_DIM } else { Color32::from_rgb(26, 28, 40) })
                                .stroke(egui::Stroke::new(1.0, if sel { ACCENT } else { LINE }))
                                .rounding(10.0)
                                .min_size(egui::vec2(96.0, 34.0));
                            let r = ui.add(btn).on_hover_text(if self.cat == 2 {
                                "Click to use, right-click to delete"
                            } else {
                                "Click to use, right-click for favorite"
                            });
                            if r.clicked() {
                                chosen = Some(p.clone());
                            }
                            if r.secondary_clicked() {
                                if self.cat == 2 {
                                    del = Some(p.name.clone());
                                } else {
                                    fav_toggle = Some(p.name.clone());
                                }
                            }
                        }
                    });
                });
                if let Some(n) = del {
                    custom_presets.retain(|p| p.name != n);
                    favorites.retain(|f| f != &n);
                    presets_changed = true;
                }
                if let Some(n) = fav_toggle {
                    if favorites.contains(&n) {
                        favorites.retain(|f| f != &n);
                    } else {
                        favorites.push(n);
                    }
                    presets_changed = true;
                }
            });
            ui.add_space(10.0);

            card(ui, "A / B BLEND", |ui| {
                ui.horizontal(|ui| {
                    if ui.button("Store as A").clicked() {
                        *slot_a = Some(profile.clone());
                        presets_changed = true;
                    }
                    ui.label(RichText::new(slot_a.as_ref().map(|p| p.name.as_str()).unwrap_or("empty")).color(MUTED));
                    if ui.button("Store as B").clicked() {
                        *slot_b = Some(profile.clone());
                        presets_changed = true;
                    }
                    ui.label(RichText::new(slot_b.as_ref().map(|p| p.name.as_str()).unwrap_or("empty")).color(MUTED));
                });
                ui.horizontal(|ui| {
                    ui.label("A");
                    ui.add(Slider::new(&mut self.blend_t, 0.0..=100.0).suffix("%").trailing_fill(true));
                    ui.label("B");
                    if ui.button("Apply blend").clicked() {
                        if let (Some(a), Some(bb)) = (slot_a.as_ref(), slot_b.as_ref()) {
                            chosen = Some(crate::effects::blend(a, bb, self.blend_t / 100.0));
                        }
                    }
                    if ui.button("Swap A/B").clicked() {
                        std::mem::swap(slot_a, slot_b);
                        presets_changed = true;
                    }
                });
            });
            ui.add_space(10.0);

            card(ui, "SAVE YOUR LOOK", |ui| {
                ui.horizontal(|ui| {
                    ui.add(egui::TextEdit::singleline(&mut self.new_preset_name).hint_text("Name your look").desired_width(180.0));
                    if ui.button("★  Save as preset").clicked() && !self.new_preset_name.trim().is_empty() {
                        let mut p = profile.clone();
                        p.name = self.new_preset_name.trim().to_string();
                        custom_presets.retain(|c| c.name != p.name);
                        custom_presets.push(p.clone());
                        profile.name = p.name;
                        self.new_preset_name.clear();
                        presets_changed = true;
                    }
                });
            });
            ui.add_space(10.0);

            card(ui, "SHARE LOOK", |ui| {
                ui.horizontal(|ui| {
                    if ui.button("💾  Export look").clicked() {
                        io_action = Some(true);
                    }
                    if ui.button("📥  Import look").clicked() {
                        io_action = Some(false);
                    }
                });
            });
            ui.add_space(10.0);

            card(ui, "TUNING", |ui| {
                ui.columns(2, |cols| {
                    let (l, r) = cols.split_at_mut(1);
                    let (l, r) = (&mut l[0], &mut r[0]);
                    changed |= slider_row(l, "Vibrance", &mut profile.vibrance, 0..=300, "%");
                    changed |= slider_row(l, "Extra colour", &mut profile.chroma_boost, 0..=80, "%");
                    changed |= slider_row(l, "Contrast", &mut profile.contrast, 50..=160, "%");
                    changed |= slider_row(l, "Brightness", &mut profile.brightness, -30..=30, "");
                    changed |= slider_row(l, "Gamma", &mut profile.gamma, 70..=140, "%");
                    changed |= slider_row(l, "Shadows", &mut profile.black_lift, 0..=40, "");
                    changed |= slider_row(l, "Highlight soft", &mut profile.highlight_roll, 0..=60, "%");
                    changed |= slider_row(l, "Warmth", &mut profile.temperature, 2700..=10000, " K");
                    changed |= slider_row(l, "Hue rotation", &mut profile.hue_shift, -180..=180, "°");
                    changed |= slider_row(l, "Shadow tone", &mut profile.shadow_tint, -100..=100, "");
                    changed |= slider_row(l, "Highlight tone", &mut profile.highlight_tint, -100..=100, "");
                    changed |= slider_row(l, "Red channel", &mut profile.red_gain, -50..=50, "");
                    changed |= slider_row(l, "Green channel", &mut profile.green_gain, -50..=50, "");
                    changed |= slider_row(l, "Blue channel", &mut profile.blue_gain, -50..=50, "");
                    changed |= slider_row(r, "Sharpness ※", &mut profile.sharpening, 0..=100, "%");
                    changed |= slider_row(r, "Clarity ※", &mut profile.clarity, 0..=100, "%");
                    changed |= slider_row(r, "Vignette ※", &mut profile.vignette, 0..=100, "%");
                    changed |= slider_row(r, "Film grain ※", &mut profile.grain, 0..=100, "%");
                    r.label(RichText::new("Colour-blind assist").color(MUTED));
                    let mut cbm = profile.cb_mode;
                    let cb_names = ["Off", "Protanopia (red)", "Deuteranopia (green)", "Tritanopia (blue)"];
                    egui::ComboBox::from_id_salt("cb_mode")
                        .selected_text(cb_names[cbm.clamp(0, 3) as usize])
                        .show_ui(r, |ui| {
                            for (i, n) in cb_names.iter().enumerate() {
                                ui.selectable_value(&mut cbm, i as i32, *n);
                            }
                        });
                    if cbm != profile.cb_mode {
                        profile.cb_mode = cbm;
                        changed = true;
                    }
                });
                ui.label(
                    RichText::new("※ needs the experimental shader overlay (Settings). Everything else works on the classic engine.")
                        .small()
                        .color(MUTED),
                );
            });

            if let Some(export) = io_action {
                if export {
                    if let Some(path) = rfd::FileDialog::new()
                        .set_file_name(&format!("{}.gamefilter-look.json", profile.name))
                        .add_filter("Game Filter look", &["json"])
                        .save_file()
                    {
                        io_msg = Some(match serde_json::to_string_pretty(&*profile) {
                            Ok(j) => match std::fs::write(&path, j) {
                                Ok(()) => "Look exported".to_string(),
                                Err(e) => format!("Export failed: {e}"),
                            },
                            Err(e) => format!("Export failed: {e}"),
                        });
                    }
                } else if let Some(path) = rfd::FileDialog::new().add_filter("Game Filter look", &["json"]).pick_file() {
                    io_msg = Some(match std::fs::read_to_string(&path)
                        .map_err(|e| e.to_string())
                        .and_then(|t| serde_json::from_str::<EffectProfile>(&t).map_err(|e| e.to_string()))
                    {
                        Ok(p) => {
                            chosen = Some(p);
                            "Look imported".to_string()
                        }
                        Err(e) => format!("Import failed: {e}"),
                    });
                }
            }
            let applied = chosen.is_some();
            if let Some(preset) = chosen {
                *profile = preset;
                changed = true;
            }
            if changed {
                profile.sanitize();
            }
            if applied {
                settings.quick_look = None;
            }
            if start {
                settings.enabled = true;
            }
            if stop {
                settings.enabled = false;
            }
            if changed || start || stop || strength_changed || presets_changed {
                settings.save();
            }
        }
        if let Some(m) = io_msg {
            self.status = m;
        }
        if compare_toggle {
            let now = !crate::gpu::shader::compare_on();
            crate::gpu::shader::set_compare(now);
        }
    }

    fn page_games(&mut self, ui: &mut egui::Ui) {
        let mut add = false;
        let mut launch: Option<usize> = None;
        let mut remove: Option<usize> = None;
        let mut select: Option<usize> = None;
        {
            let mut settings = self.settings.lock().unwrap();
            let before: Vec<bool> = settings.games.iter().map(|g| g.enabled).collect();
            card(ui, "YOUR GAMES", |ui| {
                if settings.games.is_empty() {
                    ui.label(RichText::new("No games yet. Add a game EXE and the filter turns on by itself when that game is in front.").color(MUTED));
                }
                for (i, g) in settings.games.iter_mut().enumerate() {
                    egui::Frame::none()
                        .fill(if i == self.selected { Color32::from_rgb(30, 26, 58) } else { CARD_HI })
                        .stroke(egui::Stroke::new(1.0, if i == self.selected { ACCENT } else { LINE }))
                        .rounding(12.0)
                        .inner_margin(egui::Margin::same(12.0))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.checkbox(&mut g.enabled, "");
                                ui.vertical(|ui| {
                                    ui.label(RichText::new(&g.process).strong());
                                    ui.label(RichText::new(format!("Look: {}", g.profile.name)).small().color(MUTED));
                                });
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.button("✕").on_hover_text("Remove").clicked() {
                                        remove = Some(i);
                                    }
                                    if ui.button("▶ Play").clicked() {
                                        launch = Some(i);
                                    }
                                    if ui.button("Edit look").clicked() {
                                        select = Some(i);
                                    }
                                });
                            });
                        });
                }
                ui.add_space(4.0);
                if pill_button(ui, "＋  Add game EXE", ACCENT, Color32::WHITE).clicked() {
                    add = true;
                }
                ui.label(
                    RichText::new("Tip: run the game in Borderless / Windowed Fullscreen. Exclusive fullscreen cannot be filtered by any overlay.")
                        .small()
                        .color(MUTED),
                );
            });
            let after: Vec<bool> = settings.games.iter().map(|g| g.enabled).collect();
            if before != after {
                settings.save();
            }
        }
        if add {
            if let Some(path) = rfd::FileDialog::new().add_filter("Windows executable", &["exe"]).pick_file() {
                let process = path.file_name().and_then(|n| n.to_str()).unwrap_or("game.exe").to_string();
                let mut settings = self.settings.lock().unwrap();
                let look = crate::presets::guess_for_exe(&process);
                settings.games.push(GameEntry {
                    process,
                    executable_path: Some(path.to_string_lossy().into_owned()),
                    enabled: true,
                    profile: look,
                });
                self.selected = settings.games.len() - 1;
                settings.save();
                self.status = "Game added".into();
            }
        }
        if let Some(i) = select {
            self.selected = i;
            self.page = Page::Filter;
        }
        if let Some(i) = remove {
            let mut settings = self.settings.lock().unwrap();
            if i < settings.games.len() {
                settings.games.remove(i);
                settings.save();
            }
            if self.selected >= settings.games.len() {
                self.selected = settings.games.len().saturating_sub(1);
            }
        }
        if let Some(i) = launch {
            let path = self.settings.lock().unwrap().games.get(i).and_then(|g| g.executable_path.clone());
            self.status = match path {
                Some(path) => {
                    let exe = Path::new(&path);
                    match Command::new(exe).current_dir(exe.parent().unwrap_or(Path::new("."))).spawn() {
                        Ok(_) => "Game launched".into(),
                        Err(e) => format!("Could not launch game: {e}"),
                    }
                }
                None => "This entry has no saved path".into(),
            };
        }
    }

    fn page_settings(&mut self, ui: &mut egui::Ui) {
        let mut video_toggle: Option<bool> = None;
        let mut shader_toggle: Option<bool> = None;
        let mut restore = false;
        let mut reset_all = false;
        {
            let mut settings = self.settings.lock().unwrap();
            let gpu = self.gpu.lock().unwrap();
            card(ui, "RENDERING", |ui| {
                ui.label(RichText::new("Engine: classic (native vibrance + gamma ramp + colour matrix)").small().color(MINT));
                ui.label(RichText::new(format!("GPU: {}", gpu.description())).small().color(MUTED));
                if gpu.has_shader_layer() {
                    let mut se = settings.shader_enhance;
                    if ui.checkbox(&mut se, "EXPERIMENTAL shader overlay (sharpness, clarity, grain)").changed() {
                        shader_toggle = Some(se);
                    }
                    ui.label(
                        RichText::new("Off by default: on some PCs it shows a black layer on top of the game. Turn it off again if that happens to you. The classic engine above works everywhere.")
                            .small()
                            .color(MUTED),
                    );
                }
                if gpu.has_video_layer() {
                    let mut ve = settings.video_enhance;
                    if ui.checkbox(&mut ve, "EXPERIMENTAL video enhance (D3D11 video processor)").changed() {
                        video_toggle = Some(ve);
                    }
                }
            });
            ui.add_space(10.0);
            card(ui, "WHEN TO FILTER", |ui| {
                let mut v = settings.game_only;
                if ui.checkbox(&mut v, "Only filter while a listed game is in front (desktop stays normal)").changed() {
                    settings.game_only = v;
                    settings.save();
                }
                ui.label(RichText::new("Off = the look stays on for the selected game even if its launcher window is in front.").small().color(MUTED));
            });
            ui.add_space(10.0);
            card(ui, "NIGHT MODE", |ui| {
                let mut nm = settings.night_mode;
                if ui.checkbox(&mut nm, "Warm evening look at night (easy on the eyes)").changed() {
                    settings.night_mode = nm;
                    settings.save();
                }
                if settings.night_mode {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("From").color(MUTED));
                        let mut st = settings.night_start as i32;
                        if ui.add(Slider::new(&mut st, 0..=23).suffix(":00")).changed() {
                            settings.night_start = st as u32;
                            settings.save();
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Until").color(MUTED));
                        let mut en = settings.night_end as i32;
                        if ui.add(Slider::new(&mut en, 0..=23).suffix(":00")).changed() {
                            settings.night_end = en as u32;
                            settings.save();
                        }
                    });
                    ui.label(RichText::new("Uses the built-in Warm Evening look; your normal look returns in the morning.").small().color(MUTED));
                }
            });
            ui.add_space(10.0);
            card(ui, "SCHEDULED LOOKS", |ui| {
                let mut rm: Option<usize> = None;
                for (i, e) in settings.schedules.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(format!("{:02}:00 to {:02}:00   {}", e.start, e.end, e.preset));
                        if ui.button("✕").clicked() {
                            rm = Some(i);
                        }
                    });
                }
                if let Some(i) = rm {
                    settings.schedules.remove(i);
                    settings.save();
                }
                ui.horizontal(|ui| {
                    egui::ComboBox::from_id_salt("sched_preset")
                        .selected_text(self.sched_preset.clone())
                        .show_ui(ui, |ui| {
                            let mut names: Vec<String> = crate::presets::cycle_list(&settings).into_iter().map(|p| p.name).collect();
                            names.extend(settings.custom_presets.iter().map(|p| p.name.clone()));
                            names.dedup();
                            for n in names {
                                ui.selectable_value(&mut self.sched_preset, n.clone(), n);
                            }
                        });
                });
                ui.horizontal(|ui| {
                    let mut f = self.sched_from as i32;
                    let mut t = self.sched_to as i32;
                    ui.label(RichText::new("From").color(MUTED));
                    ui.add(Slider::new(&mut f, 0..=23).suffix(":00"));
                    ui.label(RichText::new("Until").color(MUTED));
                    ui.add(Slider::new(&mut t, 0..=23).suffix(":00"));
                    self.sched_from = f as u32;
                    self.sched_to = t as u32;
                    if ui.button("Add").clicked() {
                        settings.schedules.push(crate::settings::ScheduleEntry {
                            start: self.sched_from,
                            end: self.sched_to,
                            preset: self.sched_preset.clone(),
                        });
                        settings.save();
                    }
                });
                ui.label(RichText::new("The first matching schedule wins. A quick look (hotkeys) overrides schedules.").small().color(MUTED));
            });
            ui.add_space(10.0);
            card(ui, "STARTUP", |ui| {
                let mut v = settings.start_with_windows;
                if ui.checkbox(&mut v, "Start with Windows").changed() {
                    match crate::settings::set_autostart(v) {
                        Ok(()) => {
                            settings.start_with_windows = v;
                            settings.save();
                        }
                        Err(e) => self.status = format!("Could not change startup: {e}"),
                    }
                }
            });
            ui.add_space(10.0);
            card(ui, "SCREENSHOTS", |ui| {
                let mut v = settings.screenshot_filter_enabled;
                if ui.checkbox(&mut v, "Filtered screenshots (Ctrl+Alt+F12), saved in Pictures").changed() {
                    settings.screenshot_filter_enabled = v;
                    settings.save();
                }
            });
            ui.add_space(10.0);
            card(ui, "DIAGNOSTICS", |ui| {
                let st = crate::gpu::shader::status();
                ui.label(format!("Engine: {}", if settings.shader_enhance { "experimental shader overlay" } else { "classic (vibrance + gamma + matrix)" }));
                ui.label(format!("Overlay: {st}"));
                ui.label(format!("GPU: {}", gpu.description()));
                ui.label(format!("Shader overlay supported: {}", if gpu.has_shader_layer() { "yes" } else { "no" }));
                if ui.button("Restore normal colours now").clicked() {
                    restore = true;
                }
                if !self.confirm_reset {
                    if ui.button("Reset all settings").clicked() {
                        self.confirm_reset = true;
                    }
                } else {
                    ui.horizontal(|ui| {
                        ui.label("Really reset everything?");
                        if ui.button("Yes, reset").clicked() {
                            reset_all = true;
                            self.confirm_reset = false;
                        }
                        if ui.button("Cancel").clicked() {
                            self.confirm_reset = false;
                        }
                    });
                }
                if ui.button("Copy diagnostics").clicked() {
                    ui.ctx().copy_text(format!(
                        "Game Filter v1 | engine: {} | overlay: {st} | gpu: {} | shader layer: {}",
                        if settings.shader_enhance { "shader" } else { "classic" },
                        gpu.description(),
                        gpu.has_shader_layer()
                    ));
                }
            });
            ui.add_space(10.0);
            card(ui, "ABOUT", |ui| {
                ui.label(RichText::new("Game Filter v1").strong());
                ui.label(RichText::new("No drivers, no hooks, no injection: only documented Windows and vendor GPU APIs.").small().color(MUTED));
            });
            ui.add_space(10.0);
            card(ui, "SHORTCUTS", |ui| {
                ui.label("Ctrl + Alt + A     Filter on / off");
                ui.label("Ctrl + Alt + Up / Down   Strength +10% / -10%");
                ui.label("Ctrl + Alt + B     Before / After");
                ui.label("Ctrl + Alt + Right / Left   Next / previous look (favorites first)");
                ui.label("Ctrl + Alt + R     Random look");
                ui.label("Ctrl + Alt + 0     Back to your own look");
                ui.label("Ctrl + Alt + F12   Filtered screenshot");
                ui.label(RichText::new("If colours ever look wrong after a crash run: game-filter.exe --restore-display").small().color(MUTED));
            });
            if let Some(ve) = video_toggle {
                settings.video_enhance = ve;
                if ve {
                    settings.shader_enhance = false;
                }
                settings.save();
            }
            if let Some(se) = shader_toggle {
                settings.shader_enhance = se;
                if se {
                    settings.video_enhance = false;
                }
                settings.save();
            }
        }
        if reset_all {
            let mut s = self.settings.lock().unwrap();
            *s = AppSettings::default();
            s.save();
            self.status = "All settings reset to defaults.".into();
        }
        if restore {
            {
                let mut s = self.settings.lock().unwrap();
                s.enabled = false;
                s.save();
            }
            self.gpu.lock().unwrap().reset();
            self.status = "Filter turned off and colours restored. Turn it on again when ready.".into();
        }
        if let Some(ve) = video_toggle {
            self.gpu.lock().unwrap().set_video_enabled(ve);
        }
        if let Some(se) = shader_toggle {
            self.gpu.lock().unwrap().set_shader_enabled(se);
        }
    }
}

impl eframe::App for FilterApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint_after(std::time::Duration::from_millis(300));
        self.sidebar(ctx);
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(BG).inner_margin(egui::Margin::same(18.0)))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    let title = match self.page {
                        Page::Filter => "Filter",
                        Page::Games => "Games",
                        Page::Settings => "Settings",
                    };
                    ui.label(RichText::new(title).size(24.0).strong());
                    ui.add_space(6.0);
                    match self.page {
                        Page::Filter => self.page_filter(ui),
                        Page::Games => self.page_games(ui),
                        Page::Settings => self.page_settings(ui),
                    }
                    if !self.status.is_empty() {
                        ui.add_space(8.0);
                        ui.label(RichText::new(&self.status).color(MINT));
                    }
                });
            });
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.settings.lock().unwrap().save();
        self.gpu.lock().unwrap().reset();
    }
}

fn slider_row(ui: &mut egui::Ui, label: &str, value: &mut i32, range: std::ops::RangeInclusive<i32>, suffix: &str) -> bool {
    ui.label(RichText::new(label).color(MUTED));
    ui.add(Slider::new(value, range).suffix(suffix).trailing_fill(true)).changed()
}
