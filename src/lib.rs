mod jni_helpers;
mod runtime;
use slint::ComponentHandle;
slint::include_modules!();

#[no_mangle]
pub extern "C" fn android_main(app: android_activity::AndroidApp) {
    android_logger::init_once(android_logger::Config::default().with_max_level(log::LevelFilter::Info));
    let _ = runtime::init(&app);
    let app_for_ui = app.clone();
    if let Err(e) = slint::android::init(app) {
        log::error!("Slint init failed: {}", e);
        return;
    }
    let ui = AppWindow::new().expect("AppWindow");

    ui.on_run_active({
        let ui = ui.as_weak();
        move || {
            if let Some(ui) = ui.upgrade() {
                let lang = ui.get_active_language().to_string();
                let _ = runtime::run(&lang, "/data/local/tmp/nuxiacode-test");
            }
        }
    });

    ui.on_toggle_orientation({
        let ui = ui.as_weak();
        move || {
            if let Some(ui) = ui.upgrade() {
                let landscape = !ui.get_landscape();
                match jni_helpers::set_landscape(&app_for_ui, landscape) {
                    Ok(_) => {
                        ui.set_landscape(landscape);
                        ui.set_status_message(if landscape { "Landscape".into() } else { "Portrait".into() });
                    }
                    Err(e) => log::error!("orientation failed: {}", e),
                }
            }
        }
    });

    ui.run().expect("Slint loop");
}
