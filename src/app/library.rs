//! The component model library of the application: read once, away from the interface (feature
//! 010, research R11).

use std::sync::{Arc, OnceLock};
use std::thread;

use eframe::egui;
use rigelspice_core::library::ModelLibrary;

/// What reading the library gave.
type Read = Result<Arc<ModelLibrary>, String>;

/// The built-in library, read once however many applications a process holds.
static BUNDLED: OnceLock<Read> = OnceLock::new();

/// The library an application offers parts from, which is filled once it has been read.
#[derive(Clone, Debug)]
pub struct LibraryHandle {
    slot: Arc<OnceLock<Read>>,
    /// Whether the built-in library still has to be asked for.
    pending: bool,
}

impl LibraryHandle {
    /// The library built into the program; it is read once [`Self::start`] is called.
    pub fn bundled() -> Self {
        Self {
            slot: Arc::default(),
            pending: true,
        }
    }

    /// A library that is there already.
    pub fn fixed(library: ModelLibrary) -> Self {
        Self {
            slot: Arc::new(OnceLock::from(Ok(Arc::new(library)))),
            pending: false,
        }
    }

    /// A library that never arrives, as the interface sees one that is still being read.
    pub fn never() -> Self {
        Self {
            slot: Arc::default(),
            pending: false,
        }
    }

    /// Starts reading the built-in library on another thread, which repaints `ctx` when done.
    /// Later calls do nothing.
    pub fn start(&mut self, ctx: &egui::Context) {
        if !std::mem::take(&mut self.pending) {
            return;
        }
        let slot = Arc::clone(&self.slot);
        let ctx = ctx.clone();
        let read = move || {
            let result = BUNDLED.get_or_init(|| {
                ModelLibrary::bundled()
                    .map(Arc::new)
                    .map_err(|e| e.to_string())
            });
            // Only this thread fills the slot.
            let _ = slot.set(result.clone());
            ctx.request_repaint();
        };
        if let Err(e) = thread::Builder::new()
            .name("model-library".to_owned())
            .spawn(read)
        {
            let _ = self.slot.set(Err(e.to_string()));
        }
    }

    /// The library, once it has been read.
    pub fn get(&self) -> Option<&ModelLibrary> {
        self.slot.get()?.as_deref().ok()
    }

    /// Why the library could not be read.
    pub fn error(&self) -> Option<&str> {
        self.slot.get()?.as_ref().err().map(String::as_str)
    }
}
