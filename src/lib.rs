pub mod app;
pub mod exercise_db;
pub mod figures;
pub mod i18n;
pub mod images;
pub mod live;
pub mod models;
pub mod pose;
pub mod search;
pub mod tts;
pub mod motion;
pub mod storage;
#[cfg(target_os = "android")]
mod sys;
pub mod theme;
pub mod voice;

#[cfg(target_os = "android")]
static WAKE: std::sync::OnceLock<winit::event_loop::EventLoopProxy<()>> = std::sync::OnceLock::new();

/// Asks for a new frame; may be called from any thread.
pub fn wake() {
    #[cfg(target_os = "android")]
    if let Some(p) = WAKE.get() {
        let _ = p.send_event(());
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
pub fn android_main(android_app: winit::platform::android::activity::AndroidApp) {
    use std::time::Instant;

    use min_engine::font::FontRegistry;
    use min_engine::font_anbu::register_anbu_weights;
    use min_engine::input::{InputEvent, InteractionEngine};
    use min_engine::render::{Frame, RasterRenderer};
    use min_engine::render_soft::SoftRenderer;
    use min_engine::scene::Scene;
    use ndk::native_window::NativeWindow;
    use winit::application::ApplicationHandler;
    use winit::event::{Touch, TouchPhase, WindowEvent};
    use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
    use winit::platform::android::EventLoopBuilderExtAndroid;
    use winit::window::{Window, WindowId};

    struct Runner {
        android_app: winit::platform::android::activity::AndroidApp,
        window: Option<Window>,
        repp: app::ReppApp,
        scene: Scene,
        input: InteractionEngine,
        registry: FontRegistry,
        renderer: SoftRenderer,
        xrgb_buf: Vec<u32>,
        last_frame: Instant,
        touch_start: Option<(f32, f32)>,
        last_touch: Option<(f32, f32)>,
        last_touch_time: Instant,
        dragging: bool,
        turning: bool,
        scale: f32,
        animating: bool,
        /// When Android's camera question was shown.
        asked: Option<Instant>,
        focused: bool,
        awake: bool,
        last_dark_mode: Option<bool>,
    }

    impl Runner {
        /// Starts and stops the camera with the live card, asking for permission the first time.
        fn camera(&mut self) {
            let want = self.repp.cam_wanted;
            if want != self.awake {
                self.awake = want;
                // not `set_window_flags`: inside an event that waits for itself forever
                sys::keep_screen_on(&self.android_app, want);
            }
            if !want {
                self.asked = None;
                self.repp.live.stop();
                return;
            }
            if self.repp.take_camera_retry() {
                self.asked = None;
            }
            if self.repp.live.running() || self.repp.live.state() == live::CamState::Missing {
                return;
            }
            if sys::camera_allowed(&self.android_app) {
                self.repp.start_camera();
                return;
            }
            match self.asked {
                None => {
                    self.asked = Some(Instant::now());
                    sys::ask_camera(&self.android_app);
                }
                // the question is gone and the answer was no
                Some(t) if self.focused && t.elapsed().as_secs_f32() > 1.2 => self.repp.camera_refused(),
                _ => {}
            }
        }

        fn render(&mut self) -> bool {
            let now = Instant::now();
            let dt = (now - self.last_frame).as_secs_f32().max(0.001);
            self.last_frame = now;

            if std::mem::take(&mut self.repp.pending_open_settings) {
                sys::open_settings(&self.android_app);
            }
            self.camera();

            let moving = self.repp.tick(dt, &self.input);
            let cur_dark = self.repp.data.dark_mode;
            if self.last_dark_mode != Some(cur_dark) {
                self.last_dark_mode = Some(cur_dark);
                sys::status_bar(&self.android_app, !cur_dark);
            }

            if let Some(ms) = self.repp.take_pending_haptic() {
                sys::vibrate(&self.android_app, ms as i32);
            }

            let Some(nw) = self.android_app.native_window() else {
                return moving;
            };
            let (phys_w, phys_h) = if let Some(ref win) = self.window {
                let sz = win.inner_size();
                if sz.width > 0 && sz.height > 0 {
                    (sz.width as usize, sz.height as usize)
                } else {
                    (nw.width().max(1) as usize, nw.height().max(1) as usize)
                }
            } else {
                (nw.width().max(1) as usize, nw.height().max(1) as usize)
            };

            let scale = (phys_w as f32 / 412.0).max(1.0);
            self.scale = scale;
            let log_w = ((phys_w as f32 / scale).round() as usize).max(320);
            let log_h = ((phys_h as f32 / scale).round() as usize).max(480);

            let render_dpr = scale.clamp(1.0, 2.0);
            let ren_w = ((log_w as f32 * render_dpr).round() as usize).max(log_w);
            let ren_h = ((log_h as f32 * render_dpr).round() as usize).max(log_h);

            if self.xrgb_buf.len() != ren_w * ren_h {
                self.xrgb_buf.resize(ren_w * ren_h, 0);
            }

            self.scene.clear();
            self.repp
                .build_scene(&mut self.scene, log_w as f32, log_h as f32, &self.input);

            let (items, hits) = self.scene.compile_scaled(render_dpr);
            self.input.update_targets(hits);
            let frame = Frame {
                items: &items,
                width: ren_w,
                height: ren_h,
            };
            self.renderer
                .render_rgb(&frame, &self.registry, &mut self.xrgb_buf);

            if let Some(on) = self.repp.take_keyboard() {
                if on {
                    self.android_app.show_soft_input(true);
                } else {
                    self.android_app.hide_soft_input(false);
                }
            }

            blit_to_native_window(&nw, &self.xrgb_buf, ren_w, ren_h);
            moving
        }
    }

    fn blit_to_native_window(
        nw: &NativeWindow,
        xrgb: &[u32],
        log_w: usize,
        log_h: usize,
    ) {
        unsafe {
            let nw_ptr = nw.ptr().as_ptr();
            ndk_sys::ANativeWindow_setBuffersGeometry(nw_ptr, log_w as i32, log_h as i32, 1);
            let mut buf: ndk_sys::ANativeWindow_Buffer = std::mem::zeroed();
            if ndk_sys::ANativeWindow_lock(nw_ptr, &mut buf, std::ptr::null_mut()) != 0 {
                return;
            }
            if !buf.bits.is_null() && buf.width > 0 && buf.height > 0 {
                let dst_w = buf.width as usize;
                let dst_h = buf.height as usize;
                let stride = buf.stride.max(buf.width) as usize;
                let dst = std::slice::from_raw_parts_mut(buf.bits as *mut u32, stride * dst_h);

                let sx_map: Vec<usize> = (0..dst_w).map(|x| (x * log_w) / dst_w).collect();
                for y in 0..dst_h {
                    let sy = (y * log_h) / dst_h;
                    let src_row = &xrgb[sy * log_w..(sy + 1) * log_w];
                    let dst_row = &mut dst[y * stride..y * stride + dst_w];
                    for (x, &sx) in sx_map.iter().enumerate() {
                        let p = src_row[sx];
                        dst_row[x] = 0xFF00_0000
                            | ((p & 0xFF) << 16)
                            | (p & 0x0000_FF00)
                            | ((p >> 16) & 0xFF);
                    }
                }
            }
            ndk_sys::ANativeWindow_unlockAndPost(nw_ptr);
        }
    }

    impl ApplicationHandler<()> for Runner {
        fn resumed(&mut self, event_loop: &ActiveEventLoop) {
            if self.window.is_none() {
                let attrs = Window::default_attributes().with_title("Repp");
                if let Ok(win) = event_loop.create_window(attrs) {
                    win.request_redraw();
                    self.window = Some(win);
                }
            }
            self.animating = true;
            event_loop.set_control_flow(ControlFlow::Poll);
        }

        fn suspended(&mut self, _: &ActiveEventLoop) {
            self.repp.live.stop();
        }

        fn user_event(&mut self, event_loop: &ActiveEventLoop, _event: ()) {
            self.animating = true;
            event_loop.set_control_flow(ControlFlow::Poll);
            if let Some(ref win) = self.window {
                win.request_redraw();
            }
        }

        fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
            if self.animating {
                if let Some(ref win) = self.window {
                    win.request_redraw();
                }
            } else {
                event_loop.set_control_flow(ControlFlow::Wait);
            }
        }

        fn window_event(
            &mut self,
            event_loop: &ActiveEventLoop,
            _id: WindowId,
            event: WindowEvent,
        ) {
            match event {
                WindowEvent::CloseRequested => event_loop.exit(),
                WindowEvent::Focused(f) => {
                    self.focused = f;
                    self.last_dark_mode = None;
                    self.animating = true;
                    event_loop.set_control_flow(ControlFlow::Poll);
                }
                WindowEvent::KeyboardInput { event, .. } => {
                    use winit::event::ElementState::{Pressed, Released};
                    use winit::keyboard::{Key, NamedKey};
                    match (&event.logical_key, event.state) {
                        (Key::Named(NamedKey::BrowserBack | NamedKey::GoBack), Released) => {
                            if self.repp.can_go_back() {
                                self.repp.handle_back();
                            } else {
                                sys::leave(&self.android_app);
                            }
                        }
                        (Key::Named(NamedKey::Backspace), Pressed) => self.repp.type_back(),
                        (Key::Named(NamedKey::Enter), Pressed) => self.repp.type_done(),
                        (_, Pressed) => {
                            if let Some(t) = &event.text {
                                self.repp.type_text(t);
                            }
                        }
                        _ => {}
                    }
                    self.animating = true;
                    event_loop.set_control_flow(ControlFlow::Poll);
                }
                WindowEvent::RedrawRequested => {
                    self.animating = self.render();
                    if self.animating {
                        event_loop.set_control_flow(ControlFlow::Poll);
                    } else {
                        event_loop.set_control_flow(ControlFlow::Wait);
                    }
                }
                WindowEvent::Touch(Touch { phase, location, .. }) => {
                    let x = location.x as f32 / self.scale;
                    let y = location.y as f32 / self.scale;
                    let now = Instant::now();
                    match phase {
                        TouchPhase::Started => {
                            self.touch_start = Some((x, y));
                            self.last_touch = Some((x, y));
                            self.last_touch_time = now;
                            self.dragging = false;
                            self.turning = false;
                            self.repp.scroll_velocity = 0.0;
                            if let Some(act) = self.input.dispatch(InputEvent::PointerDown { x, y }) {
                                let mut redraw = false;
                                self.repp.handle_action(act, &self.input, &mut redraw);
                            }
                            self.repp.grab(self.input.captured, y);
                        }
                        TouchPhase::Moved => {
                            let mut just_started_drag = false;
                            if let Some((sx, sy)) = self.touch_start {
                                if !self.dragging && (x - sx).hypot(y - sy) > 18.0 {
                                    self.dragging = true;
                                    let on = self.input.captured;
                                    self.turning = on.is_some()
                                        && self.repp.grabbed().is_none()
                                        && (on == self.repp.viewer_tag || on == self.repp.pager_tag)
                                        && (x - sx).abs() > (y - sy).abs() * 0.8;
                                    just_started_drag = true;
                                    if self.turning {
                                        self.repp.drag_card(x - sx, y - sy);
                                    }
                                    let _ = self.input.dispatch(InputEvent::PointerUp { x: -100.0, y: -100.0 });
                                }
                            }
                            if !just_started_drag {
                                if let Some((lx, ly)) = self.last_touch {
                                    if self.repp.grabbed().is_some() {
                                        if self.dragging {
                                            let dt = (now - self.last_touch_time).as_secs_f32().clamp(0.006, 0.08);
                                            self.repp.pull(y - ly, y, dt);
                                        }
                                    } else if self.turning {
                                        self.repp.drag_card(x - lx, y - ly);
                                    } else if self.dragging && !self.repp.has_blocking_overlay() {
                                        let dy = y - ly;
                                        let dt = (now - self.last_touch_time).as_secs_f32().clamp(0.006, 0.08);
                                        self.repp.scroll_by(dy);
                                        let inst = (dy / dt).clamp(-2200.0, 2200.0);
                                        self.repp.scroll_velocity =
                                            self.repp.scroll_velocity * 0.58 + inst * 0.42;
                                    }
                                }
                            }
                            self.last_touch = Some((x, y));
                            self.last_touch_time = now;
                            if !self.dragging {
                                if let Some(act) = self.input.dispatch(InputEvent::PointerMove { x, y }) {
                                    let mut redraw = false;
                                    self.repp.handle_action(act, &self.input, &mut redraw);
                                }
                            }
                        }
                        TouchPhase::Ended | TouchPhase::Cancelled => {
                            self.repp.let_go((now - self.last_touch_time).as_secs_f32() > 0.065);
                            if let (true, Some((lx, ly))) = (self.turning, self.last_touch) {
                                self.repp.drag_card(x - lx, y - ly);
                                self.repp.drag_card_end(self.touch_start.map_or(0.0, |s| x - s.0));
                                self.turning = false;
                            }
                            if (now - self.last_touch_time).as_secs_f32() > 0.065 {
                                self.repp.scroll_velocity = 0.0;
                            }
                            if self.dragging && self.repp.show_onboarding {
                                if let Some((sx, _sy)) = self.touch_start {
                                    let dx = x - sx;
                                    if dx < -48.0 {
                                        self.repp.apply_action(app::AppAction::OnboardingNext);
                                    } else if dx > 48.0 {
                                        self.repp.apply_action(app::AppAction::OnboardingPrev);
                                    }
                                }
                            } else if !self.dragging {
                                if let Some(act) = self.input.dispatch(InputEvent::PointerUp { x, y }) {
                                    let mut redraw = false;
                                    self.repp.handle_action(act, &self.input, &mut redraw);
                                }
                            }
                            self.touch_start = None;
                            self.last_touch = None;
                            self.dragging = false;
                        }
                    }
                    self.animating = true;
                    event_loop.set_control_flow(ControlFlow::Poll);
                    if let Some(ref win) = self.window {
                        win.request_redraw();
                    }
                }
                _ => {}
            }
        }
    }

    let data_dir = android_app.internal_data_path();
    let loader = Box::new(images::AndroidAssetLoader {
        app: android_app.clone(),
    });
    let mut registry = FontRegistry::new();
    let _ = register_anbu_weights(&mut registry);
    let mut runner = Runner {
        repp: app::ReppApp::new(data_dir.as_deref(), loader),
        android_app: android_app.clone(),
        window: None,
        scene: Scene::new(),
        // small controls can be hit a little beside their edge
        input: {
            let mut i = InteractionEngine::default();
            i.touch_slop = 10.0;
            i
        },
        registry,
        renderer: SoftRenderer::new(),
        xrgb_buf: Vec::new(),
        last_frame: Instant::now(),
        touch_start: None,
        last_touch: None,
        last_touch_time: Instant::now(),
        dragging: false,
        turning: false,
        scale: 2.5,
        animating: true,
        asked: None,
        focused: true,
        awake: false,
        last_dark_mode: None,
    };

    let event_loop = EventLoop::<()>::with_user_event()
        .with_android_app(android_app)
        .build()
        .expect("Failed to build Android event loop");
    let _ = WAKE.set(event_loop.create_proxy());
    event_loop.set_control_flow(ControlFlow::Poll);
    let _ = event_loop.run_app(&mut runner);
}
