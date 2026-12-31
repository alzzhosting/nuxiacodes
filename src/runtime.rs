use android_activity::AndroidApp;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
static RUNTIME_DIR: OnceLock<PathBuf> = OnceLock::new();
static NATIVE_LIB_DIR: OnceLock<PathBuf> = OnceLock::new();
pub fn init(app: &AndroidApp) -> Result<(), String> {
    let (files_dir, native_dir) = crate::jni_helpers::get_paths(app)?;
    let runtime_dir = PathBuf::from(&files_dir).join("runtime");
    std::fs::create_dir_all(&runtime_dir).map_err(|e| e.to_string())?;
    let _ = RUNTIME_DIR.set(runtime_dir);
    let _ = NATIVE_LIB_DIR.set(PathBuf::from(&native_dir));
    Ok(())
}
pub fn run(language: &str, script_path: &str) -> Result<String, String> {
    let runtime_dir = RUNTIME_DIR.get().ok_or("runtime not initialized")?;
    let native_dir = NATIVE_LIB_DIR.get().ok_or("runtime not initialized")?;
    match language {
        "node" => { let out = Command::new(native_dir.join("libnode.so")).arg(script_path).output().map_err(|e| e.to_string())?; Ok(String::from_utf8_lossy(&out.stdout).into_owned()) }
        "python" => { let out = Command::new(native_dir.join("libpython3.so")).arg(script_path).output().map_err(|e| e.to_string())?; Ok(String::from_utf8_lossy(&out.stdout).into_owned()) }
        _ => Err("unsupported".into()),
    }
}
