//! RigelSpice: a schematic editor and frontend for the ngspice circuit simulator.
//!
//! This crate is the egui application. All behavior that does not need a GUI lives in the
//! `rigelspice-core` crate; the binary only calls [`run`].

pub mod app;
pub mod identity;
pub mod platform;
pub mod settings;
pub mod ui;

use eframe::egui;
use rigelspice_core::sim::ngspice::NgspiceSimulator;

use app::RigelApp;
use platform::desktop_fonts;
#[cfg(target_os = "linux")]
use platform::desktop_theme::PortalTheme;
use platform::file_dialogs::RfdDialogs;
use platform::web_browser::SystemBrowser;
use settings::Settings;
use ui::theme::TextScale;

/// Starts the desktop application with the real ngspice simulator and native file dialogs.
///
/// # Errors
///
/// Returns an error when the window or graphics context cannot be created.
pub fn run() -> eframe::Result {
    // On KDE the text sizes follow the desktop's font settings.
    let text_scale = desktop_fonts::kde_font_sizes().map_or_else(TextScale::default, |sizes| {
        TextScale::new(sizes.smallest, sizes.general, sizes.fixed)
    });
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("RigelSpice")
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([640.0, 420.0]),
        ..Default::default()
    };
    eframe::run_native(
        "RigelSpice",
        options,
        Box::new(move |cc| {
            let app = RigelApp::new(
                Box::new(NgspiceSimulator::new()),
                Box::new(RfdDialogs),
                Settings::load(cc.storage),
            )
            .with_web_browser(Box::new(SystemBrowser));
            // The window system does not report the desktop theme on Linux.
            #[cfg(target_os = "linux")]
            let app = {
                let ctx = cc.egui_ctx.clone();
                let desktop = PortalTheme::follow(move || ctx.request_repaint());
                app.with_desktop_theme(Box::new(desktop))
            };
            Ok(Box::new(app.with_text_scale(text_scale)))
        }),
    )
}
