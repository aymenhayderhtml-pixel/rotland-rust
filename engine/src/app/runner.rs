use super::*;

/// Opens the window and runs the game until it quits, the window is closed, or a command-line limit is hit.
pub fn run<G: Game>(game: G, title: &str, args: EngineArgs) {
    crate::timing::init_spike_recorder(args.spikes.as_deref());
    let event_loop = EventLoop::new().expect("could not start the event loop");
    event_loop.set_control_flow(ControlFlow::Poll);
    let mut app = App {
        game,
        title: title.to_string(),
        current_scale: args.scale,
        current_vsync: args.vsync,
        args,
        window: None,
        gpu: None,
        target: None,
        blit: None,
        upscaler: None,
        input: Input::default(),
        timer: FrameTimer::new(),
        stats: FrameStats::default(),
        frame: 0,
        started: Instant::now(),
        f12_count: 0,
        last_cursor_grab: None,
        ui: None,
    };
    event_loop.run_app(&mut app).expect("event loop failed");
}

impl<G: Game> ApplicationHandler for App<G> {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title(self.title.clone())
            .with_inner_size(winit::dpi::PhysicalSize::new(
                self.args.width,
                self.args.height,
            ));
        let window = Arc::new(
            event_loop
                .create_window(attrs)
                .expect("could not open the window"),
        );
        let gpu = Gpu::new(window.clone(), self.args.vsync);
        log::info!(
            "GPU: {} ({:?}, {})",
            gpu.adapter_info.name,
            gpu.adapter_info.backend,
            gpu.adapter_info.driver_info
        );
        self.game.init(&gpu, &self.args);
        self.ui = Some(crate::ui::UiLayer::new(
            &gpu.device,
            crate::target::COLOR_FORMAT,
            &window,
        ));
        if let Some(ui) = self.ui.as_mut() {
            ui.fixed_step = self.args.fixed_dt;
        }
        self.upscaler = Some(Upscaler::new(&gpu.device));
        self.gpu = Some(gpu);
        self.window = Some(window);
        self.rebuild_target();
        self.started = Instant::now();
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let is_mouse = matches!(
            event,
            WindowEvent::CursorMoved { .. }
                | WindowEvent::MouseInput { .. }
                | WindowEvent::MouseWheel { .. }
                | WindowEvent::CursorEntered { .. }
                | WindowEvent::CursorLeft { .. }
        );
        let cursor_grabbed =
            self.game.cursor_grab() == Some(true) || self.last_cursor_grab == Some(true);

        let mut consumed_by_ui = false;
        if let (Some(ui), Some(window)) = (self.ui.as_mut(), self.window.as_ref())
            && !(cursor_grabbed && is_mouse) {
                let res = ui.on_window_event(window, &event);
                consumed_by_ui = res.consumed;
            }

        match event {
            WindowEvent::CloseRequested => self.quit(event_loop),
            WindowEvent::Resized(size) => {
                if let Some(gpu) = self.gpu.as_mut() {
                    gpu.resize(size.width, size.height);
                }
                self.rebuild_target();
            }
            WindowEvent::KeyboardInput { event, .. } => {
                if !consumed_by_ui
                    && let PhysicalKey::Code(code) = event.physical_key {
                        self.input.key(code, event.state == ElementState::Pressed);
                    }
            }
            WindowEvent::MouseInput { state, button, .. } => {
                if !consumed_by_ui {
                    self.input.button(button, state == ElementState::Pressed);
                }
            }
            WindowEvent::MouseWheel { delta, .. }
                if !consumed_by_ui => {
                    self.input.wheel += match delta {
                        MouseScrollDelta::LineDelta(_, y) => y,
                        MouseScrollDelta::PixelDelta(p) => p.y as f32 / 40.0,
                    };
                }
            _ => {}
        }
    }

    fn device_event(&mut self, _event_loop: &ActiveEventLoop, _id: DeviceId, event: DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta } = event {
            self.input.mouse_delta.0 += delta.0 as f32;
            self.input.mouse_delta.1 += delta.1 as f32;
        }
    }

    /// Frames are drawn here in a loop instead of waiting for the desktop to ask (Wayland asks only
    /// once per screen refresh, which capped every run at 60 FPS).
    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.frame(event_loop);
    }
}

/// Average GPU ms per pass label (R73), empty when GPU timing is off.
pub(super) fn gpu_pass_json(averages: Vec<crate::gpu_timing::PassTime>) -> serde_json::Value {
    let map: serde_json::Map<String, serde_json::Value> =
        averages.into_iter().map(|p| (p.label, serde_json::Value::from(p.ms))).collect();
    serde_json::Value::Object(map)
}
