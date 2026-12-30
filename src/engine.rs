/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! How Servo (the web engine) talks back to us.
//!
//! Servo calls methods on a [`WebViewDelegate`] whenever something happens in a
//! page: the title changed, a new frame is ready to be painted, the page wants
//! to open a popup, show an `alert()`, and so on.
//!
//! To keep things simple and avoid borrowing headaches, the delegate does not act
//! on these notifications directly. It only records them:
//!
//! * cheap things (e.g. "the title changed") just set the `needs_redraw` flag;
//! * things that need handling are queued as [`EngineEvent`]s, which
//!   `Browser::handle_engine_events` (in `browser.rs`) processes afterwards.

use euclid::Scale;
use log::{error, info, warn};
use servo::Notification;
use servo::{
    ConsoleLogLevel, CreateNewWebViewRequest, Cursor, DeviceIndependentPixel, DevicePixel,
    EmbedderControl, EmbedderControlId, LoadStatus, OffscreenRenderingContext, PermissionRequest,
    WebView, WebViewDelegate,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use url::Url;

/// Something the page asked for that the browser needs to act on.
pub enum EngineEvent {
    /// A page opened a new tab or popup (`window.open()`, `target="_blank"` links...).
    OpenTab(WebView),
    /// A page closed itself with `window.close()`.
    CloseTab(WebView),
    /// The page wants a UI element from us: an `alert()`, a `<select>` dropdown, etc.
    ShowControl(WebView, Box<EmbedderControl>),
    /// A UI element requested earlier is no longer needed.
    HideControl(EmbedderControlId),
    /// The page asks for a permission (camera, notifications, ...).
    Permission(WebView, PermissionRequest),
    /// The mouse cursor should change (e.g. to a hand over links).
    CursorChanged(WebView, Cursor),
    /// The page entered or left fullscreen (e.g. a video player).
    Fullscreen(bool),
}

pub struct EngineDelegate {
    /// Where web pages are drawn. Needed to create new tabs for popups.
    rendering_context: Rc<OffscreenRenderingContext>,
    /// The display's pixel density, also needed for new tabs.
    pub hidpi_scale: Cell<Scale<f32, DeviceIndependentPixel, DevicePixel>>,
    /// Set when the window should be redrawn (new page content, new title, ...).
    pub needs_redraw: Cell<bool>,
    /// Notifications that the browser must act on. See [`EngineEvent`].
    pub events: RefCell<Vec<EngineEvent>>,
}

impl EngineDelegate {
    pub fn new(
        rendering_context: Rc<OffscreenRenderingContext>,
        hidpi_scale: Scale<f32, DeviceIndependentPixel, DevicePixel>,
    ) -> Self {
        Self {
            rendering_context,
            hidpi_scale: Cell::new(hidpi_scale),
            needs_redraw: Cell::new(true),
            events: RefCell::default(),
        }
    }

    pub fn take_events(&self) -> Vec<EngineEvent> {
        std::mem::take(&mut *self.events.borrow_mut())
    }

    fn push(&self, event: EngineEvent) {
        self.events.borrow_mut().push(event);
        self.needs_redraw.set(true);
    }

    fn redraw(&self) {
        self.needs_redraw.set(true);
    }
}

impl WebViewDelegate for EngineDelegate {
    // ----- Things that only change what the toolbar shows: just redraw. -----

    fn show_notification(&self, webview: WebView, notification: Notification) {
        let site = webview
            .url()
            .map(|url| url.origin().ascii_serialization())
            .unwrap_or_else(|| "unknown website".to_string());

        let result = notify_rust::Notification::new()
            .summary(&notification.title)
            .body(&format!("{}\n{}", notification.body, site))
            .show();

        if let Err(error) = result {
            println!("Could not show notification: {error}");
        }
    }
    fn notify_new_frame_ready(&self, _webview: WebView) {
        self.redraw();
    }

    fn notify_url_changed(&self, _webview: WebView, _url: Url) {
        self.redraw();
    }

    fn notify_page_title_changed(&self, _webview: WebView, _title: Option<String>) {
        self.redraw();
    }

    fn notify_load_status_changed(&self, _webview: WebView, _status: LoadStatus) {
        self.redraw();
    }

    fn notify_history_changed(&self, _webview: WebView, _entries: Vec<Url>, _current: usize) {
        self.redraw();
    }

    fn notify_status_text_changed(&self, _webview: WebView, _status: Option<String>) {
        self.redraw();
    }

    fn notify_favicon_changed(&self, _webview: WebView) {
        self.redraw();
    }

    // ----- Things the browser must act on: queue an event. -----

    fn request_create_new(&self, parent: WebView, request: CreateNewWebViewRequest) {
        // The new WebView must be created right away, inside this callback.
        let webview = request
            .builder(self.rendering_context.clone())
            .hidpi_scale_factor(self.hidpi_scale.get())
            .delegate(parent.delegate())
            .build();
        self.push(EngineEvent::OpenTab(webview));
    }

    fn notify_closed(&self, webview: WebView) {
        self.push(EngineEvent::CloseTab(webview));
    }

    fn show_embedder_control(&self, webview: WebView, control: EmbedderControl) {
        self.push(EngineEvent::ShowControl(webview, Box::new(control)));
    }

    fn hide_embedder_control(&self, _webview: WebView, control_id: EmbedderControlId) {
        self.push(EngineEvent::HideControl(control_id));
    }

    fn request_permission(&self, webview: WebView, request: PermissionRequest) {
        self.push(EngineEvent::Permission(webview, request));
    }

    fn notify_cursor_changed(&self, webview: WebView, cursor: Cursor) {
        self.push(EngineEvent::CursorChanged(webview, cursor));
    }

    fn notify_fullscreen_state_changed(&self, _webview: WebView, fullscreen: bool) {
        self.push(EngineEvent::Fullscreen(fullscreen));
    }

    // ----- Diagnostics: write to the terminal. Run with RUST_LOG=info to see them. -----

    fn notify_crashed(&self, webview: WebView, reason: String, _backtrace: Option<String>) {
        error!(
            "Page {:?} crashed: {reason}",
            webview.url().map(|u| u.to_string())
        );
        self.redraw();
    }

    fn show_console_message(&self, _webview: WebView, level: ConsoleLogLevel, message: String) {
        match level {
            ConsoleLogLevel::Error => warn!("[page console] {message}"),
            _ => info!("[page console] {message}"),
        }
    }
}
