mod jni_helpers;
mod runtime;
use slint::ComponentHandle;
slint::include_modules!();
#[no_mangle]
pub extern "C" fn android_main(app: android_activity::AndroidApp) {
    android_logger::init_once(android_logger::Config::default().with_max_level(log::LevelFilter::Info));
    let _ = runtime::init(&app);
    if let Err(e) = slint::android::init(app) { log::error!("Slint init failed: {}", e); return; }
    let ui = AppWindow::new().expect("AppWindow");
    ui.on_run_active({ let ui = ui.as_weak(); move || { if let Some(ui) = ui.upgrade() { let lang = ui.get_active_language().to_string(); let _ = runtime::run(&lang, "/data/local/tmp/nuxiacode-test"); } } });
    ui.run().expect("Slint loop");
}
