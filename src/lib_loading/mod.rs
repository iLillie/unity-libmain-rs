use jni::sys;
use libloading::os::unix::Library;
use std::ffi::c_void;

pub unsafe fn load_raw(native_dir: &str, file: &str) -> Result<*mut c_void, libloading::Error> {
    unsafe {
        match Library::new(format!("{}/{}", native_dir, file)) {
            Ok(lib) => Ok(lib.into_raw()),
            Err(_) => Ok(Library::new(file)?.into_raw()),
        }
    }
}

pub unsafe fn call_raw(handle: *mut c_void, jvm_ptr: *mut sys::JavaVM, name: &str) {
    let handle = unsafe { Library::from_raw(handle) };

    let func: libloading::os::unix::Symbol<
        extern "C" fn(jvm: *mut sys::JavaVM, _reserved: i64) -> i32,
    > = unsafe { handle.get(name).unwrap() };

    func(jvm_ptr, 0);

    // Make sure it does not drop!
    handle.into_raw();
}
