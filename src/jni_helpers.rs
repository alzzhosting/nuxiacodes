use android_activity::AndroidApp;
use jni::objects::{JObject, JString};
use jni::JavaVM;

pub fn get_paths(app: &AndroidApp) -> Result<(String, String), String> {
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr() as *mut _) }
        .map_err(|e| e.to_string())?;
    let mut env = vm.attach_current_thread().map_err(|e| e.to_string())?;
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr() as jni::sys::jobject) };

    let files_dir = env
        .call_method(&activity, "getFilesDir", "()Ljava/io/File;", &[])
        .map_err(|e| e.to_string())?
        .l()
        .map_err(|e| e.to_string())?;
    let files_path = env
        .call_method(&files_dir, "getAbsolutePath", "()Ljava/lang/String;", &[])
        .map_err(|e| e.to_string())?
        .l()
        .map_err(|e| e.to_string())?;
    let files_jstr = JString::from(files_path);
    let files_str: String = env
        .get_string(&files_jstr)
        .map_err(|e| e.to_string())?
        .into();

    let app_info = env
        .call_method(&activity, "getApplicationInfo", "()Landroid/content/pm/ApplicationInfo;", &[])
        .map_err(|e| e.to_string())?
        .l()
        .map_err(|e| e.to_string())?;
    let nld_obj = env
        .get_field(&app_info, "nativeLibraryDir", "Ljava/lang/String;")
        .map_err(|e| e.to_string())?
        .l()
        .map_err(|e| e.to_string())?;
    let nld_jstr = JString::from(nld_obj);
    let nld_str: String = env
        .get_string(&nld_jstr)
        .map_err(|e| e.to_string())?
        .into();

    Ok((files_str, nld_str))
}
