/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Settings that are easy to change.
//!
//! 👋 Good first place to start! Want to rename the browser, change the
//! default search engine or the window size? It all lives here.

/// The name shown in the window title and on the start page.
pub const APP_NAME: &str = "Skopia Browser";

/// The page opened when the browser starts and for every new tab.
/// `browser:newtab` is served by `src/internal_pages.rs` from `resources/newtab.html`.
pub const HOME_PAGE: &str = "browser:newtab";

/// The URL scheme used for the browser's own built-in pages (e.g. `browser:newtab`).
pub const INTERNAL_SCHEME: &str = "browser";

/// A search engine: a display name and a URL template where `{}` is replaced by
/// the (URL-encoded) search terms.
pub struct SearchEngine {
    pub name: &'static str,
    pub url_template: &'static str,
}

/// The search engine used when the address bar input is not a web address.
///
/// We default to DuckDuckGo because it does not track or profile users.
pub const SEARCH_ENGINE: SearchEngine = SearchEngine {
    name: "DuckDuckGo",
    url_template: "https://duckduckgo.com/?q={}",
};

// Other engines you could switch to:
//
// pub const SEARCH_ENGINE: SearchEngine = SearchEngine {
//     name: "Startpage",
//     url_template: "https://www.startpage.com/do/search?q={}",
// };
//
// pub const SEARCH_ENGINE: SearchEngine = SearchEngine {
//     name: "Google",
//     url_template: "https://www.google.com/search?q={}",
// };

/// Initial size of the browser window, in logical (DPI-independent) pixels.
pub const DEFAULT_WINDOW_SIZE: (f64, f64) = (1200.0, 800.0);

/// The window can't be made smaller than this.
pub const MIN_WINDOW_SIZE: (f64, f64) = (480.0, 320.0);

/// How many pixels one "line" of mouse-wheel scrolling moves the page.
pub const SCROLL_LINE_HEIGHT: f32 = 38.0;

/// Page zoom limits and step used by Ctrl/Cmd + `+` / `-`.
pub const ZOOM_STEP: f32 = 0.1;
pub const MIN_ZOOM: f32 = 0.3;
pub const MAX_ZOOM: f32 = 5.0;
