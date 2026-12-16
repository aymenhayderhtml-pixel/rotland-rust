use super::*;

impl<G: Game> App<G> {
    pub(super) fn frame(&mut self, event_loop: &ActiveEventLoop) {
        if self.gpu.is_none() || self.window.is_none() {
            return;
        }
        let (wall_dt, fps_ready) = self.timer.tick();
        // --fixed-dt (scene runs) replaces the wall clock so the same run gives the same picture
        let dt = self.args.fixed_dt.unwrap_or(wall_dt);
        self.frame += 1;
        crate::timing::start_frame();
        let elapsed = self.started.elapsed().as_secs_f32();
        self.record_frame_stats(wall_dt, fps_ready, elapsed);

        let f12 = self.input.pressed(KeyCode::F12);
        self.run_game_update(dt);
        self.sync_cursor_grab();
        self.apply_display_settings();

        if !self.render_present(wall_dt) {
            return;
        }

        let shot = self.take_screenshot(f12);
        if self.save_screenshot(shot, event_loop) {
            return;
        }

        self.check_quit(event_loop, elapsed);
    }

    /// Records the frame time, FPS and window title.
    fn record_frame_stats(&mut self, wall_dt: f32, fps_ready: bool, elapsed: f32) {
        if elapsed >= self.args.warmup {
            self.stats.push(wall_dt as f64 * 1000.0);
        }
        if fps_ready {
            crate::timing::set_fps(self.timer.fps);
        }
        if fps_ready
            && let Some(window) = self.window.as_ref() {
                window.set_title(&format!("{} - {:.0} FPS", self.title, self.timer.fps));
            }
    }

    /// Runs script input and the game update for this frame.
    fn run_game_update(&mut self, dt: f32) {
        let t_upd = Instant::now();
        self.game.script_input(&mut self.input, dt);
        self.game.update(&self.input, dt);
        crate::timing::record_phase("game update (all)", t_upd.elapsed().as_secs_f64() * 1000.0);
        self.input.end_frame();
    }

    /// Applies the game's cursor grab request to the window.
    fn sync_cursor_grab(&mut self) {
        if let Some(grab) = self.game.cursor_grab()
            && self.last_cursor_grab != Some(grab)
        {
            self.last_cursor_grab = Some(grab);
            if let Some(window) = self.window.as_ref() {
                Self::apply_cursor_grab(window, grab);
            }
        }
    }

    /// Applies dynamic display setting requests (render scale, vsync).
    fn apply_display_settings(&mut self) {
        if let Some(change) = check_display_change(
            &self.args,
            self.current_scale,
            self.current_vsync,
            self.game.display(),
        ) {
            if let Some(new_vsync) = change.new_vsync {
                self.current_vsync = new_vsync;
                if let Some(gpu) = self.gpu.as_mut() {
                    gpu.set_vsync(new_vsync);
                }
            }
            if let Some(new_scale) = change.new_scale {
                self.current_scale = new_scale;
                self.rebuild_target();
            }
        }
    }

    /// Acquires the surface, renders the frame, submits it and presents it.
    /// Returns false when the surface could not be acquired.
    fn render_present(&mut self, wall_dt: f32) -> bool {
        let (Some(gpu), Some(window)) = (self.gpu.as_mut(), self.window.as_ref()) else {
            return false;
        };

        let t_acq = Instant::now();
        let acquired = gpu.surface.get_current_texture();
        crate::timing::record_phase("surface acquire", t_acq.elapsed().as_secs_f64() * 1000.0);
        let texture = match acquired {
            wgpu::CurrentSurfaceTexture::Success(t)
            | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                let (w, h) = (gpu.config.width, gpu.config.height);
                gpu.resize(w, h);
                return false;
            }
            _ => return false,
        };
        let (Some(target), Some(blit)) = (self.target.as_ref(), self.blit.as_ref()) else {
            return false;
        };
        let view = texture
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("frame"),
            });
        crate::timing::mark_render_start();
        #[allow(clippy::let_unit_value)] // a unit value unless the gpu-profiler feature is on
        let mark_game = crate::gpu_timing::begin(&mut encoder, "game render");
        self.game.render(gpu, target, &mut encoder);
        crate::gpu_timing::end(&mut encoder, mark_game);
        #[allow(clippy::let_unit_value)] // a unit value unless the gpu-profiler feature is on
        let mark_up = crate::gpu_timing::begin(&mut encoder, "upscale");
        if let Some(up) = self.upscaler.as_ref() {
            up.draw(gpu, target, &mut encoder, self.game.upscale_stops());
        }
        crate::gpu_timing::end(&mut encoder, mark_up);
        let cursor_grabbed = self.last_cursor_grab == Some(true);
        let pointer = self.input.take_scripted_pointer();
        let user_cmd_bufs = if let Some(ui) = self.ui.as_mut() {
            ui.queue_pointer(pointer);
            let t_ui = Instant::now();
            #[allow(clippy::let_unit_value)] // a unit value unless the gpu-profiler feature is on
        let mark_ui = crate::gpu_timing::begin(&mut encoder, "ui egui");
            let cmd_bufs = ui.draw(
                gpu,
                target,
                window,
                &mut encoder,
                cursor_grabbed,
                |ctx| self.game.ui(ctx),
            );
            crate::gpu_timing::end(&mut encoder, mark_ui);
            crate::timing::record_phase("ui/egui", t_ui.elapsed().as_secs_f64() * 1000.0);
            cmd_bufs
        } else {
            Vec::new()
        };
        #[allow(clippy::let_unit_value)] // a unit value unless the gpu-profiler feature is on
        let mark_blit = crate::gpu_timing::begin(&mut encoder, "blit to window");
        blit.draw(&mut encoder, &view);
        crate::gpu_timing::end(&mut encoder, mark_blit);
        crate::gpu_timing::resolve(&mut encoder);
        let t_submit = Instant::now();
        gpu.queue
            .submit(user_cmd_bufs.into_iter().chain(std::iter::once(encoder.finish())));
        crate::gpu_timing::end_frame();
        crate::timing::record_phase("render submit", t_submit.elapsed().as_secs_f64() * 1000.0);
        let t_present = Instant::now();
        window.pre_present_notify();
        gpu.queue.present(texture);
        crate::timing::record_phase("GPU wait/present", t_present.elapsed().as_secs_f64() * 1000.0);
        crate::timing::finish_frame(self.frame, wall_dt as f64 * 1000.0);
        true
    }

    /// Collects the screenshot to take this frame: scripted (--shot or the game asks) and F12.
    fn take_screenshot(&mut self, f12: bool) -> Option<(PathBuf, bool)> {
        let mut shot: Option<(PathBuf, bool)> = self.game.screenshot_request().map(|p| (p, false));
        if self.args.shot.is_some() && self.frame == self.args.shot_frame {
            shot = self.args.shot.clone().map(|p| (p, true));
        }
        if f12 {
            self.f12_count += 1;
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            shot = Some((
                PathBuf::from(format!("shots/shot_{stamp}_{}.png", self.f12_count)),
                false,
            ));
        }
        shot
    }

    /// Saves a screenshot if one was requested. Returns true when the run must quit.
    fn save_screenshot(
        &mut self,
        shot: Option<(PathBuf, bool)>,
        event_loop: &ActiveEventLoop,
    ) -> bool {
        let Some((path, quit_after)) = shot else {
            return false;
        };
        let (Some(gpu), Some(target)) = (self.gpu.as_ref(), self.target.as_ref()) else {
            return false;
        };
        match capture::save_png(&gpu.device, &gpu.queue, target, &path) {
            Ok(()) => {
                self.write_json(&path.with_extension("json"));
                println!("ROTLAND SHOT {}", path.display());
            }
            Err(e) => eprintln!("ROTLAND SHOT FAILED {}: {e}", path.display()),
        }
        if quit_after {
            self.quit(event_loop);
            return true;
        }
        false
    }

    /// Quits at the end of the frame when the game or a run limit asks for it.
    fn check_quit(&mut self, event_loop: &ActiveEventLoop, elapsed: f32) {
        let over_frames = self.args.frames.is_some_and(|n| self.frame >= n);
        let over_time = self.args.seconds.is_some_and(|s| elapsed >= s);
        if self.game.should_quit() || over_frames || over_time {
            self.quit(event_loop);
        }
    }

    pub(super) fn quit(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(path) = self.args.stats.clone() {
            self.write_json(&path);
            println!("ROTLAND STATS {}", path.display());
        }
        let s = self.stats.summary();
        println!(
            "ROTLAND DONE frames={} avgFps={:.1} p95FrameMs={:.2} worst1PercentFps={:.1}",
            self.frame, s.avg_fps, s.p95_frame_ms, s.worst1_percent_fps
        );
        event_loop.exit();
    }

    /// One JSON with everything an AI needs to judge a run: frame times, the setup, and the game's own numbers.
    pub(super) fn write_json(&self, path: &Path) {
        let mut json = serde_json::to_value(self.stats.summary()).unwrap_or_default();
        if let (Some(obj), Some(gpu), Some(target)) = (
            json.as_object_mut(),
            self.gpu.as_ref(),
            self.target.as_ref(),
        ) {
            obj.insert("gpu".into(), gpu.adapter_info.name.clone().into());
            obj.insert(
                "window".into(),
                format!("{}x{}", gpu.config.width, gpu.config.height).into(),
            );
            obj.insert(
                "render".into(),
                format!("{}x{}", target.width, target.height).into(),
            );
            obj.insert(
                "presentMode".into(),
                format!("{:?}", gpu.config.present_mode).into(),
            );
            obj.insert("frame".into(), self.frame.into());
            obj.insert(
                "seconds".into(),
                self.started.elapsed().as_secs_f64().into(),
            );
            obj.insert("args".into(), self.args.all.clone().into());
            obj.insert("gpuPassMs".into(), gpu_pass_json(crate::gpu_timing::snapshot().1));
            // R79: CPU milliseconds per frame for each named phase (the benchmark's split of the cost)
            let cpu: serde_json::Map<String, serde_json::Value> = crate::timing_totals::cumulative_phase_averages_ms()
                .into_iter()
                .map(|(k, v)| (k, serde_json::Value::from(v)))
                .collect();
            obj.insert("cpuPhaseMsAvg".into(), serde_json::Value::Object(cpu));
            obj.insert("game".into(), serde_json::Value::Object(self.game.stats()));
        }
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Err(e) = std::fs::write(
            path,
            serde_json::to_string_pretty(&json).unwrap_or_default(),
        ) {
            eprintln!("could not write {}: {e}", path.display());
        }
    }

    pub(super) fn rebuild_target(&mut self) {
        let Some(gpu) = self.gpu.as_ref() else { return };
        let w = ((gpu.config.width as f32 * self.current_scale).round() as u32).max(1);
        let h = ((gpu.config.height as f32 * self.current_scale).round() as u32).max(1);
        let target = FrameTarget::new_scaled(&gpu.device, w, h, gpu.config.width, gpu.config.height);
        match self.blit.as_mut() {
            Some(blit) => blit.retarget(&gpu.device, &target),
            None => self.blit = Some(Blit::new(gpu, &target)),
        }
        self.target = Some(target);
    }

    pub(super) fn apply_cursor_grab(window: &Window, grab: bool) {
        if grab {
            let _ = window
                .set_cursor_grab(winit::window::CursorGrabMode::Locked)
                .or_else(|_| window.set_cursor_grab(winit::window::CursorGrabMode::Confined));
            window.set_cursor_visible(false);
        } else {
            let _ = window.set_cursor_grab(winit::window::CursorGrabMode::None);
            window.set_cursor_visible(true);
        }
    }
}
