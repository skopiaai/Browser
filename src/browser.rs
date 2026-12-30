/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! The browser window: it owns the web engine, the tabs and the toolbar, and
//! routes mouse/keyboard input to the right place.
//!
//! How a frame is drawn (see [`Browser::redraw`]):
//!
//! 1. egui lays out the toolbar (`toolbar.rs`) and any dialogs (`dialogs.rs`).
//! 2. Servo paints the active tab's web page into an off-screen buffer that is
//!    exactly the size of the area below the toolbar.
//! 3. egui draws everything to the window, copying the page buffer into place.

use std::rc::Rc;

use dpi::PhysicalSize;
use egui_glow::{CallbackFn, EguiGlow};
use euclid::{Point2D, Rect, Scale, Size2D};
use log::warn;
use servo::protocol_handler::ProtocolRegistry;
use servo::{
    Cursor, DeviceIndependentPixel, DevicePixel, DevicePoint, EventLoopWaker, InputEvent, Key,
    KeyboardEvent, LoadStatus, Modifiers, MouseButton as ServoMouseButton, MouseButtonAction,
    MouseButtonEvent, MouseLeftViewportEvent, MouseMoveEvent, NamedKey, OffscreenRenderingContext,
    Preferences, RenderingContext, Servo, ServoBuilder, Theme, WebView, WebViewBuilder, WheelDelta,
    WheelEvent, WheelMode, WindowRenderingContext,
};
use url::Url;
use winit::dpi::{LogicalSize, PhysicalPosition};
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::keyboard::ModifiersState;
use winit::raw_window_handle::{HasDisplayHandle, HasWindowHandle};
use winit::window::{CursorIcon, Fullscreen, Window};

use crate::config::{
    self, APP_NAME, HOME_PAGE, MAX_ZOOM, MIN_ZOOM, SCROLL_LINE_HEIGHT, SEARCH_ENGINE, ZOOM_STEP,
};
use crate::dialogs::Dialogs;
use crate::engine::{EngineDelegate, EngineEvent};
use crate::internal_pages::InternalPages;
use crate::keyboard::{
    CMD_OR_CONTROL, keyboard_event_from_winit, keyboard_modifiers_from_winit_modifiers,
};
use crate::omnibox;
use crate::tabs::TabList;
use crate::toolbar::{self, TabInfo, ToolbarModel, ToolbarState, UiAction};

pub struct Browser {
    // NOTE: Rust drops fields from top to bottom. The GUI, tabs and engine must go
    // before the rendering contexts, which must go before the window.
    egui: EguiGlow,
    dialogs: Dialogs,
    tabs: TabList<WebView>,
    servo: Servo,
    delegate: Rc<EngineDelegate>,
    /// Web pages are painted here first...
    page_context: Rc<OffscreenRenderingContext>,
    /// ...and then copied, together with the toolbar, onto the window.
    window_context: Rc<WindowRenderingContext>,
    window: Window,

    toolbar: ToolbarState,
    modifiers: ModifiersState,
    /// Last known mouse position in window pixels.
    mouse_position: Option<PhysicalPosition<f64>>,
    /// Was the mouse over the web page (rather than the toolbar) last time it moved?
    mouse_over_page: bool,
    fullscreen: bool,
    last_title: String,
    exit_requested: bool,
}

impl Browser {
    pub fn new(
        //Its job is to initialise all the components we just saw.
        event_loop: &ActiveEventLoop,
        waker: Box<dyn EventLoopWaker>,
        start_url: Url,
    ) -> Self {
        // 1. Create the native window.
        let (width, height) = config::DEFAULT_WINDOW_SIZE;
        let (min_width, min_height) = config::MIN_WINDOW_SIZE;
        let attributes = Window::default_attributes()
            .with_title(APP_NAME)
            .with_inner_size(LogicalSize::new(width, height))
            .with_min_inner_size(LogicalSize::new(min_width, min_height));
        let window = event_loop
            .create_window(attributes)
            .expect("Failed to create window");

        // 2. Set up OpenGL rendering for the window, plus an off-screen buffer for pages.
        let display_handle = event_loop.display_handle().expect("No display handle");
        let window_handle = window.window_handle().expect("No window handle");
        let inner_size = window.inner_size();
        let window_context = Rc::new(
            WindowRenderingContext::new(display_handle, window_handle, inner_size)
                .expect("Could not create an OpenGL context for the window"),
        );
        window_context
            .make_current()
            .expect("Could not make OpenGL context current");
        let page_context = Rc::new(window_context.offscreen_context(inner_size));

        // 3. Set up egui, which draws the toolbar, using the same OpenGL context.
        let egui = EguiGlow::new(event_loop, page_context.glow_gl_api(), None, None, false);
        egui.egui_ctx.options_mut(|options| {
            options.zoom_with_keyboard = false; // We handle Ctrl +/- ourselves (page zoom).
            options.fallback_theme = egui::Theme::Light;
        });

        // 4. Start the Servo web engine, with our built-in `browser:` pages.
        let mut protocols = ProtocolRegistry::default();
        if let Err(error) = protocols.register(config::INTERNAL_SCHEME, InternalPages) {
            warn!("Could not register built-in pages: {error:?}");
        }
        let preferences = Preferences {
            dom_notification_enabled: true,
            ..Default::default()
        };

        let servo = ServoBuilder::default()
            .preferences(preferences)
            .protocol_registry(protocols)
            .event_loop_waker(waker)
            .build();
        servo.setup_logging();
        let delegate = Rc::new(EngineDelegate::new(
            page_context.clone(),
            hidpi_scale(&window),
        ));

        let mut browser = Self {
            egui,
            dialogs: Dialogs::default(),
            tabs: TabList::new(),
            servo,
            delegate,
            page_context,
            window_context,
            window,
            toolbar: ToolbarState::default(),
            modifiers: ModifiersState::empty(),
            mouse_position: None,
            mouse_over_page: false,
            fullscreen: false,
            last_title: String::new(),
            exit_requested: false,
        };
        browser.toolbar.focus_location = start_url.as_str() == HOME_PAGE;
        browser.open_tab(start_url);
        browser
    }

    /// True once the user asked to quit or closed the last tab.
    pub fn should_exit(&self) -> bool {
        self.exit_requested
    }

    // ------------------------------------------------------------------
    // Tabs
    // ------------------------------------------------------------------

    pub fn open_tab(&mut self, url: Url) {
        let webview = WebViewBuilder::new(&self.servo, self.page_context.clone())
            .url(url)
            .hidpi_scale_factor(hidpi_scale(&self.window))
            .delegate(self.delegate.clone())
            .build();
        self.add_tab(webview);
    }

    fn add_tab(&mut self, webview: WebView) {
        webview.notify_theme_change(self.theme());
        self.tabs.push_and_activate(webview);
        self.on_active_tab_changed();
    }

    fn close_tab(&mut self, index: usize) {
        if let Some(webview) = self.tabs.remove(index) {
            // Dropping our handle to the WebView closes the page.
            self.dialogs.close_all_for(webview.id());
        }
        if self.tabs.is_empty() {
            self.exit_requested = true;
        } else {
            self.on_active_tab_changed();
        }
    }

    fn activate_tab(&mut self, index: usize) {
        self.tabs.activate(index);
        self.on_active_tab_changed();
    }

    /// Show the active tab, hide the others, and refresh the toolbar.
    fn on_active_tab_changed(&mut self) {
        let active_index = self.tabs.active_index();
        for (index, webview) in self.tabs.iter().enumerate() {
            let active = index == active_index;
            webview.set_focused(active);
            if active {
                webview.show();
            } else {
                webview.hide();
            }
        }
        self.toolbar.location_dirty = false;
        self.window.request_redraw();
    }

    fn active_tab(&self) -> Option<WebView> {
        self.tabs.active().cloned()
    }

    /// URL of the active tab as shown in the address bar (empty for the start page).
    fn active_url(&self) -> String {
        match self.active_tab().and_then(|webview| webview.url()) {
            Some(url) if url.as_str() == HOME_PAGE => String::new(),
            Some(url) => url.to_string(),
            None => String::new(),
        }
    }

    // ------------------------------------------------------------------
    // Engine
    // ------------------------------------------------------------------

    /// Let Servo do its work, then react to whatever it told us.
    /// Called whenever Servo wakes us up and after every window event.
    pub fn spin_engine(&mut self) {
        self.servo.spin_event_loop();

        for event in self.delegate.take_events() {
            match event {
                EngineEvent::OpenTab(webview) => self.add_tab(webview),
                EngineEvent::CloseTab(webview) => {
                    if let Some(index) = self.tabs.index_of(&webview) {
                        self.close_tab(index);
                    }
                }
                EngineEvent::ShowControl(webview, control) => {
                    // Unsupported controls are dropped here, which cancels them.
                    if !self.dialogs.show_control(webview.id(), *control) {
                        log::debug!("Ignored a page control that isn't implemented yet");
                    }
                }
                EngineEvent::HideControl(control_id) => self.dialogs.hide_control(control_id),
                EngineEvent::Permission(webview, request) => {
                    self.dialogs
                        .show_permission(webview.id(), webview.url(), request)
                }
                EngineEvent::CursorChanged(webview, cursor) => {
                    if self.mouse_over_page && self.tabs.active() == Some(&webview) {
                        self.set_cursor(cursor);
                    }
                }
                EngineEvent::Fullscreen(fullscreen) => {
                    self.fullscreen = fullscreen;
                    self.window
                        .set_fullscreen(fullscreen.then_some(Fullscreen::Borderless(None)));
                }
            }
        }

        if self.delegate.needs_redraw.take() {
            self.window.request_redraw();
        }
    }

    // ------------------------------------------------------------------
    // Toolbar actions & keyboard shortcuts
    // ------------------------------------------------------------------

    fn perform(&mut self, action: UiAction) {
        let active = self.active_tab();
        match action {
            UiAction::Back => {
                if let Some(webview) = active {
                    webview.go_back(1);
                }
            }
            UiAction::Forward => {
                if let Some(webview) = active {
                    webview.go_forward(1);
                }
            }
            UiAction::Reload => {
                if let Some(webview) = active {
                    webview.reload();
                }
            }
            UiAction::Home => self.load_in_active_tab(home_url()),
            UiAction::Navigate(input) => {
                if let Some(url) = omnibox::resolve_input(&input, SEARCH_ENGINE.url_template) {
                    self.load_in_active_tab(url);
                }
            }
            UiAction::NewTab => {
                self.open_tab(home_url());
                // Put the cursor straight in the address bar, ready to type.
                self.toolbar.focus_location = true;
            }
            UiAction::ActivateTab(index) => self.activate_tab(index),
            UiAction::CloseTab(index) => self.close_tab(index),
        }
        self.window.request_redraw();
    }

    fn load_in_active_tab(&mut self, url: Url) {
        match self.active_tab() {
            Some(webview) => {
                webview.load(url);
                // Give keyboard focus back to the page.
                self.egui
                    .egui_ctx
                    .memory_mut(|memory| memory.stop_text_input());
            }
            None => self.open_tab(url),
        }
    }

    /// Browser-wide keyboard shortcuts. They work even when the page has focus.
    /// Returns `true` if the key was a shortcut (and so should not go to the page).
    fn handle_shortcut(&mut self, event: &KeyboardEvent) -> bool {
        let key = &event.event.key;
        let modifiers = event.event.modifiers;
        let cmd = modifiers.contains(CMD_OR_CONTROL);
        let shift = modifiers.contains(Modifiers::SHIFT);
        let alt = modifiers.contains(Modifiers::ALT);
        let ctrl = modifiers.contains(Modifiers::CONTROL);
        let character = match key {
            Key::Character(text) => text.to_lowercase(),
            _ => String::new(),
        };
        let named = |name: NamedKey| matches!(key, Key::Named(n) if *n == name);

        if cmd && !alt {
            match character.as_str() {
                "l" => self.toolbar.focus_location = true,
                "t" => self.perform(UiAction::NewTab),
                "w" => self.perform(UiAction::CloseTab(self.tabs.active_index())),
                "r" => self.perform(UiAction::Reload),
                "q" => self.exit_requested = true,
                "=" | "+" => self.zoom_by(ZOOM_STEP),
                "-" => self.zoom_by(-ZOOM_STEP),
                "0" => self.set_zoom(1.0),
                // Ctrl+1..8 select that tab, Ctrl+9 the last tab.
                "9" => self.activate_tab(self.tabs.len().saturating_sub(1)),
                digit @ ("1" | "2" | "3" | "4" | "5" | "6" | "7" | "8") => {
                    self.activate_tab(digit.parse::<usize>().unwrap() - 1)
                }
                "[" if cfg!(target_os = "macos") => self.perform(UiAction::Back),
                "]" if cfg!(target_os = "macos") => self.perform(UiAction::Forward),
                _ => return self.handle_tab_switch_shortcut(ctrl, shift, &named),
            }
        } else if alt && !cmd && named(NamedKey::ArrowLeft) {
            self.perform(UiAction::Back);
        } else if alt && !cmd && named(NamedKey::ArrowRight) {
            self.perform(UiAction::Forward);
        } else if named(NamedKey::F5) {
            self.perform(UiAction::Reload);
        } else if named(NamedKey::F6) {
            self.toolbar.focus_location = true;
        } else if named(NamedKey::Escape) && self.fullscreen {
            if let Some(webview) = self.active_tab() {
                webview.exit_fullscreen();
            }
        } else {
            return self.handle_tab_switch_shortcut(ctrl, shift, &named);
        }
        self.window.request_redraw();
        true
    }

    /// Ctrl+Tab / Ctrl+Shift+Tab and Ctrl+PageDown / Ctrl+PageUp (Ctrl on every platform).
    fn handle_tab_switch_shortcut(
        &mut self,
        ctrl: bool,
        shift: bool,
        named: &dyn Fn(NamedKey) -> bool,
    ) -> bool {
        if !ctrl {
            return false;
        }
        if (named(NamedKey::Tab) && !shift) || named(NamedKey::PageDown) {
            self.tabs.activate_next();
        } else if (named(NamedKey::Tab) && shift) || named(NamedKey::PageUp) {
            self.tabs.activate_previous();
        } else {
            return false;
        }
        self.on_active_tab_changed();
        true
    }

    fn zoom_by(&mut self, delta: f32) {
        if let Some(webview) = self.active_tab() {
            self.set_zoom(webview.page_zoom() + delta);
        }
    }

    fn set_zoom(&mut self, zoom: f32) {
        if let Some(webview) = self.active_tab() {
            webview.set_page_zoom(zoom.clamp(MIN_ZOOM, MAX_ZOOM));
        }
    }

    // ------------------------------------------------------------------
    // Window events (mouse, keyboard, resizing, ...)
    // ------------------------------------------------------------------

    pub fn handle_window_event(&mut self, event: WindowEvent) {
        match &event {
            WindowEvent::RedrawRequested => {
                self.redraw();
                return;
            }
            WindowEvent::CloseRequested => {
                self.exit_requested = true;
                return;
            }
            WindowEvent::Resized(size) => {
                self.window_context.resize(*size);
                self.window.request_redraw();
            }
            WindowEvent::ScaleFactorChanged { .. } => {
                let scale = hidpi_scale(&self.window);
                self.delegate.hidpi_scale.set(scale);
                for webview in self.tabs.iter() {
                    webview.set_hidpi_scale_factor(scale);
                }
            }
            WindowEvent::ModifiersChanged(modifiers) => self.modifiers = modifiers.state(),
            WindowEvent::Focused(focused) => {
                if let Some(webview) = self.active_tab() {
                    webview.set_focused(*focused);
                }
            }
            WindowEvent::ThemeChanged(_) => {
                let theme = self.theme();
                for webview in self.tabs.iter() {
                    webview.notify_theme_change(theme);
                }
            }
            WindowEvent::KeyboardInput {
                event: key_event, ..
            } => {
                let keyboard_event = keyboard_event_from_winit(key_event, self.modifiers);
                if key_event.state == ElementState::Pressed && self.handle_shortcut(&keyboard_event)
                {
                    return;
                }
                // Keys go to the toolbar/dialog if it has focus, otherwise to the page.
                if !self.ui_has_keyboard_focus() {
                    if let Some(webview) = self.active_tab() {
                        webview.notify_input_event(InputEvent::Keyboard(keyboard_event));
                    }
                    return;
                }
            }
            _ => {}
        }

        // Let egui see the event (it needs mouse moves even over the page, e.g. to
        // notice clicks outside the address bar).
        let response = self.egui.on_window_event(&self.window, &event);
        if response.repaint {
            self.window.request_redraw();
        }

        self.forward_mouse_event_to_page(&event);
    }

    fn ui_has_keyboard_focus(&self) -> bool {
        self.egui.egui_ctx.egui_wants_keyboard_input() || self.dialog_is_open()
    }

    fn dialog_is_open(&self) -> bool {
        self.active_tab()
            .is_some_and(|webview| self.dialogs.is_showing_for(webview.id()))
    }

    /// Convert a window position into a position on the web page, if it is over the page.
    fn page_point(&self, position: PhysicalPosition<f64>) -> Option<DevicePoint> {
        let toolbar_height = self.toolbar.height * self.egui.egui_ctx.pixels_per_point();
        let point = Point2D::new(position.x as f32, position.y as f32 - toolbar_height);
        let page_size = self.active_tab()?.size();
        let page_rect = Rect::new(Point2D::origin(), page_size);
        page_rect.contains(point).then_some(point)
    }

    fn forward_mouse_event_to_page(&mut self, event: &WindowEvent) {
        let Some(webview) = self.active_tab() else {
            return;
        };

        if let WindowEvent::CursorMoved { position, .. } = event {
            self.mouse_position = Some(*position);
        }
        let point = self
            .mouse_position
            .and_then(|position| self.page_point(position))
            .filter(|_| !self.dialog_is_open());

        match (event, point) {
            (WindowEvent::CursorMoved { .. }, Some(point)) => {
                if !self.mouse_over_page {
                    self.set_cursor(webview.cursor());
                }
                self.mouse_over_page = true;
                webview
                    .notify_input_event(InputEvent::MouseMove(MouseMoveEvent::new(point.into())));
            }
            (WindowEvent::CursorMoved { .. } | WindowEvent::CursorLeft { .. }, _) => {
                if self.mouse_over_page {
                    self.mouse_over_page = false;
                    webview.notify_input_event(InputEvent::MouseLeftViewport(
                        MouseLeftViewportEvent::default(),
                    ));
                }
            }
            // The "back" and "forward" buttons found on some mice.
            (
                WindowEvent::MouseInput {
                    state: ElementState::Pressed,
                    button: MouseButton::Back,
                    ..
                },
                _,
            ) => self.perform(UiAction::Back),
            (
                WindowEvent::MouseInput {
                    state: ElementState::Pressed,
                    button: MouseButton::Forward,
                    ..
                },
                _,
            ) => self.perform(UiAction::Forward),
            (WindowEvent::MouseInput { state, button, .. }, Some(point)) => {
                let button = match button {
                    MouseButton::Left => ServoMouseButton::Primary,
                    MouseButton::Right => ServoMouseButton::Secondary,
                    MouseButton::Middle => ServoMouseButton::Auxiliary,
                    MouseButton::Back => ServoMouseButton::Back,
                    MouseButton::Forward => ServoMouseButton::Forward,
                    MouseButton::Other(value) => ServoMouseButton::Other(*value),
                };
                let action = match state {
                    ElementState::Pressed => MouseButtonAction::Down,
                    ElementState::Released => MouseButtonAction::Up,
                };
                webview.notify_input_event(InputEvent::MouseButton(MouseButtonEvent::new(
                    action,
                    button,
                    point.into(),
                )));
            }
            (WindowEvent::MouseWheel { delta, .. }, Some(point)) => {
                let (x, y) = match delta {
                    MouseScrollDelta::LineDelta(x, y) => (
                        (x * SCROLL_LINE_HEIGHT) as f64,
                        (y * SCROLL_LINE_HEIGHT) as f64,
                    ),
                    MouseScrollDelta::PixelDelta(delta) => (delta.x, delta.y),
                };
                let delta = WheelDelta {
                    x,
                    y,
                    z: 0.0,
                    mode: WheelMode::DeltaPixel,
                };
                let modifiers = keyboard_modifiers_from_winit_modifiers(self.modifiers);
                webview.notify_input_event(InputEvent::Wheel(WheelEvent::new(
                    delta,
                    point.into(),
                    modifiers,
                )));
            }
            (WindowEvent::DroppedFile(path), _) => {
                if let Ok(url) = Url::from_file_path(path) {
                    webview.load(url);
                }
            }
            _ => {}
        }
    }

    // ------------------------------------------------------------------
    // Drawing
    // ------------------------------------------------------------------

    fn toolbar_model(&self) -> ToolbarModel {
        let tabs = self
            .tabs
            .iter()
            .map(|webview| TabInfo {
                title: tab_title(webview),
                loading: is_loading(webview),
            })
            .collect();
        let active = self.active_tab();
        ToolbarModel {
            tabs,
            active_tab: self.tabs.active_index(),
            url: self.active_url(),
            can_go_back: active.as_ref().is_some_and(|webview| webview.can_go_back()),
            can_go_forward: active
                .as_ref()
                .is_some_and(|webview| webview.can_go_forward()),
            loading: active.as_ref().is_some_and(is_loading),
        }
    }

    fn redraw(&mut self) {
        self.update_window_title();
        let model = self.toolbar_model();
        let active = self.active_tab();
        let fullscreen = self.fullscreen;
        let page_context = self.page_context.clone();
        let Self {
            egui,
            toolbar,
            dialogs,
            window,
            ..
        } = self;

        page_context
            .make_current()
            .expect("Could not make OpenGL context current");
        let mut actions = Vec::new();
        egui.run(window, |ui| {
            if fullscreen {
                toolbar.height = 0.0;
            } else {
                actions = toolbar::show(ui, &model, toolbar);
            }

            // Everything below the toolbar belongs to the web page.
            let page_rect = ui.available_rect_before_wrap();
            let Some(webview) = &active else {
                return;
            };
            dialogs.ui(ui, webview.id(), page_rect);

            // Keep the page exactly as large as the space we have for it.
            let scale = ui.pixels_per_point();
            let size = Size2D::new(page_rect.width() * scale, page_rect.height() * scale).floor();
            if size != webview.size() && size.width > 0.0 && size.height > 0.0 {
                webview.resize(PhysicalSize::new(size.width as u32, size.height as u32));
            }

            // Let Servo paint the page into its buffer...
            page_context
                .make_current()
                .expect("Could not make OpenGL context current");
            webview.paint();
            page_context.present();

            // ...and ask egui to copy that buffer into place when it draws the window.
            if let Some(render_page) = page_context.render_to_parent_callback() {
                ui.layer_painter(egui::LayerId::background())
                    .add(egui::PaintCallback {
                        rect: page_rect,
                        callback: std::sync::Arc::new(CallbackFn::new(move |info, painter| {
                            let clip = info.viewport_in_pixels();
                            let target = Rect::new(
                                Point2D::new(clip.left_px, clip.from_bottom_px),
                                Size2D::new(clip.width_px, clip.height_px),
                            );
                            render_page(painter.gl(), target)
                        })),
                    });
            }
        });

        // Draw the frame to the window.
        page_context
            .make_current()
            .expect("Could not make OpenGL context current");
        page_context.parent_context().prepare_for_rendering();
        egui.paint(window);
        page_context.parent_context().present();

        // Animations in the toolbar (e.g. the loading spinner) need another frame.
        if egui.egui_ctx.has_requested_repaint() {
            window.request_redraw();
        }

        for action in actions {
            self.perform(action);
        }
    }

    fn update_window_title(&mut self) {
        let title = match self.active_tab() {
            Some(webview) => format!("{} — {APP_NAME}", tab_title(&webview)),
            None => APP_NAME.to_string(),
        };
        if title != self.last_title {
            self.window.set_title(&title);
            self.last_title = title;
        }
    }

    fn set_cursor(&self, cursor: Cursor) {
        let icon = match cursor {
            Cursor::None => {
                self.window.set_cursor_visible(false);
                return;
            }
            Cursor::Pointer => CursorIcon::Pointer,
            Cursor::Text => CursorIcon::Text,
            Cursor::Wait => CursorIcon::Wait,
            Cursor::Progress => CursorIcon::Progress,
            Cursor::Crosshair => CursorIcon::Crosshair,
            Cursor::Move => CursorIcon::Move,
            Cursor::NotAllowed => CursorIcon::NotAllowed,
            Cursor::Grab => CursorIcon::Grab,
            Cursor::Grabbing => CursorIcon::Grabbing,
            Cursor::Help => CursorIcon::Help,
            Cursor::EwResize | Cursor::ColResize => CursorIcon::EwResize,
            Cursor::NsResize | Cursor::RowResize => CursorIcon::NsResize,
            _ => CursorIcon::Default,
        };
        self.window.set_cursor(icon);
        self.window.set_cursor_visible(true);
    }

    fn theme(&self) -> Theme {
        match self.window.theme() {
            Some(winit::window::Theme::Dark) => Theme::Dark,
            _ => Theme::Light,
        }
    }
}

impl Drop for Browser {
    fn drop(&mut self) {
        // egui's OpenGL resources must be freed while its context is current.
        let _ = self.page_context.make_current();
        self.egui.destroy();
    }
}

fn home_url() -> Url {
    Url::parse(HOME_PAGE).expect("HOME_PAGE should be a valid URL")
}

fn hidpi_scale(window: &Window) -> Scale<f32, DeviceIndependentPixel, DevicePixel> {
    Scale::new(window.scale_factor() as f32)
}

fn is_loading(webview: &WebView) -> bool {
    matches!(
        webview.load_status(),
        LoadStatus::Started | LoadStatus::HeadParsed
    )
}

fn tab_title(webview: &WebView) -> String {
    match (webview.page_title(), webview.url()) {
        (Some(title), _) if !title.trim().is_empty() => title,
        (_, Some(url)) if url.as_str() == HOME_PAGE => "New Tab".to_string(),
        (_, Some(url)) => url.host_str().unwrap_or(url.as_str()).to_string(),
        _ => "New Tab".to_string(),
    }
}
