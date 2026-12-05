use crate::gpu::DEPTH_FORMAT;

pub use crate::blit::Blit;

/// The image the game draws into. It can be smaller than the window (render scale). When it is
/// smaller, `upscale` holds two window-size images (R75): the upscaler writes them, then the HUD is
/// drawn on the last one and `Blit` shows it. Screenshots read the same image (`out_texture`).
pub struct FrameTarget {
    /// Final 8-bit image (sRGB) at the render size: the post pass or FXAA writes it.
    pub color_texture: wgpu::Texture,
    pub depth_texture: wgpu::Texture,
    /// Linear HDR image the 3D passes draw into (R73). The post pass tonemaps it into `color` (or `ldr`).
    pub scene_texture: wgpu::Texture,
    /// 8-bit image the post pass writes when FXAA is on (R74); FXAA then writes `color`.
    pub ldr_texture: wgpu::Texture,
    /// Quarter-size HDR images for the glow (R74): bright parts, then the blur passes.
    pub bloom_a_texture: wgpu::Texture,
    pub bloom_b_texture: wgpu::Texture,
    pub color: wgpu::TextureView,
    pub scene: wgpu::TextureView,
    pub depth: wgpu::TextureView,
    pub ldr: wgpu::TextureView,
    pub bloom_a: wgpu::TextureView,
    pub bloom_b: wgpu::TextureView,
    /// Window-size images for the upscale (R75); `None` when the frame is already window size.
    pub upscale: Option<UpscaleImages>,
    /// Render size (the 3D frame and `color`).
    pub width: u32,
    pub height: u32,
    /// Window size (the image the HUD and the window see).
    pub out_width: u32,
    pub out_height: u32,
}

/// The two window-size images of the upscale: `easu` (first pass) and `out` (sharpened, drawn on).
pub struct UpscaleImages {
    pub easu_texture: wgpu::Texture,
    pub easu: wgpu::TextureView,
    pub out_texture: wgpu::Texture,
    pub out: wgpu::TextureView,
}

pub const COLOR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
/// Linear HDR format for the 3D passes (R73): values above 1 are kept until the post pass.
pub const SCENE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
/// The glow images are a quarter of the frame size (R74): cheap on the integrated graphics.
pub const BLOOM_DIVISOR: u32 = 4;

/// True when the frame must be upscaled to reach the window size (render size below window size).
pub fn needs_upscale(render: (u32, u32), out: (u32, u32)) -> bool {
    render.0 < out.0 || render.1 < out.1
}

/// One 2D texture (one mip, no multisampling) with the given usages.
fn texture(device: &wgpu::Device, label: &str, size: wgpu::Extent3d, format: wgpu::TextureFormat, usage: wgpu::TextureUsages) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage,
        view_formats: &[],
    })
}

impl FrameTarget {
    /// A target at window size (no upscale).
    pub fn new(device: &wgpu::Device, width: u32, height: u32) -> Self {
        Self::new_scaled(device, width, height, width, height)
    }

    /// A target drawn at `width` x `height`, shown at `out_width` x `out_height` (R75 upscale).
    pub fn new_scaled(device: &wgpu::Device, width: u32, height: u32, out_width: u32, out_height: u32) -> Self {
        let (width, height) = (width.max(1), height.max(1));
        let (out_width, out_height) = (out_width.max(1), out_height.max(1));
        let size = wgpu::Extent3d { width, height, depth_or_array_layers: 1 };
        let bloom_size = wgpu::Extent3d {
            width: (width / BLOOM_DIVISOR).max(1),
            height: (height / BLOOM_DIVISOR).max(1),
            depth_or_array_layers: 1,
        };
        let sampled = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING;
        let color_texture = texture(
            device,
            "frame color",
            size,
            COLOR_FORMAT,
            sampled | wgpu::TextureUsages::COPY_SRC,
        );
        let depth_texture = texture(
            device,
            "frame depth",
            size,
            DEPTH_FORMAT,
            wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        );
        let scene_texture = texture(device, "frame scene hdr", size, SCENE_FORMAT, sampled);
        let ldr_texture = texture(device, "frame ldr", size, COLOR_FORMAT, sampled);
        let bloom_a_texture = texture(device, "bloom a", bloom_size, SCENE_FORMAT, sampled);
        let bloom_b_texture = texture(device, "bloom b", bloom_size, SCENE_FORMAT, sampled);
        let view = |t: &wgpu::Texture| t.create_view(&Default::default());
        let upscale = needs_upscale((width, height), (out_width, out_height)).then(|| {
            let out_size = wgpu::Extent3d { width: out_width, height: out_height, depth_or_array_layers: 1 };
            let easu_texture = texture(device, "upscale easu image", out_size, COLOR_FORMAT, sampled);
            let out_texture = texture(device, "upscale out image", out_size, COLOR_FORMAT, sampled | wgpu::TextureUsages::COPY_SRC);
            UpscaleImages { easu: view(&easu_texture), easu_texture, out: view(&out_texture), out_texture }
        });
        Self {
            color: view(&color_texture),
            depth: view(&depth_texture),
            scene: view(&scene_texture),
            ldr: view(&ldr_texture),
            bloom_a: view(&bloom_a_texture),
            bloom_b: view(&bloom_b_texture),
            color_texture,
            depth_texture,
            scene_texture,
            ldr_texture,
            bloom_a_texture,
            bloom_b_texture,
            upscale,
            width,
            height,
            out_width,
            out_height,
        }
    }

    pub fn aspect(&self) -> f32 {
        self.width as f32 / self.height as f32
    }

    /// Size of the glow images (quarter of the frame).
    pub fn bloom_size(&self) -> (u32, u32) {
        ((self.width / BLOOM_DIVISOR).max(1), (self.height / BLOOM_DIVISOR).max(1))
    }

    /// Window size of the image the HUD is drawn on and the window shows: (width, height).
    pub fn out_size(&self) -> (u32, u32) {
        (self.out_width, self.out_height)
    }

    /// The image the HUD is drawn on and the blit shows (window size).
    pub fn out_view(&self) -> &wgpu::TextureView {
        match &self.upscale {
            Some(up) => &up.out,
            None => &self.color,
        }
    }

    /// The texture behind `out_view`, for screenshots.
    pub fn out_texture(&self) -> &wgpu::Texture {
        match &self.upscale {
            Some(up) => &up.out_texture,
            None => &self.color_texture,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upscale_only_when_render_is_smaller() {
        assert!(needs_upscale((576, 324), (960, 540)));
        assert!(needs_upscale((960, 400), (960, 540)), "one smaller side is enough");
        assert!(!needs_upscale((960, 540), (960, 540)));
        assert!(!needs_upscale((1920, 1080), (960, 540)));
    }
}
