use super::amd::AmdController;
use super::controller::VibranceController;
use super::intel::IntelController;
use super::nvidia::NvidiaController;
use super::shader::ShaderColorLayer;
use super::software::SoftwareColorLayer;
use super::video::VideoColorLayer;
use crate::effects::EffectProfile;
use log::info;

pub struct GpuManager {
    controllers: Vec<Box<dyn VibranceController>>,
    software: SoftwareColorLayer,
    video: VideoColorLayer,
    shader: ShaderColorLayer,
    remove_limits: bool,
    video_enabled: bool,
    shader_enabled: bool,
    last_profile: Option<EffectProfile>,
}

impl GpuManager {
    pub fn new() -> Self {
        let mut controllers: Vec<Box<dyn VibranceController>> = Vec::new();

        match IntelController::try_create() {
            Ok(Some(intel)) => {
                info!("Intel: {}", intel.adapter_name());
                controllers.push(Box::new(intel));
            }
            Ok(None) => {}
            Err(e) => log::warn!("Intel: {e}"),
        }

        info!("Checking NVIDIA NVAPI vibrance path…");
        match NvidiaController::try_create() {
            Ok(Some(nv)) => {
                info!("NVIDIA: {}", nv.adapter_name());
                controllers.push(Box::new(nv));
            }
            Ok(None) => {}
            Err(e) => log::warn!("NVIDIA: {e}"),
        }

        info!("Checking AMD native vibrance path…");
        match AmdController::try_create() {
            Ok(Some(amd)) => {
                info!("AMD: {}", amd.adapter_name());
                controllers.push(Box::new(amd));
            }
            Ok(None) => {}
            Err(e) => log::warn!("AMD: {e}"),
        }

        let software = SoftwareColorLayer::new();
        if software.available() {
            info!(
                "Software color layer ready ({})",
                software.path_description()
            );
        } else {
            log::warn!("No software color fallback available; color changes may not be visible");
        }

        let video = VideoColorLayer::new();
        let shader = ShaderColorLayer::new();

        Self {
            controllers,
            software,
            video,
            shader,
            remove_limits: false,
            video_enabled: false,
            shader_enabled: false,
            last_profile: None,
        }
    }

    pub fn has_gpu(&self) -> bool {
        !self.controllers.is_empty()
    }

    pub fn has_video_layer(&self) -> bool {
        self.video.available()
    }

    pub fn has_shader_layer(&self) -> bool {
        self.shader.available()
    }

    pub fn video_enabled(&self) -> bool {
        self.video_enabled
    }

    pub fn shader_enabled(&self) -> bool {
        self.shader_enabled
    }

    /// Video and shader overlays are mutually exclusive (both are topmost).
    pub fn set_video_enabled(&mut self, enabled: bool) {
        if self.video_enabled == enabled {
            return;
        }
        self.video_enabled = enabled;
        if enabled {
            if self.shader_enabled {
                self.shader_enabled = false;
                self.shader.clear();
            }
        } else {
            self.video.clear();
        }
        self.reapply_last();
    }

    /// Enable the full-screen shader path (real sharpening / clarity / grain).
    pub fn set_shader_enabled(&mut self, enabled: bool) {
        if self.shader_enabled == enabled {
            return;
        }
        self.shader_enabled = enabled && self.shader.available();
        if self.shader_enabled {
            if self.video_enabled {
                self.video_enabled = false;
                self.video.clear();
            }
        } else {
            self.shader.clear();
        }
        self.reapply_last();
    }

    fn reapply_last(&mut self) {
        if let Some(profile) = self.last_profile.clone() {
            let p = profile;
            self.apply_profile(&p);
        }
    }

    pub fn description(&self) -> String {
        if self.controllers.is_empty() {
            format!("Software layer ({})", self.software.path_description())
        } else {
            let gpus = self
                .controllers
                .iter()
                .map(|c| c.adapter_name().to_string())
                .collect::<Vec<_>>()
                .join(" + ");
            format!("{gpus} + SW({})", self.software.path_description())
        }
    }

    pub fn max_vibrance(&self) -> i32 {
        if self.controllers.is_empty() {
            return 300; // software + shader/video can go high
        }
        self.controllers
            .iter()
            .map(|c| {
                if self.remove_limits {
                    c.unlimited_max()
                } else {
                    c.max_vibrance()
                }
            })
            .min()
            .unwrap_or(200)
    }

    pub fn can_remove_limits(&self) -> bool {
        self.controllers
            .iter()
            .any(|c| c.unlimited_max() > c.max_vibrance())
    }

    pub fn set_remove_limits(&mut self, value: bool) {
        self.remove_limits = value;
        for c in &mut self.controllers {
            c.set_remove_limits(value);
        }
    }

    /// Apply a full effect profile:
    /// 1. Shader overlay (when enabled) — owns the whole grade, so GDI/Mag
    ///    and native vibrance are neutralised to avoid double application.
    /// 2. Native GPU vibrance + Magnification saturation + GDI tone curve.
    /// 3. D3D11 Video Processor overlay (optional).
    pub fn apply_profile(&mut self, profile: &EffectProfile) {
        self.last_profile = Some(profile.clone());

        if self.shader_enabled && self.shader.available() {
            self.software.clear();
            for c in &mut self.controllers {
                let _ = c.set_vibrance(100);
            }
            self.shader.apply(profile);
            return;
        }

        // ── Native GPU vibrance ────────────────────────────────────────────
        if !self.controllers.is_empty() {
            for c in &mut self.controllers {
                let _ = c.set_vibrance(profile.vibrance);
            }
        }

        // ── Software layer ─────────────────────────────────────────────────
        let mut sw_profile = profile.clone();
        if !self.controllers.is_empty() {
            sw_profile.vibrance = 100; // neutral — driver owns saturation
            sw_profile.chroma_boost = 0;
        }
        self.software.apply(&sw_profile);

        // ── D3D11 Video Processor ──────────────────────────────────────────
        if self.video_enabled && self.video.available() {
            self.video.apply(profile);
        }
    }

    pub fn reset(&mut self) {
        self.software.clear();
        self.video.clear();
        self.shader.clear();
        // Restore native GPU vibrance to neutral
        for c in &mut self.controllers {
            let _ = c.set_vibrance(100);
        }
    }
}
