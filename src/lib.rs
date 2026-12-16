pub mod app;
pub mod exercise_db;
pub mod figures;
pub mod i18n;
pub mod images;
pub mod models;
pub mod motion;
pub mod storage;
pub mod theme;

#[cfg(target_os = "android")]
mod android_bridge {
    use std::ffi::{c_char, c_void, CString};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::OnceLock;

    use winit::event_loop::EventLoopProxy;

    pub static BACK_PRESSED_PENDING: AtomicBool = AtomicBool::new(false);
    pub static CAN_GO_BACK: AtomicBool = AtomicBool::new(false);
    pub static WAKE_PROXY: OnceLock<EventLoopProxy<()>> = OnceLock::new();

    #[no_mangle]
    pub extern "C" fn Java_tech_syndrix_repp_MainActivity_nativeOnBackPressed(
        _env: *mut c_void,
        _cls: *mut c_void,
    ) -> u8 {
        if CAN_GO_BACK.load(Ordering::Acquire) {
            BACK_PRESSED_PENDING.store(true, Ordering::Release);
            if let Some(proxy) = WAKE_PROXY.get() {
                let _ = proxy.send_event(());
            }
            1
        } else {
            0
        }
    }

    #[derive(Clone, PartialEq)]
    pub struct LastMediaState {
        pub visible: bool,
        pub x: i32,
        pub y: i32,
        pub w: i32,
        pub h: i32,
        pub asset: String,
        pub playing: bool,
        pub speed_q: i32,
    }

    pub unsafe fn call_update_native_media(
        vm_ptr: *mut c_void,
        activity_ptr: *mut c_void,
        visible: bool,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        asset_path: &str,
        playing: bool,
        speed: f32,
        corner_radius: f32,
    ) {
        if vm_ptr.is_null() || activity_ptr.is_null() {
            return;
        }
        let vm = vm_ptr as *mut jni_sys::JavaVM;
        let mut env_ptr: *mut c_void = std::ptr::null_mut();
        let attach_fn = (**vm).AttachCurrentThread.unwrap();
        if attach_fn(vm, &mut env_ptr, std::ptr::null_mut()) != 0
            || env_ptr.is_null()
        {
            return;
        }
        let env = env_ptr as *mut jni_sys::JNIEnv;
        let act = activity_ptr as jni_sys::jobject;
        let get_cls = (**env).GetObjectClass.unwrap();
        let cls = get_cls(env, act);
        if cls.is_null() {
            return;
        }
        let name = CString::new("updateNativeMedia").unwrap();
        let sig = CString::new("(ZIIIILjava/lang/String;ZFF)V").unwrap();
        let get_mid = (**env).GetMethodID.unwrap();
        let mid = get_mid(env, cls, name.as_ptr() as *const c_char, sig.as_ptr() as *const c_char);
        if !mid.is_null() {
            let c_asset = CString::new(asset_path).unwrap_or_else(|_| CString::new("").unwrap());
            let new_str = (**env).NewStringUTF.unwrap();
            let j_asset = new_str(env, c_asset.as_ptr() as *const c_char);
            let call_void = (**env).CallVoidMethod.unwrap();
            call_void(
                env,
                act,
                mid,
                if visible { 1u32 } else { 0u32 },
                x,
                y,
                w,
                h,
                j_asset,
                if playing { 1u32 } else { 0u32 },
                speed as f64,
                corner_radius as f64,
            );
            let del_local = (**env).DeleteLocalRef.unwrap();
            if !j_asset.is_null() {
                del_local(env, j_asset as jni_sys::jobject);
            }
        }
        let del_local = (**env).DeleteLocalRef.unwrap();
        del_local(env, cls as jni_sys::jobject);
    }

    #[derive(Clone, PartialEq, Eq)]
    pub struct LastLivePoseState {
        pub visible: bool,
        pub x: i32,
        pub y: i32,
        pub w: i32,
        pub h: i32,
    }

    pub unsafe fn call_update_live_pose(
        vm_ptr: *mut c_void,
        activity_ptr: *mut c_void,
        visible: bool,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        corner_radius: f32,
    ) {
        if vm_ptr.is_null() || activity_ptr.is_null() {
            return;
        }
        let vm = vm_ptr as *mut jni_sys::JavaVM;
        let mut env_ptr: *mut c_void = std::ptr::null_mut();
        let attach_fn = (**vm).AttachCurrentThread.unwrap();
        if attach_fn(vm, &mut env_ptr, std::ptr::null_mut()) != 0 || env_ptr.is_null() {
            return;
        }
        let env = env_ptr as *mut jni_sys::JNIEnv;
        let act = activity_ptr as jni_sys::jobject;
        let get_cls = (**env).GetObjectClass.unwrap();
        let cls = get_cls(env, act);
        if cls.is_null() {
            return;
        }
        let name = CString::new("updateLivePose").unwrap();
        let sig = CString::new("(ZIIIIF)V").unwrap();
        let get_mid = (**env).GetMethodID.unwrap();
        let mid = get_mid(env, cls, name.as_ptr() as *const c_char, sig.as_ptr() as *const c_char);
        if !mid.is_null() {
            let call_void = (**env).CallVoidMethod.unwrap();
            call_void(
                env,
                act,
                mid,
                if visible { 1u32 } else { 0u32 },
                x,
                y,
                w,
                h,
                corner_radius as f64,
            );
        }
        let del_local = (**env).DeleteLocalRef.unwrap();
        del_local(env, cls as jni_sys::jobject);
    }

    pub unsafe fn call_set_status_bar_theme(
        vm_ptr: *mut c_void,
        activity_ptr: *mut c_void,
        light_theme: bool,
    ) {
        if vm_ptr.is_null() || activity_ptr.is_null() {
            return;
        }
        let vm = vm_ptr as *mut jni_sys::JavaVM;
        let mut env_ptr: *mut c_void = std::ptr::null_mut();
        let attach_fn = (**vm).AttachCurrentThread.unwrap();
        if attach_fn(vm, &mut env_ptr, std::ptr::null_mut()) != 0 || env_ptr.is_null() {
            return;
        }
        let env = env_ptr as *mut jni_sys::JNIEnv;
        let act = activity_ptr as jni_sys::jobject;
        let get_cls = (**env).GetObjectClass.unwrap();
        let cls = get_cls(env, act);
        if cls.is_null() {
            return;
        }
        let name = CString::new("setStatusBarDarkIcons").unwrap();
        let sig = CString::new("(Z)V").unwrap();
        let get_mid = (**env).GetMethodID.unwrap();
        let mid = get_mid(env, cls, name.as_ptr() as *const c_char, sig.as_ptr() as *const c_char);
        if !mid.is_null() {
            let call_void = (**env).CallVoidMethod.unwrap();
            call_void(env, act, mid, if light_theme { 1u32 } else { 0u32 });
        }
        let del_local = (**env).DeleteLocalRef.unwrap();
        del_local(env, cls as jni_sys::jobject);
    }

    pub unsafe fn call_trigger_haptic(
        vm_ptr: *mut c_void,
        activity_ptr: *mut c_void,
        duration_ms: i32,
    ) {
        if vm_ptr.is_null() || activity_ptr.is_null() {
            return;
        }
        let vm = vm_ptr as *mut jni_sys::JavaVM;
        let mut env_ptr: *mut c_void = std::ptr::null_mut();
        let attach_fn = (**vm).AttachCurrentThread.unwrap();
        if attach_fn(vm, &mut env_ptr, std::ptr::null_mut()) != 0
            || env_ptr.is_null()
        {
            return;
        }
        let env = env_ptr as *mut jni_sys::JNIEnv;
        let act = activity_ptr as jni_sys::jobject;
        let get_cls = (**env).GetObjectClass.unwrap();
        let cls = get_cls(env, act);
        if cls.is_null() {
            return;
        }
        let name = CString::new("triggerHaptic").unwrap();
        let sig = CString::new("(I)V").unwrap();
        let get_mid = (**env).GetMethodID.unwrap();
        let mid = get_mid(env, cls, name.as_ptr() as *const c_char, sig.as_ptr() as *const c_char);
        if !mid.is_null() {
            let call_void = (**env).CallVoidMethod.unwrap();
            call_void(env, act, mid, duration_ms);
        }
        let del_local = (**env).DeleteLocalRef.unwrap();
        del_local(env, cls as jni_sys::jobject);
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
pub fn android_main(android_app: winit::platform::android::activity::AndroidApp) {
    use std::sync::atomic::Ordering;
    use std::time::Instant;

    use android_bridge::{
        call_set_status_bar_theme, call_trigger_haptic, call_update_live_pose, call_update_native_media, LastLivePoseState, LastMediaState, BACK_PRESSED_PENDING,
        CAN_GO_BACK, WAKE_PROXY,
    };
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
        last_media: Option<LastMediaState>,
        last_live_pose: Option<LastLivePoseState>,
        last_dark_mode: Option<bool>,
    }

    impl Runner {
        fn render(&mut self) -> bool {
            let now = Instant::now();
            let dt = (now - self.last_frame).as_secs_f32().max(0.001);
            self.last_frame = now;

            if BACK_PRESSED_PENDING.swap(false, Ordering::AcqRel) {
                self.repp.handle_back();
            }

            let moving = self.repp.tick(dt, &self.input);
            let cur_dark = self.repp.data.dark_mode;
            if self.last_dark_mode != Some(cur_dark) {
                self.last_dark_mode = Some(cur_dark);
                unsafe {
                    call_set_status_bar_theme(
                        self.android_app.vm_as_ptr(),
                        self.android_app.activity_as_ptr(),
                        !cur_dark,
                    );
                }
            }

            if let Some(ms) = self.repp.take_pending_haptic() {
                unsafe {
                    call_trigger_haptic(
                        self.android_app.vm_as_ptr(),
                        self.android_app.activity_as_ptr(),
                        ms as i32,
                    );
                }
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
            CAN_GO_BACK.store(self.repp.can_go_back(), Ordering::Release);

            // Sync Min SDK NativeMediaSlots -> Col 1 (Video) + Col 3 (Live PoseLandmarker Heavy)
            let slots = self.scene.compile_media_slots(scale);
            let vid_slot = slots.iter().find(|s| !s.asset_path.starts_with("live_pose://"));
            let desired = if let Some(ms) = vid_slot {
                LastMediaState {
                    visible: true,
                    x: ms.bounds.x.round() as i32,
                    y: ms.bounds.y.round() as i32,
                    w: ms.bounds.w.round() as i32,
                    h: ms.bounds.h.round() as i32,
                    asset: ms.asset_path.clone(),
                    playing: ms.playing,
                    speed_q: (ms.speed * 100.0).round() as i32,
                }
            } else {
                LastMediaState {
                    visible: false,
                    x: 0,
                    y: 0,
                    w: 0,
                    h: 0,
                    asset: String::new(),
                    playing: false,
                    speed_q: 100,
                }
            };
            if self.last_media.as_ref() != Some(&desired) {
                let corner_r = vid_slot.map(|s| s.corner_radius).unwrap_or(28.0);
                unsafe {
                    call_update_native_media(
                        self.android_app.vm_as_ptr(),
                        self.android_app.activity_as_ptr(),
                        desired.visible,
                        desired.x,
                        desired.y,
                        desired.w,
                        desired.h,
                        &desired.asset,
                        desired.playing,
                        desired.speed_q as f32 / 100.0,
                        corner_r,
                    );
                }
                self.last_media = Some(desired);
            }

            let pose_slot = slots.iter().find(|s| s.asset_path.starts_with("live_pose://"));
            let desired_pose = if let Some(ps) = pose_slot {
                LastLivePoseState {
                    visible: true,
                    x: ps.bounds.x.round() as i32,
                    y: ps.bounds.y.round() as i32,
                    w: ps.bounds.w.round() as i32,
                    h: ps.bounds.h.round() as i32,
                }
            } else {
                LastLivePoseState {
                    visible: false,
                    x: 0,
                    y: 0,
                    w: 0,
                    h: 0,
                }
            };
            if self.last_live_pose.as_ref() != Some(&desired_pose) {
                let corner_r = pose_slot.map(|s| s.corner_radius).unwrap_or(28.0);
                unsafe {
                    call_update_live_pose(
                        self.android_app.vm_as_ptr(),
                        self.android_app.activity_as_ptr(),
                        desired_pose.visible,
                        desired_pose.x,
                        desired_pose.y,
                        desired_pose.w,
                        desired_pose.h,
                        corner_r,
                    );
                }
                self.last_live_pose = Some(desired_pose);
            }

            let (items, hits) = self.scene.compile_scaled(render_dpr);
            self.input.update_targets(hits);
            let frame = Frame {
                items: &items,
                width: ren_w,
                height: ren_h,
            };
            self.renderer
                .render_rgb(&frame, &self.registry, &mut self.xrgb_buf);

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

        fn user_event(&mut self, event_loop: &ActiveEventLoop, _event: ()) {
            self.animating = true;
            event_loop.set_control_flow(ControlFlow::Poll);
            if let Some(ref win) = self.window {
                win.request_redraw();
            }
        }

        fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
            if self.animating || BACK_PRESSED_PENDING.load(Ordering::Acquire) {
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
                        }
                        TouchPhase::Moved => {
                            let mut just_started_drag = false;
                            if let Some((sx, sy)) = self.touch_start {
                                if !self.dragging && (x - sx).hypot(y - sy) > 18.0 {
                                    self.dragging = true;
                                    self.turning = self.repp.viewer_tag.is_some()
                                        && self.input.captured == self.repp.viewer_tag
                                        && (x - sx).abs() > (y - sy).abs() * 0.8;
                                    just_started_drag = true;
                                    if self.turning {
                                        self.repp.turn_viewer(x - sx, y - sy);
                                    }
                                    let _ = self.input.dispatch(InputEvent::PointerUp { x: -100.0, y: -100.0 });
                                }
                            }
                            if !just_started_drag {
                                if let Some((lx, ly)) = self.last_touch {
                                    if self.turning {
                                        self.repp.turn_viewer(x - lx, y - ly);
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
                            if let (true, Some((lx, ly))) = (self.turning, self.last_touch) {
                                self.repp.turn_viewer(x - lx, y - ly);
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
        input: InteractionEngine::default(),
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
        last_media: None,
        last_live_pose: None,
        last_dark_mode: None,
    };

    let event_loop = EventLoop::<()>::with_user_event()
        .with_android_app(android_app)
        .build()
        .expect("Failed to build Android event loop");
    let _ = WAKE_PROXY.set(event_loop.create_proxy());
    event_loop.set_control_flow(ControlFlow::Poll);
    let _ = event_loop.run_app(&mut runner);
}
