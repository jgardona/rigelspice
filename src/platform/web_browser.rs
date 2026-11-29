//! The web browser behind a trait, so tests can inject a fake (feature 006, research R6).

use std::error::Error;
use std::fmt;

/// Why an address could not be opened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BrowserError(String);

impl BrowserError {
    /// An error with this reason.
    pub fn new(reason: impl Into<String>) -> Self {
        Self(reason.into())
    }
}

impl fmt::Display for BrowserError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Error for BrowserError {}

/// Shows web pages to the user.
pub trait WebBrowser {
    /// Opens `url` in a web browser.
    ///
    /// # Errors
    ///
    /// Returns an error when no browser is found or it cannot be started. A browser that starts
    /// and fails later goes unnoticed.
    fn open(&mut self, url: &str) -> Result<(), BrowserError>;
}

/// The browser of the desktop.
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemBrowser;

impl WebBrowser for SystemBrowser {
    fn open(&mut self, url: &str) -> Result<(), BrowserError> {
        webbrowser::open(url).map_err(|e| BrowserError::new(e.to_string()))
    }
}

/// The browser of a host that offers none.
#[derive(Clone, Copy, Debug, Default)]
pub struct UnavailableBrowser;

impl WebBrowser for UnavailableBrowser {
    fn open(&mut self, _url: &str) -> Result<(), BrowserError> {
        Err(BrowserError::new("no web browser is available"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_unavailable_browser_says_why_it_fails() {
        let error = UnavailableBrowser
            .open("https://example.org")
            .expect_err("never opens");
        assert_eq!(error.to_string(), "no web browser is available");
    }
}
