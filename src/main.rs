mod effects;
mod engine;
mod gpu;
mod hotkeys;
mod presets;
mod settings;
mod screenshot;
mod ui;

use eframe::egui;
use log::info;
use std::sync::{Arc, Mutex};

use crate::engine::FilterEngine;
use crate::gpu::GpuManager;
use crate::settings::AppSettings;
use crate::ui::FilterApp;

fn main() -> eframe::Result<()> {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    info!("Game Filter v1 starting…");

    if std::env::args().any(|a| a == "--restore-display") {
        GpuManager::new().reset();
        info!("Display color settings restored to default.");
        return Ok(());
    }

    let settings = Arc::new(Mutex::new(AppSettings::load()));
    screenshot::start_screenshot_worker(Arc::clone(&settings));
    hotkeys::start(Arc::clone(&settings));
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

        g.reset();
        g.set_remove_limits(s.remove_limits);
    }

    let engine = Arc::new(Mutex::new(FilterEngine::new(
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
            .with_inner_size([940.0, 700.0])
            .with_min_inner_size([820.0, 560.0])
            .with_title("Game Filter")
            .with_icon(egui::IconData {
                rgba: include_bytes!("../assets/icon64.rgba").to_vec(),
                width: 64,
                height: 64,
            })
            .with_resizable(true),
        ..Default::default()
    };

    eframe::run_native(
        "Game Filter",
        options,
        Box::new(move |cc| {
            ui::apply_theme(&cc.egui_ctx);

            Ok(Box::new(FilterApp::new(
                Arc::clone(&settings),
                Arc::clone(&gpu),
                Arc::clone(&engine),
            )))
        }),
    )
}
