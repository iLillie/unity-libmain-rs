use jni::objects::{JObject, JString};
use jni::{JNIEnv, sys};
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
pub(crate) extern "C" fn load(env: JNIEnv, _object: JObject, native_library_dir: JString) -> bool {
    let java_str = unsafe { env.get_string_unchecked(&native_library_dir) };
    let file_path = java_str.unwrap().to_string_lossy().to_string();
    let env_ptr = env.get_raw();

    unsafe {
        UNITY_HANDLE = load_lib(file_path.as_str(), "libunity.so")
            .unwrap()
            .into_raw();
        IL2CPP_HANDLE = load_lib(file_path.as_str(), "libil2cpp.so")
            .unwrap()
            .into_raw();

        call_from_raw_handle(UNITY_HANDLE, env_ptr, "JNI_OnLoad");
        call_from_raw_handle(IL2CPP_HANDLE, env_ptr, "JNI_OnLoad");
    }

    true
}

unsafe fn call_from_raw_handle(handle: *mut c_void, env_ptr: *mut sys::JNIEnv, name: &str) {
    unsafe {
        let env = JNIEnv::from_raw(env_ptr).unwrap();
        let handle = Library::from_raw(handle);
        let jvm_ptr = env.get_java_vm().unwrap().get_java_vm_pointer();

        let func: libloading::os::unix::Symbol<
            extern "C" fn(jvm: *mut sys::JavaVM, _reserved: i64) -> i32,
        > = handle.get(name).unwrap();

        func(jvm_ptr, 0);

        // Make sure it does not drop!
        handle.into_raw();
    }
}

#[unsafe(no_mangle)]
pub(crate) extern "C" fn unload(env: JNIEnv, _object: JObject) -> bool {
    let env_ptr = env.get_raw();

    unsafe {
        call_from_raw_handle(UNITY_HANDLE, env_ptr, "JNI_OnUnload");
        call_from_raw_handle(IL2CPP_HANDLE, env_ptr, "JNI_OnUnload");

        Library::from_raw(UNITY_HANDLE)
            .close()
            .expect("TODO: panic message");
        Library::from_raw(IL2CPP_HANDLE)
            .close()
            .expect("TODO: panic message");
    }

    true
}
