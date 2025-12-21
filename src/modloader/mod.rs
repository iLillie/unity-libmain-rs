use crate::{SL2_HANDLE, unity_jni};
use jni::sys;
use libloading::os::unix::{Library, RTLD_GLOBAL, RTLD_LAZY};
use std::ffi::{CString, c_char, c_void};
use std::{fs, mem};

pub fn preload(env_ptr: *mut sys::JNIEnv) {
    unity_jni::permission::ensure_permissions(env_ptr);

    fs::copy(
        "/storage/emulated/0/ModData/com.beatgames.beatsaber/Modloader/libsl2.so",
        "/data/user/0/com.beatgames.beatsaber/files/libsl2.so",
    )
    .unwrap(); // Copy foo.txt to bar.txt

    unsafe {
        SL2_HANDLE = Library::open(
            Some("/data/user/0/com.beatgames.beatsaber/files/libsl2.so"),
            RTLD_LAZY | RTLD_GLOBAL,
        )
        .unwrap()
        .into_raw();
    };

    let handle = unsafe { Library::from_raw(SL2_HANDLE) };

    let modloader_preload: libloading::os::unix::Symbol<
        extern "C" fn(
            env: *mut sys::JNIEnv,
            app_id: *const c_char,
            modloader_path: *const c_char,
            modloader_source_path: *const c_char,
            files_dir: *const c_char,
            external_dir: *const c_char,
        ) -> (),
    > = unsafe { handle.get("modloader_preload").unwrap() };

    let app_id = CString::new("com.beatgames.beatsaber").unwrap();
    let app_id_str = app_id.as_ptr();

    let modloader_path = CString::new("/sdcard/ModData/com.beatgames.beatsaber/Modloader").unwrap();
    let modloader_path_str = modloader_path.as_ptr();
    mem::forget(modloader_path);

    let modloader_source_path =
        CString::new("/sdcard/ModData/com.beatgames.beatsaber/Modloader/libsl2.so").unwrap();
    let modloader_source_path_str = modloader_source_path.as_ptr();
    mem::forget(modloader_source_path);

    let files_dir = CString::new("/data/user/0/com.beatgames.beatsaber/files").unwrap();
    let files_dir_str = files_dir.as_ptr();
    mem::forget(files_dir);

    let external_dir =
        CString::new("/storage/emulated/0/Android/data/com.beatgames.beatsaber/files").unwrap();
    let external_dir_str = external_dir.as_ptr();
    mem::forget(external_dir);

    handle.into_raw();
    modloader_preload(
        env_ptr,
        app_id_str,
        modloader_path_str,
        modloader_source_path_str,
        files_dir_str,
        external_dir_str,
    );
}

pub fn load(env_ptr: *mut sys::JNIEnv, str: &str) {
    let handle = unsafe { Library::from_raw(SL2_HANDLE) };

    let modloader_load: libloading::os::unix::Symbol<
        extern "C" fn(env: *mut sys::JNIEnv, so_dir: *const c_char) -> (),
    > = unsafe { handle.get("modloader_load").unwrap() };

    let so_dir = CString::new(str).unwrap();
    let so_dir_str = so_dir.as_ptr();
    mem::forget(so_dir);

    handle.into_raw();
    modloader_load(env_ptr, so_dir_str);
}

pub fn accept_unity_handle(env_ptr: *mut sys::JNIEnv, unity_handle: *mut c_void) {
    let handle = unsafe { Library::from_raw(SL2_HANDLE) };

    let modloader_accept_unity_handle: libloading::os::unix::Symbol<
        extern "C" fn(env: *mut sys::JNIEnv, unity_handle: *mut c_void) -> (),
    > = unsafe { handle.get("modloader_accept_unity_handle").unwrap() };

    handle.into_raw();
    modloader_accept_unity_handle(env_ptr, unity_handle);
}
