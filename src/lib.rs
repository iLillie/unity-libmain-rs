use jni::objects::{JObject, JString};
use jni::sys::JNINativeMethod;
use jni::{JNIEnv, JavaVM, NativeMethod};
use std::ffi::c_void;

fn main() {
    println!("Hello, world!");
}

#[unsafe(no_mangle)]
extern "C" fn load(_env: JNIEnv, _jobject: JObject, _native_library_dir: JString) {}

#[unsafe(no_mangle)]
extern "C" fn unload(_env: JNIEnv, _session: JObject) {}

#[unsafe(no_mangle)]
#[allow(non_snake_case)]
pub extern "C" fn JNI_OnLoad(jvm: JavaVM, _reserved: c_void) -> i32 {
    let mut env = jvm.attach_current_thread().unwrap();

    let nativeLoaderClass = env.find_class("com/unity3d/player/NativeLoader").unwrap();

    if env
        .register_native_methods(
            nativeLoaderClass,
            &[
                NativeMethod {
                    name: "load".into(),
                    sig: "(Ljava/lang/String;)Z".into(),
                    fn_ptr: load as *mut c_void,
                },
                NativeMethod {
                    name: "unload".into(),
                    sig: "()Z".into(),
                    fn_ptr: unload as *mut c_void,
                },
            ],
        )
        .is_ok()
    {
        return 65542;
    }

    -1
}
