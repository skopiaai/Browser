/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Connects the operating system's event loop (via `winit`) to the [`Browser`].
//!
//! winit calls the methods below when something happens: the app started, a
//! window event arrived (mouse, keyboard, resize...), or Servo woke us up
//! because it has new work for us.

use log::warn;
use url::Url;
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoopProxy};
use winit::window::WindowId;

use crate::browser::Browser;

/// Sent through the event loop when Servo has work to do.
#[derive(Debug)]
pub struct WakeUp;

pub struct App {
    proxy: EventLoopProxy<WakeUp>,
    start_url: Url,
    /// Created once the event loop is running (see `resumed`).
    browser: Option<Browser>,
}

impl App {
    pub fn new(proxy: EventLoopProxy<WakeUp>, start_url: Url) -> Self {
        Self {
            proxy,
            start_url,
            browser: None,
        }
    }
}

impl ApplicationHandler<WakeUp> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.browser.is_none() {
            let waker = Box::new(Waker(self.proxy.clone()));
            self.browser = Some(Browser::new(event_loop, waker, self.start_url.clone()));
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, _event: WakeUp) {
        if let Some(browser) = &mut self.browser {
            browser.spin_engine();
            if browser.should_exit() {
                event_loop.exit();
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        if let Some(browser) = &mut self.browser {
            browser.handle_window_event(event);
            browser.spin_engine();
            if browser.should_exit() {
                event_loop.exit();
            }
        }
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        // Shut the engine down cleanly while the window still exists.
        self.browser = None;
    }
}

/// Servo runs on many threads. When one of them has something for the main
/// thread, it calls `wake()`, which posts a [`WakeUp`] event to the event loop.
struct Waker(EventLoopProxy<WakeUp>);

impl servo::EventLoopWaker for Waker {
    fn clone_box(&self) -> Box<dyn servo::EventLoopWaker> {
        Box::new(Waker(self.0.clone()))
    }

    fn wake(&self) {
        if let Err(error) = self.0.send_event(WakeUp) {
            warn!("Failed to wake the event loop: {error}");
        }
    }
}
