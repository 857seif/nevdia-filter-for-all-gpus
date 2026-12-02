//! Aether Filter — next-gen visual enhancement for games
//! Vibrance • Sharpness • Contrast • Clarity • Temperature • Gamma

mod effects;
mod engine;
mod gpu;
mod settings;
mod screenshot;
mod ui;

use eframe::egui;
use log::info;
use std::sync::{Arc, Mutex};

use crate::engine::AetherEngine;
use crate::gpu::GpuManager;
use crate::settings::AppSettings;
use crate::ui::AetherApp;

fn main() -> eframe::Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    info!("Aether Filter starting…");

    // One-shot repair: `aether-filter.exe --restore-display` puts the desktop
    // color settings back to the Windows default and exits.
    if std::env::args().any(|a| a == "--restore-display") {
        GpuManager::new().reset();
        info!("Display color settings restored to default.");
        return Ok(());
    }

    let settings = Arc::new(Mutex::new(AppSettings::load()));
    screenshot::start_screenshot_worker(Arc::clone(&settings));
    let gpu = Arc::new(Mutex::new(GpuManager::new()));

    {
        let g = gpu.lock().unwrap();
        if g.has_gpu() {
            info!("GPU path: {}", g.description());
        } else {
            info!("No native GPU vibrance API — software color layer will be used");
        }
    }

    {
        let s = settings.lock().unwrap();
        let mut g = gpu.lock().unwrap();
        // Always start from a clean display state — a previous instance may
        // have been killed before it could restore the gamma ramp.
        g.reset();
        g.set_remove_limits(s.remove_limits);
    }

    let engine = Arc::new(Mutex::new(AetherEngine::new(
        Arc::clone(&settings),
        Arc::clone(&gpu),
    )));

    {
        let eng = Arc::clone(&engine);
        std::thread::spawn(move || {
            eng.lock().unwrap().run_loop();
        });
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([460.0, 640.0])
            .with_min_inner_size([400.0, 520.0])
            .with_title("Aether Filter")
            .with_resizable(true),
        ..Default::default()
    };

    eframe::run_native(
        "Aether Filter",
        options,
        Box::new(move |cc| {
            let mut style = (*cc.egui_ctx.style()).clone();
            style.visuals = egui::Visuals::dark();
            // Slightly purple accent for "Aether" brand
            style.visuals.widgets.active.bg_fill = egui::Color32::from_rgb(90, 70, 160);
            style.visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(70, 55, 130);
            style.visuals.selection.bg_fill = egui::Color32::from_rgb(100, 80, 180);
            cc.egui_ctx.set_style(style);

            Ok(Box::new(AetherApp::new(
                Arc::clone(&settings),
                Arc::clone(&gpu),
                Arc::clone(&engine),
            )))
        }),
    )
}
