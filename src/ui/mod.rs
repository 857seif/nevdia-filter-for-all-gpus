//! Aether Filter — Basic (original) and Advanced control tabs.
use crate::effects::EffectProfile;
use crate::engine::AetherEngine;
use crate::gpu::GpuManager;
use crate::settings::{AppSettings, GameEntry};
use eframe::egui::{self, Color32, RichText, Slider};
use std::{
    path::Path,
    process::Command,
    sync::{Arc, Mutex},
};

// Basic = calm teal, Advanced = vivid violet. The whole panel changes tint
// so the two modes are impossible to confuse.
const PURPLE: Color32 = Color32::from_rgb(190, 165, 255);
const PURPLE_DIM: Color32 = Color32::from_rgb(90, 70, 160);
const TEAL: Color32 = Color32::from_rgb(130, 235, 205);
const TEAL_DIM: Color32 = Color32::from_rgb(30, 105, 95);
const GREEN: Color32 = Color32::from_rgb(120, 220, 160);

pub struct AetherApp {
    settings: Arc<Mutex<AppSettings>>,
    gpu: Arc<Mutex<GpuManager>>,
    #[allow(dead_code)] engine: Arc<Mutex<AetherEngine>>,
    status: String,
    /// false = Basic (the original 1.3 look), true = Advanced shader tools.
    advanced: bool,
}

impl AetherApp {
    pub fn new(
        settings: Arc<Mutex<AppSettings>>,
        gpu: Arc<Mutex<GpuManager>>,
        engine: Arc<Mutex<AetherEngine>>,
    ) -> Self {
        {
            let mut s = settings.lock().unwrap();
            let mut g = gpu.lock().unwrap();
            g.set_video_enabled(s.video_enhance);
            // The app always opens in the simple, original-looking mode.
            if s.shader_enhance {
                s.shader_enhance = false;
                s.save();
            }
            g.set_shader_enabled(false);
        }
        Self {
            settings,
            gpu,
            engine,
            status: String::new(),
            advanced: false,
        }
    }

    /// Leave Advanced mode: turn the shader off and strip effects that did not
    /// exist in the original release, so the game looks exactly like before.
    fn enter_basic(&mut self) {
        {
            let mut s = self.settings.lock().unwrap();
            s.shader_enhance = false;
            let profile = if let Some(game) = s.games.first_mut() {
                &mut game.profile
            } else {
                &mut s.desktop
            };
            let basic = profile.make_basic();
            *profile = basic;
            s.save();
        }
        self.gpu.lock().unwrap().set_shader_enabled(false);
        self.advanced = false;
        self.status = "BASIC mode · original look restored".into();
    }

    /// Enter Pro mode. If the profile is still an untouched Basic one, drop in
    /// the tuned Sweet Spot look so Advanced is impressive immediately.
    fn enter_advanced(&mut self) {
        let should_apply = {
            let s = self.settings.lock().unwrap();
            let profile = s
                .games
                .first()
                .map(|g| &g.profile)
                .unwrap_or(&s.desktop);
            profile.is_basic_untouched()
        };
        if should_apply {
            let mut s = self.settings.lock().unwrap();
            let profile = if let Some(game) = s.games.first_mut() {
                &mut game.profile
            } else {
                &mut s.desktop
            };
            *profile = EffectProfile::sweet_spot();
            s.save();
        }
        self.advanced = true;
        self.status = if should_apply {
            "ADVANCED · ⭐ Sweet Spot applied".into()
        } else {
            "ADVANCED mode · full control".into()
        };
    }

    fn tab_button(ui: &mut egui::Ui, label: &str, active: bool, accent: Color32, dim: Color32) -> bool {
        ui.add(
            egui::Button::new(
                RichText::new(label)
                    .size(16.0)
                    .strong()
                    .color(if active { accent } else { Color32::GRAY }),
            )
            .fill(if active { dim } else { Color32::from_rgb(38, 38, 48) })
            .stroke(if active {
                egui::Stroke::new(1.5, accent)
            } else {
                egui::Stroke::NONE
            })
            .min_size(egui::vec2(130.0, 36.0)),
        )
        .clicked()
    }
}

impl eframe::App for AetherApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.request_repaint_after(std::time::Duration::from_millis(300));

        let accent = if self.advanced { PURPLE } else { TEAL };
        let dim = if self.advanced { PURPLE_DIM } else { TEAL_DIM };
        let panel_bg = if self.advanced {
            Color32::from_rgb(24, 20, 36) // deep violet
        } else {
            Color32::from_rgb(16, 28, 26) // deep teal
        };

        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(&ctx.style()).fill(panel_bg))
            .show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    // ── Header ───────────────────────────────────────────
                    ui.vertical_centered(|ui| {
                        ui.heading(
                            RichText::new("AETHER FILTER")
                                .size(29.0)
                                .strong()
                                .color(accent),
                        );
                        ui.label(
                            RichText::new(if self.advanced {
                                "PRO  ·  FULL COLOR STUDIO"
                            } else {
                                "SIMPLE  ·  ORIGINAL GAME LOOK"
                            })
                            .size(12.0)
                            .strong()
                            .color(accent),
                        );
                    });
                    ui.add_space(8.0);

                    // ── GPU info ─────────────────────────────────────────
                    {
                        let gpu = self.gpu.lock().unwrap();
                        ui.label(
                            RichText::new(format!("GPU  ·  {}", gpu.description()))
                                .small()
                                .color(Color32::LIGHT_BLUE),
                        );
                        if !gpu.has_gpu() {
                            ui.label(
                                RichText::new(
                                    "AMD SAFE MODE — Vibrance via Magnification API · \
                                     Tone/gamma via GDI ramp · \
                                     Set AETHER_ENABLE_UNSAFE_ADL=1 for native Radeon saturation.",
                                )
                                .small()
                                .color(Color32::from_rgb(220, 180, 110)),
                            );
                        }
                    }
                    ui.add_space(6.0);

                    // ── Tabs ─────────────────────────────────────────────
                    ui.horizontal(|ui| {
                        ui.add_space(2.0);
                        let basic = Self::tab_button(ui, "◈  BASIC", !self.advanced, TEAL, TEAL_DIM);
                        let advanced =
                            Self::tab_button(ui, "✦  ADVANCED", self.advanced, PURPLE, PURPLE_DIM);
                        if basic && self.advanced {
                            self.enter_basic();
                        } else if advanced && !self.advanced {
                            self.enter_advanced();
                        }
                    });
                    ui.add_space(6.0);

                    // ── Mode banner — makes the two tabs unmistakable ─────
                    egui::Frame::none()
                        .fill(if self.advanced {
                            Color32::from_rgb(44, 30, 64)
                        } else {
                            Color32::from_rgb(20, 52, 46)
                        })
                        .stroke(egui::Stroke::new(1.0, dim))
                        .rounding(6.0)
                        .inner_margin(egui::Margin {
                            left: 10.0,
                            right: 10.0,
                            top: 8.0,
                            bottom: 8.0,
                        })
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new(if self.advanced {
                                    "✦  ADVANCED  —  shader effects, full grade, Pro presets"
                                } else {
                                    "◈  BASIC  —  original look, simple controls, shader OFF"
                                })
                                .strong()
                                .color(accent),
                            );
                            ui.label(
                                RichText::new(if self.advanced {
                                    "Enable ✨ Advanced Shader below to apply it live."
                                } else {
                                    "Switch to ADVANCED for sharpening, clarity, grain and hue."
                                })
                                .small()
                                .color(Color32::GRAY),
                            );
                        });
                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(6.0);

                    let (mut choose_game, mut launch_game, mut start, mut stop) =
                        (false, false, false, false);
                    let mut video_toggle: Option<bool> = None;
                    let mut shader_toggle: Option<bool> = None;
                    let mut chosen_preset: Option<EffectProfile> = None;
                    let mut changed = false;

                    {
                        let mut settings = self.settings.lock().unwrap();

                        // ── Game selector ────────────────────────────────
                        ui.group(|ui| {
                            ui.label(RichText::new("GAME").strong());
                            let selected = settings
                                .games
                                .first()
                                .and_then(|g| g.executable_path.as_deref())
                                .unwrap_or("No game selected");
                            ui.add(egui::Label::new(RichText::new(selected).small()).wrap());
                            ui.horizontal(|ui| {
                                if ui.button("📂 Choose EXE").clicked() {
                                    choose_game = true;
                                }
                                if ui.button(RichText::new("▶ PLAY").strong()).clicked() {
                                    launch_game = true;
                                }
                            });
                        });
                        ui.add_space(8.0);

                        // ── Effects / toggles ────────────────────────────
                        ui.group(|ui| {
                            ui.label(RichText::new("EFFECTS").strong());
                            ui.horizontal(|ui| {
                                if ui
                                    .add_enabled(
                                        !settings.enabled,
                                        egui::Button::new("▶ START"),
                                    )
                                    .clicked()
                                {
                                    start = true;
                                }
                                if ui
                                    .add_enabled(
                                        settings.enabled,
                                        egui::Button::new("■ STOP"),
                                    )
                                    .clicked()
                                {
                                    stop = true;
                                }
                                ui.label(if settings.enabled {
                                    RichText::new("● ACTIVE").color(GREEN)
                                } else {
                                    RichText::new("● STOPPED").color(Color32::LIGHT_RED)
                                });
                            });

                            ui.add_space(5.0);
                            let mut screenshot_enabled = settings.screenshot_filter_enabled;
                            if ui
                                .checkbox(
                                    &mut screenshot_enabled,
                                    RichText::new("📸 Filtered Screenshots (Ctrl + Alt + F12)")
                                        .color(accent),
                                )
                                .changed()
                            {
                                settings.screenshot_filter_enabled = screenshot_enabled;
                                settings.save();
                            }
                            ui.label(
                                RichText::new(
                                    "Saves a PNG with the active Aether colors applied.             Pictures/Aether Filter",
                                )
                                .small()
                                .color(Color32::GRAY),
                            );

                            let gpu = self.gpu.lock().unwrap();

                            // Shader toggle — Advanced tab only.
                            if self.advanced {
                                if gpu.has_shader_layer() {
                                    ui.add_space(4.0);
                                    if !settings.shader_enhance {
                                        // Big, obvious call-to-action in Pro mode.
                                        if ui
                                            .add(
                                                egui::Button::new(
                                                    RichText::new("✨  ENABLE ADVANCED SHADER")
                                                        .strong()
                                                        .color(PURPLE),
                                                )
                                                .fill(PURPLE_DIM)
                                                .min_size(egui::vec2(260.0, 34.0)),
                                            )
                                            .clicked()
                                        {
                                            shader_toggle = Some(true);
                                        }
                                        ui.label(
                                            RichText::new("Sharpness / Clarity / Grain become live on the whole desktop.")
                                                .small()
                                                .color(Color32::GRAY),
                                        );
                                    }
                                    ui.horizontal(|ui| {
                                        let mut se = settings.shader_enhance;
                                        if ui
                                            .checkbox(
                                                &mut se,
                                                RichText::new(
                                                    "✨ Advanced Shader (Sharp / Clarity / Grain)",
                                                )
                                                .color(Color32::from_rgb(200, 170, 255)),
                                            )
                                            .changed()
                                        {
                                            shader_toggle = Some(se);
                                        }
                                    });
                                    ui.label(
                                        RichText::new(
                                            "Real D3D11 post-processing. Takes over the grade. \
                                             Hides itself while this window is on top.",
                                        )
                                        .small()
                                        .color(Color32::GRAY),
                                    );
                                } else {
                                    ui.label(
                                        RichText::new(
                                            "✨ Advanced Shader — unavailable (D3D11 capture not supported)",
                                        )
                                        .small()
                                        .color(Color32::DARK_GRAY),
                                    );
                                }
                            }

                            // Video enhance — available in both tabs (as in 1.3).
                            if gpu.has_video_layer() {
                                ui.add_space(4.0);
                                ui.horizontal(|ui| {
                                    let mut ve = settings.video_enhance;
                                    if ui
                                        .checkbox(
                                            &mut ve,
                                            RichText::new("🎬 Video Enhance (D3D11)")
                                                .color(Color32::from_rgb(180, 230, 255)),
                                        )
                                        .changed()
                                    {
                                        video_toggle = Some(ve);
                                    }
                                });
                            }
                        });
                        ui.add_space(8.0);

                        // ── Presets + sliders ────────────────────────────
                        // Balanced range — precise, easy to fine-tune.
                        let max_vib = 300;
                        let AppSettings { desktop, games, .. } = &mut *settings;
                        let profile = if let Some(game) = games.first_mut() {
                            &mut game.profile
                        } else {
                            desktop
                        };

                        ui.group(|ui| {
                            ui.label(RichText::new("LOOK PRESETS").strong());
                            ui.horizontal_wrapped(|ui| {
                                if self.advanced {
                                    if ui.button("⭐ SWEET SPOT").clicked() {
                                        chosen_preset = Some(EffectProfile::sweet_spot());
                                    }
                                    if ui.button("✦ AETHER BOOST").clicked() {
                                        chosen_preset = Some(EffectProfile::competitive());
                                    }
                                    if ui.button("⚡ AETHER ULTRA").clicked() {
                                        chosen_preset = Some(EffectProfile::next_gen());
                                    }
                                    if ui.button("🎬 CINEMATIC").clicked() {
                                        chosen_preset = Some(EffectProfile::cinematic());
                                    }
                                    if ui.button("🌃 NEON NIGHTS").clicked() {
                                        chosen_preset = Some(EffectProfile::neon());
                                    }
                                    if ui.button("🌿 NATURAL").clicked() {
                                        chosen_preset = Some(EffectProfile::natural());
                                    }
                                } else {
                                    if ui.button("✦ AETHER BOOST").clicked() {
                                        chosen_preset = Some(EffectProfile::legacy_boost());
                                    }
                                    if ui.button("⚡ AETHER ULTRA").clicked() {
                                        chosen_preset = Some(EffectProfile::legacy_ultra());
                                    }
                                    if ui.button("🎬 CINEMATIC").clicked() {
                                        chosen_preset = Some(EffectProfile::legacy_cinematic());
                                    }
                                }
                                if ui.button("↺ RESET").clicked() {
                                    chosen_preset = Some(EffectProfile::neutral());
                                }
                            });
                            ui.add_space(6.0);

                            ui.label(RichText::new("FINE TUNING").strong());
                            changed |= slider_row(
                                ui, "Color intensity", &mut profile.vibrance, 0..=max_vib, "%",
                            );
                            changed |= slider_row(
                                ui, "Extra color", &mut profile.chroma_boost, 0..=80, "%",
                            );
                            changed |= slider_row(
                                ui, "Contrast", &mut profile.contrast, 50..=160, "%",
                            );
                            changed |= slider_row(
                                ui, "Shadows", &mut profile.black_lift, 0..=40, "",
                            );
                            changed |= slider_row(
                                ui, "Brightness", &mut profile.brightness, -30..=30, "",
                            );
                            changed |= slider_row(
                                ui, "Gamma", &mut profile.gamma, 70..=140, "%",
                            );
                            changed |= slider_row(
                                ui, "Color warmth", &mut profile.temperature, 2700..=10000, " K",
                            );

                            if self.advanced {
                                ui.add_space(4.0);
                                ui.label(RichText::new("ADVANCED").strong());
                                changed |= slider_row(
                                    ui, "Sharpening", &mut profile.sharpening, 0..=100, "%",
                                );
                                changed |= slider_row(
                                    ui, "Clarity", &mut profile.clarity, 0..=100, "%",
                                );
                                changed |= slider_row(
                                    ui, "Highlight softness", &mut profile.highlight_roll, 0..=60, "%",
                                );
                                changed |= slider_row(
                                    ui, "Vignette", &mut profile.vignette, 0..=100, "%",
                                );
                                changed |= slider_row(
                                    ui, "Film grain", &mut profile.grain, 0..=100, "%",
                                );
                                changed |= slider_row(
                                    ui, "Hue shift", &mut profile.hue_shift, -180..=180, "°",
                                );
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(
                                        "Enable Advanced Shader to see these on the live desktop. \
                                         Otherwise they are baked into filtered screenshots only.",
                                    )
                                    .small()
                                    .color(Color32::GRAY),
                                );
                            }
                        });

                        if let Some(preset) = chosen_preset {
                            *profile = preset;
                            changed = true;
                        }
                        if changed {
                            profile.sanitize();
                            settings.save();
                        }
                        if start {
                            settings.enabled = true;
                            settings.save();
                        }
                        if stop {
                            settings.enabled = false;
                            settings.save();
                        }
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
                    } // end settings lock

                    // Apply overlay toggles outside the settings lock.
                    if let Some(ve) = video_toggle {
                        self.gpu.lock().unwrap().set_video_enabled(ve);
                    }
                    if let Some(se) = shader_toggle {
                        self.gpu.lock().unwrap().set_shader_enabled(se);
                    }

                    // ── File picker ───────────────────────────────────────
                    if choose_game {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Windows executable", &["exe"])
                            .pick_file()
                        {
                            let process = path
                                .file_name()
                                .and_then(|n| n.to_str())
                                .unwrap_or("game.exe")
                                .to_string();
                            let mut settings = self.settings.lock().unwrap();
                            if let Some(game) = settings.games.first_mut() {
                                game.process = process;
                                game.executable_path =
                                    Some(path.to_string_lossy().into_owned());
                                game.enabled = true;
                            } else {
                                settings.games.push(GameEntry {
                                    process,
                                    executable_path: Some(path.to_string_lossy().into_owned()),
                                    enabled: true,
                                    profile: EffectProfile::legacy_boost(),
                                });
                            }
                            settings.save();
                            self.status = "Game selected successfully".into();
                        }
                    }

                    // ── Game launch ───────────────────────────────────────
                    if launch_game {
                        let path = self
                            .settings
                            .lock()
                            .unwrap()
                            .games
                            .first()
                            .and_then(|g| g.executable_path.clone());
                        if let Some(path) = path {
                            let exe = Path::new(&path);
                            self.status = match Command::new(exe)
                                .current_dir(exe.parent().unwrap_or(Path::new(".")))
                                .spawn()
                            {
                                Ok(_) => "Game launched".into(),
                                Err(e) => format!("Could not launch game: {e}"),
                            };
                        } else {
                            self.status = "Choose a game EXE first".into();
                        }
                    }

                    if !self.status.is_empty() {
                        ui.add_space(8.0);
                        ui.label(RichText::new(&self.status).color(Color32::from_rgb(150, 205, 255)));
                    }
                });
        });
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.settings.lock().unwrap().save();
        self.gpu.lock().unwrap().reset();
    }
}

fn slider_row(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut i32,
    range: std::ops::RangeInclusive<i32>,
    suffix: &str,
) -> bool {
    ui.horizontal(|ui| {
        ui.set_min_width(300.0);
        ui.label(format!("{label}:"));
        ui.add(Slider::new(value, range).suffix(suffix)).changed()
    })
    .inner
}
