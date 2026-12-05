use std::sync::Arc;
use winit::window::Window;

/// The GPU connection: device, queue and the window's swapchain. The depth buffer lives in FrameTarget.
pub struct Gpu {
    pub surface: wgpu::Surface<'static>,
    pub device: wgpu::Device,
    pub queue: wgpu::Queue,
    pub config: wgpu::SurfaceConfiguration,
    pub adapter_info: wgpu::AdapterInfo,
    pub window: Arc<Window>,
    pub supported_present_modes: Vec<wgpu::PresentMode>,
}

pub const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

impl Gpu {
    /// Vulkan only: the owner's laptop (Intel UHD, Mesa) is the one target.
    pub fn new(window: Arc<Window>, vsync: bool) -> Self {
        let desc = wgpu::InstanceDescriptor {
            backends: wgpu::Backends::VULKAN,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        }
        .with_env();
        let instance = wgpu::Instance::new(desc);
        let surface = instance
            .create_surface(window.clone())
            .expect("could not create the window surface");
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            compatible_surface: Some(&surface),
            force_fallback_adapter: false,
            apply_limit_buckets: false,
        }))
        .expect("no Vulkan GPU found");
        let adapter_info = adapter.get_info();
        // GPU timing (R73) asks for timestamp queries only in builds with the gpu-profiler feature.
        let timing = wgpu::Features::TIMESTAMP_QUERY | wgpu::Features::TIMESTAMP_QUERY_INSIDE_ENCODERS;
        let required_features = if crate::gpu_timing::FEATURE_ON { adapter.features() & timing } else { wgpu::Features::empty() };
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
            label: Some("rotland"),
            required_features,
            required_limits: adapter.limits(),
            ..Default::default()
        }))
        .expect("could not open the GPU");
        crate::gpu_timing::init(&device, &queue);

        let size = window.inner_size();
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .expect("the surface does not work with this GPU");
        let modes = surface.get_capabilities(&adapter).present_modes;
        log::info!("present modes: {modes:?}");
        // Uncapped: Mailbox (no tearing) first, then Immediate. Wayland may offer only Fifo (capped).
        config.present_mode = Self::choose_present_mode(&modes, vsync);
        config.desired_maximum_frame_latency = 1; // new: PERF R30.5
        surface.configure(&device, &config);
        Self {
            surface,
            device,
            queue,
            config,
            adapter_info,
            window,
            supported_present_modes: modes,
        }
    }

    /// Selects the appropriate present mode based on requested vsync state and adapter capabilities.
    pub fn choose_present_mode(modes: &[wgpu::PresentMode], vsync: bool) -> wgpu::PresentMode {
        if vsync {
            wgpu::PresentMode::AutoVsync
        } else if modes.contains(&wgpu::PresentMode::Mailbox) {
            wgpu::PresentMode::Mailbox
        } else if modes.contains(&wgpu::PresentMode::Immediate) {
            wgpu::PresentMode::Immediate
        } else {
            wgpu::PresentMode::AutoNoVsync
        }
    }

    /// Updates the surface present mode for vsync if it changed and reconfigures the surface.
    pub fn set_vsync(&mut self, vsync: bool) {
        let new_mode = Self::choose_present_mode(&self.supported_present_modes, vsync);
        if self.config.present_mode != new_mode {
            self.config.present_mode = new_mode;
            self.surface.configure(&self.device, &self.config);
            log::info!("reconfigured present mode to {:?}", new_mode);
        }
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        if width == 0 || height == 0 {
            return;
        }
        self.config.width = width;
        self.config.height = height;
        self.surface.configure(&self.device, &self.config);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chooses_vsync_mode() {
        let modes = vec![
            wgpu::PresentMode::Fifo,
            wgpu::PresentMode::Mailbox,
            wgpu::PresentMode::Immediate,
        ];
        assert_eq!(
            Gpu::choose_present_mode(&modes, true),
            wgpu::PresentMode::AutoVsync
        );
    }

    #[test]
    fn chooses_mailbox_when_available_and_no_vsync() {
        let modes = vec![
            wgpu::PresentMode::Fifo,
            wgpu::PresentMode::Mailbox,
            wgpu::PresentMode::Immediate,
        ];
        assert_eq!(
            Gpu::choose_present_mode(&modes, false),
            wgpu::PresentMode::Mailbox
        );
    }

    #[test]
    fn chooses_immediate_when_mailbox_unavailable_and_no_vsync() {
        let modes = vec![wgpu::PresentMode::Fifo, wgpu::PresentMode::Immediate];
        assert_eq!(
            Gpu::choose_present_mode(&modes, false),
            wgpu::PresentMode::Immediate
        );
    }

    #[test]
    fn falls_back_to_auto_no_vsync() {
        let modes = vec![wgpu::PresentMode::Fifo];
        assert_eq!(
            Gpu::choose_present_mode(&modes, false),
            wgpu::PresentMode::AutoNoVsync
        );
    }
}
