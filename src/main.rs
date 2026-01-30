#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod dns_tester;
mod ui;

use eframe::egui;

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 600.0])
            .with_min_inner_size([600.0, 400.0]),
        ..Default::default()
    };

    eframe::run_native(
        "DNS Speed Tester",
        options,
        Box::new(|cc| {
            Ok(Box::new(ui::DnsSpeedTesterApp::new(cc)))
        }),
    )
}
