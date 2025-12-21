mod lib_loading;
mod modloader;
mod native_loader;
mod unity_jni;

use jni::errors::Error;
use jni::{AttachGuard, JavaVM, NativeMethod, sys};
use libloading::os::unix::Library;
use native_loader::proxy;
use std::ffi::{CStr, c_void};

pub static mut SL2_HANDLE: *mut c_void = std::ptr::null_mut();

fn register_native_loader_methods(mut env: AttachGuard) -> Result<i32, Error> {

    let native_loader_class = env.find_class("com/unity3d/player/NativeLoader")?;

    modloader::preload(env.get_raw());

    env.register_native_methods(
        native_loader_class,
        &[
            NativeMethod {
                name: "load".into(),
                sig: "(Ljava/lang/String;)Z".into(),
                fn_ptr: proxy::load as *mut c_void,
            },
            NativeMethod {
                name: "unload".into(),
                sig: "()Z".into(),
                fn_ptr: proxy::unload as *mut c_void,
            },
        ],
    )?;


    Ok(65542)
}

#[unsafe(no_mangle)]
#[allow(non_snake_case)]
pub extern "C" fn JNI_OnLoad(jvmPtr: *mut sys::JavaVM, _reserved: i64) -> i32 {
    let jvm = unsafe { JavaVM::from_raw(jvmPtr).unwrap() };
    let env = jvm.attach_current_thread().unwrap();
    let result = register_native_loader_methods(env).unwrap_or(-1);

    result
}
