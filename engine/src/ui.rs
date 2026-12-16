//! egui UI integration on top of wgpu and winit for Rotland.
//! Draws into FrameTarget's color texture so that screenshots and the blit include the UI.

use winit::raw_window_handle::HasDisplayHandle;
use winit::window::Window;

use crate::gpu::Gpu;
use crate::input::ScriptedPointer;
use crate::target::FrameTarget;

/// Owns the egui context, winit event state, and wgpu renderer.
pub struct UiLayer {
    pub ctx: egui::Context,
    pub state: egui_winit::State,
    pub renderer: egui_wgpu::Renderer,
    /// `--fixed-dt` step (scene runs): egui's clock then counts the same steps every run (R71).
    pub fixed_step: Option<f32>,
    ui_frames: u64,
    /// Scripted pointer steps waiting for the next UI pass (see `queue_pointer`).
    pending_pointer: Vec<ScriptedPointer>,
}

impl UiLayer {
    pub fn new(
        device: &wgpu::Device,
        output_color_format: wgpu::TextureFormat,
        window: &Window,
    ) -> Self {
        let ctx = egui::Context::default();
        let viewport_id = ctx.viewport_id();
        let state = egui_winit::State::new(
            ctx.clone(),
            viewport_id,
            window as &dyn HasDisplayHandle,
            Some(window.scale_factor() as f32),
            window.theme(),
            Some(device.limits().max_texture_dimension_2d as usize),
        );
        let renderer = egui_wgpu::Renderer::new(
            device,
            output_color_format,
            egui_wgpu::RendererOptions::default(),
        );
        Self { ctx, state, renderer, fixed_step: None, ui_frames: 0, pending_pointer: Vec::new() }
    }

    /// Queues scripted pointer steps (rotctl `click`) for the next UI pass.
    pub fn queue_pointer(&mut self, steps: Vec<ScriptedPointer>) {
        self.pending_pointer.extend(steps);
    }

    /// Forward a window event from winit into egui.
    pub fn on_window_event(
        &mut self,
        window: &Window,
        event: &winit::event::WindowEvent,
    ) -> egui_winit::EventResponse {
        self.state.on_window_event(window, event)
    }

    /// Run UI building and render shapes into the window-size image (`target.out_view`) if any UI was drawn.
    /// Returns any extra user command buffers to submit to the GPU queue.
    pub fn draw(
        &mut self,
        gpu: &Gpu,
        target: &FrameTarget,
        window: &Window,
        encoder: &mut wgpu::CommandEncoder,
        cursor_grabbed: bool,
        mut build_ui: impl FnMut(&egui::Context),
    ) -> Vec<wgpu::CommandBuffer> {
        let mut raw_input = self.state.take_egui_input(window);
        let pointer = std::mem::take(&mut self.pending_pointer);
        push_scripted_pointer(&mut raw_input, &self.ctx, window.inner_size(), pointer);
        if let Some(step) = self.fixed_step {
            // HUD animations read egui's clock: in scene runs it moves by the fixed step, not the wall clock
            self.ui_frames += 1;
            raw_input.time = Some(self.ui_frames as f64 * f64::from(step));
        }
        // egui 0.37: run_pass (it may call the UI code more than once in a frame for layout passes)
        let mut output = self.ctx.run_pass(raw_input, |ctx| build_ui(ctx));

        // When the game holds the mouse cursor, don't let egui modify cursor visibility or icon
        if !cursor_grabbed {
            self.state.handle_platform_output(window, output.platform_output);
        }

        // Texture uploads (font atlas) must be applied even on frames with no shapes, or later text is blank
        for (id, image_deltas) in &output.textures_delta.set {
            for image_delta in image_deltas {
                self.renderer
                    .update_texture(&gpu.device, &gpu.queue, *id, image_delta);
            }
        }

        // Keep 3D path unchanged when no UI was drawn
        if output.shapes.is_empty() {
            for id in &output.textures_delta.free {
                self.renderer.free_texture(id);
            }
            output.textures_delta.clear();
            return Vec::new();
        }

        let win_size = window.inner_size();
        let (out_w, out_h) = target.out_size();
        let scale = if win_size.width > 0 {
            out_w as f32 / win_size.width as f32
        } else {
            1.0
        };
        let pixels_per_point = output.pixels_per_point * scale;

        let clipped_primitives = self.ctx.tessellate(output.shapes, pixels_per_point);
        let screen_descriptor = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [out_w, out_h],
            pixels_per_point,
        };

        let user_cmd_bufs = self.renderer.update_buffers(
            &gpu.device,
            &gpu.queue,
            encoder,
            &clipped_primitives,
            &screen_descriptor,
        );

        {
            let mut render_pass = encoder
                .begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("egui"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: target.out_view(),
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Load,
                            store: wgpu::StoreOp::Store,
                        },
                        depth_slice: None,
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                    multiview_mask: None,
                })
                .forget_lifetime();

            self.renderer
                .render(&mut render_pass, &clipped_primitives, &screen_descriptor);
        }

        for id in &output.textures_delta.free {
            self.renderer.free_texture(id);
        }
        // Handled above; clear so epaint's drop check doesn't fire
        output.textures_delta.clear();

        user_cmd_bufs
    }
}

/// Turns scripted pointer steps (1920x1080 pixels) into egui events for this window and scale.
fn push_scripted_pointer(
    raw: &mut egui::RawInput,
    ctx: &egui::Context,
    size: winit::dpi::PhysicalSize<u32>,
    steps: Vec<ScriptedPointer>,
) {
    let ppp = ctx.pixels_per_point().max(0.01);
    let to_pos = |x: f32, y: f32| {
        egui::pos2(x * size.width as f32 / 1920.0 / ppp, y * size.height as f32 / 1080.0 / ppp)
    };
    for step in steps {
        match step {
            ScriptedPointer::Move { x, y } => raw.events.push(egui::Event::PointerMoved(to_pos(x, y))),
            ScriptedPointer::Button { x, y, button, down } => {
                let button = match button {
                    winit::event::MouseButton::Left => egui::PointerButton::Primary,
                    winit::event::MouseButton::Right => egui::PointerButton::Secondary,
                    winit::event::MouseButton::Middle => egui::PointerButton::Middle,
                    _ => continue,
                };
                let pos = to_pos(x, y);
                raw.events.push(egui::Event::PointerMoved(pos));
                raw.events.push(egui::Event::PointerButton {
                    pos,
                    button,
                    pressed: down,
                    modifiers: egui::Modifiers::NONE,
                });
            }
        }
    }
}
