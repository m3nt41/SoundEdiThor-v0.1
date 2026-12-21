use eframe::egui;
use soundedithor_ui::{PRODUCT, Workspace};

fn main() -> eframe::Result {
    let version = env!("CARGO_PKG_VERSION");
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--version")
    {
        println!("{PRODUCT} {version}");
        return Ok(());
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_app_id(PRODUCT)
            .with_inner_size([1280.0, 700.0])
            .with_min_inner_size([760.0, 420.0]),
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };
    eframe::run_native(
        PRODUCT,
        options,
        Box::new(|cc| Ok(Box::new(Workspace::new(cc, version)))),
    )
}
