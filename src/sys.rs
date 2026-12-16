//! The few Android calls that have no native interface (permission, vibration, status bar, settings),
//! made from Rust through JNI. The app has no Java code of its own.
use jni_sys::{jint, jobject, jvalue, JNIEnv, JavaVM};
use std::ffi::CString;
use winit::platform::android::activity::AndroidApp;

/// A thread that may call into Android, with helpers that never leave an exception behind.
struct Env(*mut JNIEnv);

impl Env {
    fn of(app: &AndroidApp) -> Option<(Env, jobject)> {
        let (vm, act) = (app.vm_as_ptr() as *mut JavaVM, app.activity_as_ptr() as jobject);
        if vm.is_null() || act.is_null() {
            return None;
        }
        let mut e = std::ptr::null_mut();
        let r = unsafe { (**vm).AttachCurrentThread.unwrap()(vm, &mut e, std::ptr::null_mut()) };
        (r == 0 && !e.is_null()).then_some((Env(e as *mut JNIEnv), act))
    }
    /// Clears a pending exception; true when there was one.
    unsafe fn failed(&self) -> bool {
        let e = self.0;
        // some devices leave junk above the low byte
        if (**e).ExceptionCheck.unwrap()(e) as u8 != 0 {
            (**e).ExceptionClear.unwrap()(e);
            return true;
        }
        false
    }
    unsafe fn text(&self, s: &str) -> jobject {
        let c = CString::new(s).unwrap_or_default();
        (**self.0).NewStringUTF.unwrap()(self.0, c.as_ptr()) as jobject
    }
    unsafe fn method(&self, o: jobject, name: &str, sig: &str) -> Option<jni_sys::jmethodID> {
        if o.is_null() {
            return None;
        }
        let e = self.0;
        let c = (**e).GetObjectClass.unwrap()(e, o);
        let (n, s) = (CString::new(name).ok()?, CString::new(sig).ok()?);
        let m = (**e).GetMethodID.unwrap()(e, c, n.as_ptr(), s.as_ptr());
        (**e).DeleteLocalRef.unwrap()(e, c as jobject);
        (!self.failed() && !m.is_null()).then_some(m)
    }
    unsafe fn object(&self, o: jobject, name: &str, sig: &str, a: &[jvalue]) -> Option<jobject> {
        let m = self.method(o, name, sig)?;
        let r = (**self.0).CallObjectMethodA.unwrap()(self.0, o, m, a.as_ptr());
        (!self.failed() && !r.is_null()).then_some(r)
    }
    unsafe fn int(&self, o: jobject, name: &str, sig: &str, a: &[jvalue]) -> Option<jint> {
        let m = self.method(o, name, sig)?;
        let r = (**self.0).CallIntMethodA.unwrap()(self.0, o, m, a.as_ptr());
        (!self.failed()).then_some(r)
    }
    unsafe fn void(&self, o: jobject, name: &str, sig: &str, a: &[jvalue]) -> bool {
        let Some(m) = self.method(o, name, sig) else { return false };
        (**self.0).CallVoidMethodA.unwrap()(self.0, o, m, a.as_ptr());
        !self.failed()
    }
    /// Local references made inside are dropped together.
    unsafe fn frame<R>(&self, f: impl FnOnce(&Env) -> R) -> R {
        let e = self.0;
        (**e).PushLocalFrame.unwrap()(e, 32);
        let r = f(self);
        (**e).PopLocalFrame.unwrap()(e, std::ptr::null_mut());
        r
    }
}
fn l(o: jobject) -> jvalue {
    jvalue { l: o }
}
fn i(i: jint) -> jvalue {
    jvalue { i }
}
const CAMERA: &str = "android.permission.CAMERA";

pub fn camera_allowed(app: &AndroidApp) -> bool {
    let Some((e, act)) = Env::of(app) else { return false };
    unsafe { e.frame(|e| e.int(act, "checkSelfPermission", "(Ljava/lang/String;)I", &[l(e.text(CAMERA))]) == Some(0)) }
}

/// Shows Android's own question.
pub fn ask_camera(app: &AndroidApp) {
    on_main(app, |e, act| unsafe {
        let n = CString::new("java/lang/String").unwrap_or_default();
        let c = (**e.0).FindClass.unwrap()(e.0, n.as_ptr());
        if e.failed() || c.is_null() {
            return;
        }
        let a = (**e.0).NewObjectArray.unwrap()(e.0, 1, c, e.text(CAMERA));
        if !e.failed() {
            e.void(act, "requestPermissions", "([Ljava/lang/String;I)V", &[l(a as jobject), i(1)]);
        }
    });
}

pub fn vibrate(app: &AndroidApp, ms: i32) {
    let Some((e, act)) = Env::of(app) else { return };
    unsafe {
        e.frame(|e| {
            if let Some(v) = e.object(act, "getSystemService", "(Ljava/lang/String;)Ljava/lang/Object;", &[l(e.text("vibrator"))]) {
                e.void(v, "vibrate", "(J)V", &[jvalue { j: ms.max(10) as i64 }]);
            }
        })
    }
}

/// Puts the app in the background, like the back key on a first screen.
pub fn leave(app: &AndroidApp) {
    on_main(app, |e, act| unsafe {
        if let Some(m) = e.method(act, "moveTaskToBack", "(Z)Z") {
            (**e.0).CallBooleanMethodA.unwrap()(e.0, act, m, [jvalue { z: true as _ }].as_ptr());
            e.failed();
        }
    });
}

/// Opens this app's page in the phone settings, where the camera can be allowed.
pub fn open_settings(app: &AndroidApp) {
    on_main(app, |e, act| unsafe {
        let class = |n: &str| {
            let n = CString::new(n).unwrap_or_default();
            let c = (**e.0).FindClass.unwrap()(e.0, n.as_ptr());
            (!e.failed() && !c.is_null()).then_some(c)
        };
        let (Some(uri), Some(intent)) = (class("android/net/Uri"), class("android/content/Intent")) else { return };
        let Some(pkg) = e.object(act, "getPackageName", "()Ljava/lang/String;", &[]) else { return };
        let (n, s) = (CString::new("fromParts").unwrap_or_default(), CString::new("(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;)Landroid/net/Uri;").unwrap_or_default());
        let m = (**e.0).GetStaticMethodID.unwrap()(e.0, uri, n.as_ptr(), s.as_ptr());
        if e.failed() || m.is_null() {
            return;
        }
        let u = (**e.0).CallStaticObjectMethodA.unwrap()(e.0, uri, m, [l(e.text("package")), l(pkg), l(std::ptr::null_mut())].as_ptr());
        let (n, s) = (CString::new("<init>").unwrap_or_default(), CString::new("(Ljava/lang/String;Landroid/net/Uri;)V").unwrap_or_default());
        let m = (**e.0).GetMethodID.unwrap()(e.0, intent, n.as_ptr(), s.as_ptr());
        if e.failed() || m.is_null() {
            return;
        }
        let it = (**e.0).NewObjectA.unwrap()(e.0, intent, m, [l(e.text("android.settings.APPLICATION_DETAILS_SETTINGS")), l(u)].as_ptr());
        if !e.failed() {
            e.void(act, "startActivity", "(Landroid/content/Intent;)V", &[l(it)]);
        }
    });
}

/// The screen stays on while the camera counts.
pub fn keep_screen_on(app: &AndroidApp, on: bool) {
    on_main(app, move |e, act| unsafe {
        if let Some(win) = e.object(act, "getWindow", "()Landroid/view/Window;", &[]) {
            e.void(win, if on { "addFlags" } else { "clearFlags" }, "(I)V", &[i(0x80)]);
        }
    });
}

/// Draws behind the status bar and picks icons that can be read on the page.
pub fn status_bar(app: &AndroidApp, light_page: bool) {
    on_main(app, move |e, act| unsafe {
        let Some(win) = e.object(act, "getWindow", "()Landroid/view/Window;", &[]) else { return };
        if AndroidApp::sdk_version() >= 30 {
            e.void(win, "setDecorFitsSystemWindows", "(Z)V", &[jvalue { z: false as _ }]);
            if let Some(c) = e.object(win, "getInsetsController", "()Landroid/view/WindowInsetsController;", &[]) {
                e.void(c, "setSystemBarsAppearance", "(II)V", &[i(if light_page { 8 } else { 0 }), i(8)]);
            }
        } else if let Some(d) = e.object(win, "getDecorView", "()Landroid/view/View;", &[]) {
            // behind the bar, steady layout, dark icons on a light page
            e.void(d, "setSystemUiVisibility", "(I)V", &[i(0x400 | 0x100 | if light_page { 0x2000 } else { 0 })]);
        }
    });
}

fn on_main(app: &AndroidApp, f: impl FnOnce(&Env, jobject) + Send + 'static) {
    let a = app.clone();
    app.run_on_java_main_thread(Box::new(move || {
        if let Some((e, act)) = Env::of(&a) {
            unsafe { e.frame(|e| f(e, act)) }
        }
    }));
}
