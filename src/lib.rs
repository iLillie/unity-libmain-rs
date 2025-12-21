use jni::errors::Error;
use jni::objects::{JObject, JString};
use jni::{AttachGuard, JNIEnv, JavaVM, NativeMethod, sys};
use libloading::os::unix::Library;
use std::ffi::c_void;

static mut UNITY_HANDLE: *mut c_void = std::ptr::null_mut();
static mut IL2CPP_HANDLE: *mut c_void = std::ptr::null_mut();

unsafe fn load_lib(native_dir: &str, file: &str) -> Result<Library, libloading::Error> {
    unsafe {
        match Library::new(format!("{}/{}", native_dir, file)) {
            Ok(lib) => Ok(lib),
            Err(_) => Library::new(file),
        }
    }
}

#[unsafe(no_mangle)]
extern "C" fn load(env: JNIEnv, _object: JObject, native_library_dir: JString) -> bool {
    let java_str = unsafe { env.get_string_unchecked(&native_library_dir) };
    let file_path = java_str.unwrap().to_string_lossy().to_string();
    let jvm = env.get_java_vm().unwrap();
    let java_ptr = jvm.get_java_vm_pointer();
    unsafe {
        let unity = load_lib(file_path.as_str(), "libunity.so").unwrap();
        let func: libloading::os::unix::Symbol<
            extern "C" fn(jvm: *mut sys::JavaVM, _reserved: i64) -> i32,
        > = unity.get(b"JNI_OnLoad").unwrap();

        func(java_ptr, 0);

        UNITY_HANDLE = unity.into_raw();
        let il2cpp = load_lib(file_path.as_str(), "libil2cpp.so").unwrap();
        let func: libloading::os::unix::Symbol<
            extern "C" fn(jvm: *mut sys::JavaVM, _reserved: i64) -> i32,
        > = il2cpp.get(b"JNI_OnLoad").unwrap();
        func(java_ptr, 0);
        IL2CPP_HANDLE = il2cpp.into_raw();
    }

    true
}

#[unsafe(no_mangle)]
extern "C" fn unload(env: JNIEnv, _object: JObject) -> bool {
    let jvm = env.get_java_vm().unwrap();
    let java_ptr = jvm.get_java_vm_pointer();

    unsafe {
        let handle = Library::from_raw(UNITY_HANDLE);
        let func: libloading::os::unix::Symbol<extern "C" fn(jvm: *mut sys::JavaVM, _reserved: i64) -> i32> =
            handle.get(b"JNI_OnUnload").unwrap();
        func(java_ptr, 0);

        let handle = Library::from_raw(IL2CPP_HANDLE);
        let func: libloading::os::unix::Symbol<extern "C" fn(jvm: *mut sys::JavaVM, _reserved: i64) -> i32> =
            handle.get(b"JNI_OnUnload").unwrap();
        func(java_ptr, 0);
    }

    true
}

fn register_native_loader_methods(mut env: AttachGuard) -> Result<i32, Error> {
    let native_loader_class = env.find_class("com/unity3d/player/NativeLoader")?;
    env.register_native_methods(
        native_loader_class,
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
    )?;

    Ok(65542)
}

#[unsafe(no_mangle)]
#[allow(non_snake_case)]
pub extern "C" fn JNI_OnLoad(jvmPtr: *mut sys::JavaVM, _reserved: i64) -> i32 {
    let jvm = unsafe { JavaVM::from_raw(jvmPtr).unwrap() };
    let env = jvm.attach_current_thread().unwrap();
    register_native_loader_methods(env).unwrap_or(-1)
}
