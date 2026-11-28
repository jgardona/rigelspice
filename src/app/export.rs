//! Exporting the plot as data or as an image (spec 003, FR-033 to FR-035).

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use eframe::egui::{self, ColorImage, Rect};

use super::RigelApp;
use crate::platform::file_dialogs::ExportKind;
use crate::ui::dialogs::Dialog;
use crate::ui::plot_pane::{self, ExportRequest};

/// Frames drawn between choosing an image export and taking the picture, so that the menu it was
/// chosen from is no longer on screen.
const FRAMES_BEFORE_PICTURE: u8 = 3;

/// An image export under way.
pub(super) struct ImageExport {
    path: PathBuf,
    /// Frames still to draw before the picture of the screen is asked for.
    wait: u8,
    /// The part of the screen to keep, and the scale, as they were when the picture was asked
    /// for.
    area: Rect,
    pixels_per_point: f32,
}

impl RigelApp {
    /// Handles what the plot pane asked to export, and a picture of the screen that arrived.
    pub(super) fn export(&mut self, ctx: &egui::Context) {
        match self.plot.export_request.take() {
            Some(ExportRequest::Data { window }) => self.export_data(window),
            Some(ExportRequest::Image) => self.export_image(ctx),
            None => {}
        }
        self.take_picture(ctx);
        let arrived = self.screenshot.lock().ok().and_then(|mut slot| slot.take());
        if let Some(screen) = arrived {
            self.finish_image_export(&screen);
        }
    }

    /// Asks for the picture of the screen once the frames before it have been drawn.
    fn take_picture(&mut self, ctx: &egui::Context) {
        let Some(export) = self.image_export.as_mut() else {
            return;
        };
        if export.wait == 0 {
            return;
        }
        ctx.request_repaint();
        export.wait -= 1;
        if export.wait > 0 {
            return;
        }
        let Some(area) = self.plot.plot_area() else {
            self.image_export = None;
            self.plot.capturing = false;
            return;
        };
        export.area = area;
        export.pixels_per_point = ctx.pixels_per_point();
        let (slot, repaint) = (Arc::clone(&self.screenshot), ctx.clone());
        ctx.request_screenshot(move |screen| {
            if let Ok(mut slot) = slot.lock() {
                *slot = Some(screen);
            }
            repaint.request_repaint();
        });
    }

    /// Asks where to export to, adding the extension of `kind` to a name without one.
    fn export_path(&mut self, kind: ExportKind) -> Option<PathBuf> {
        let name = self.doc.display_name();
        let stem = Path::new(&name)
            .file_stem()
            .map_or_else(|| "plot".into(), |s| s.to_string_lossy());
        let suggested = format!("{stem}.{}", kind.extension());
        let mut path = self.file_dialogs.pick_export(&suggested, kind)?;
        if path.extension().is_none() {
            path.set_extension(kind.extension());
        }
        Some(path)
    }

    fn export_data(&mut self, window: bool) {
        let Some(output) = self.last_success.clone() else {
            return;
        };
        let Some(plot) = output
            .results
            .as_ref()
            .and_then(|r| r.plots.get(self.plot.plot_index))
        else {
            return;
        };
        let table = match self.plot.export_table(plot, window) {
            Ok(table) => table,
            Err(reason) => {
                self.status_message = Some(format!("Nothing to export: {reason}"));
                return;
            }
        };
        let Some(path) = self.export_path(ExportKind::Csv) else {
            return;
        };
        let written = File::create(&path).and_then(|file| {
            let mut out = BufWriter::new(file);
            table.write(&mut out)?;
            out.flush()
        });
        self.report_export(&path, written);
    }

    /// Asks where to save the image; the picture of the screen follows a few frames later.
    fn export_image(&mut self, ctx: &egui::Context) {
        if self.plot.plot_area().is_none() {
            return;
        }
        let Some(path) = self.export_path(ExportKind::Png) else {
            return;
        };
        self.image_export = Some(ImageExport {
            path,
            wait: FRAMES_BEFORE_PICTURE,
            area: Rect::NOTHING,
            pixels_per_point: 1.0,
        });
        // The picture is of the plot, not of what follows the pointer.
        self.plot.capturing = true;
        ctx.request_repaint();
    }

    /// Writes the image that waits for this picture of the screen.
    fn finish_image_export(&mut self, screen: &ColorImage) {
        let Some(export) = self.image_export.take() else {
            return;
        };
        self.plot.capturing = false;
        let written = File::create(&export.path).and_then(|file| {
            let mut out = BufWriter::new(file);
            plot_pane::write_png(screen, export.area, export.pixels_per_point, &mut out)?;
            out.flush()
        });
        self.report_export(&export.path, written);
    }

    /// Says how an export went: success in the status bar, failure in a dialog naming the file
    /// and the reason (spec 003, FR-035).
    fn report_export(&mut self, path: &Path, written: std::io::Result<()>) {
        match written {
            Ok(()) => self.status_message = Some(format!("Exported {}", path.display())),
            Err(e) => {
                self.status_message = None;
                self.dialog = Some(Dialog::Error {
                    title: "Cannot export".to_owned(),
                    message: format!("{}: {e}", path.display()),
                });
            }
        }
    }
}
