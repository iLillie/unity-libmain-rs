use crate::lib_loading;
use jni::JNIEnv;
use jni::objects::{JObject, JString};
use libloading::os::unix::Library;
use std::ffi::c_void;

pub static mut UNITY_HANDLE: *mut c_void = std::ptr::null_mut();
static mut IL2CPP_HANDLE: *mut c_void = std::ptr::null_mut();

const JNI_LOAD: &str = "JNI_OnLoad";
const JNI_UNLOAD: &str = "JNI_OnUnload";

const UNITY_FILE: &str = "libunity.so";
const IL2CPP_FILE: &str = "libil2cpp.so";

use crate::modloader;

#[unsafe(no_mangle)]
pub(crate) extern "C" fn load(env: JNIEnv, _object: JObject, native_library_dir: JString) -> bool {
    let jvm_ptr = env.get_java_vm().unwrap().get_java_vm_pointer();
    let java_string_unchecked = unsafe { env.get_string_unchecked(&native_library_dir).unwrap() };
    let file_path = java_string_unchecked.to_str().unwrap();

    modloader::load(env.get_raw(), file_path);

    unsafe {
        IL2CPP_HANDLE = lib_loading::load_raw(file_path, IL2CPP_FILE).unwrap();
        UNITY_HANDLE = lib_loading::load_raw(file_path, UNITY_FILE).unwrap();

        modloader::accept_unity_handle(env.get_raw(), UNITY_HANDLE);

        lib_loading::call_raw(UNITY_HANDLE, jvm_ptr, JNI_LOAD);
        lib_loading::call_raw(IL2CPP_HANDLE, jvm_ptr, JNI_LOAD);
    }

    true
}

#[unsafe(no_mangle)]
pub(crate) extern "C" fn unload(env: JNIEnv, _object: JObject) -> bool {
    let jvm_ptr = env.get_java_vm().unwrap().get_java_vm_pointer();

    unsafe {
        lib_loading::call_raw(UNITY_HANDLE, jvm_ptr, JNI_UNLOAD);
        lib_loading::call_raw(IL2CPP_HANDLE, jvm_ptr, JNI_UNLOAD);

        Library::from_raw(UNITY_HANDLE).close().unwrap();
        Library::from_raw(IL2CPP_HANDLE).close().unwrap();
    }

    true
}
