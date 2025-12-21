use jni::objects::{JObject, JString, JValue, JValueGen, JValueOwned};
use jni::sys::{jint, jobject, jstring, jvalue};
use jni::{JNIEnv, sys};

use jni::signature::{Primitive, ReturnType};
use jni::strings::JNIString;
use std::{thread, time};

pub fn ensure_permissions(env_ptr: *mut sys::JNIEnv) {
    let mut env = unsafe { JNIEnv::from_raw(env_ptr) }.unwrap();

    // Get Activity
    let unity_player = env.find_class("com/unity3d/player/UnityPlayer").unwrap();
    let field = env
        .get_static_field(unity_player, "currentActivity", "Landroid/app/Activity;")
        .unwrap()
        .as_jni();
    let activity = unsafe { field.l };

    let delay_time = time::Duration::from_millis(5000);
    let permission_string = env
        .new_string("android.permission.WRITE_EXTERNAL_STORAGE")
        .unwrap();
    let permission_2_string = env
        .new_string("android.permission.MANAGE_EXTERNAL_STORAGE")
        .unwrap();

    for _i in 0..3 {
        let a = unsafe {
            env.call_method(
                JObject::from_raw(activity),
                "checkSelfPermission",
                "(Ljava/lang/String;)I",
                &[(&permission_string).into()],
            )
        }
        .unwrap();
        if a.i().unwrap() != 0 {
            let perm_array = env
                .new_object_array(2, "java/lang/String", &permission_string)
                .unwrap();

            env.set_object_array_element(&perm_array, 1, &permission_2_string)
                .unwrap();

            let a = unsafe {
                env.call_method(
                    JObject::from_raw(activity),
                    "requestPermissions",
                    "([Ljava/lang/String;I)V",
                    &[(&perm_array).into(), 0.into()],
                )
            };

            if a.is_ok() {
                break;
            }
        } else {
            break;
        }

        thread::sleep(delay_time);
    }

    for _i in 0..3 {
        let result = env
            .call_static_method(
                "android/os/Environment",
                "isExternalStorageManager",
                "()Z",
                &[],
            )
            .unwrap();

        if result.z().unwrap() {
            return;
        }
        let package_name = env.new_string("package:com.beatgames.beatsaber").unwrap();

        let action_name = env
            .new_string("android.settings.MANAGE_APP_ALL_FILES_ACCESS_PERMISSION")
            .unwrap();

        let uri = env
            .call_static_method(
                "android/net/Uri",
                "parse",
                "(Ljava/lang/String;)Landroid/net/Uri;",
                &[(&package_name).into()],
            )
            .unwrap();
        let uri_obj = uri.l().unwrap();
        let intent = env
            .new_object(
                "android/content/Intent",
                "(Ljava/lang/String;Landroid/net/Uri;)V",
                &[(&action_name).into(), (&uri_obj).into()],
            )
            .unwrap();

        let a = unsafe {
            env.call_method(
                JObject::from_raw(activity),
                "startActivity",
                "(Landroid/content/Intent;)V",
                &[(&intent).into()],
            )
        };
        a.unwrap();
        thread::sleep(delay_time);
    }
}
