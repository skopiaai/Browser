/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Skopia Browser: a small web browser built on the Servo engine.
//!
//! Where to find things:
//!
//! | File                  | What it does                                            |
//! |-----------------------|---------------------------------------------------------|
//! | `config.rs`           | Name, home page, search engine, window size             |
//! | `app.rs`              | Starts up and receives events from the OS               |
//! | `browser.rs`          | The window: tabs, input routing, drawing                |
//! | `toolbar.rs`          | Tab strip + back/forward/reload + address bar (egui)   |
//! | `dialogs.rs`          | alert()/confirm()/prompt(), <select>, permissions       |
//! | `engine.rs`           | Receives notifications from Servo                       |
//! | `omnibox.rs`          | Turns address-bar text into a URL or a search           |
//! | `tabs.rs`             | The ordered list of tabs                                |
//! | `internal_pages.rs`   | Built-in pages like `browser:newtab`                    |
//! | `keyboard.rs`         | Translates key codes for Servo                          |
//!
//! Usage: `skopia-browser [URL or search terms]`

// On Windows, don't open a console window next to the browser in release builds.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod browser;
mod config;
mod dialogs;
mod engine;
mod internal_pages;
mod keyboard;
mod omnibox;
mod tabs;
mod toolbar;

use url::Url;
use winit::event_loop::EventLoop;

fn main() {
    // Servo uses `rustls` for HTTPS; tell it which cryptography library to use.
    rustls::crypto::aws_lc_rs::default_provider()
        .install_default()
        .expect("Failed to install the TLS crypto provider");

    // An optional URL (or search) can be passed on the command line.
    let args: Vec<String> = std::env::args().skip(1).collect();
    let start_url = omnibox::resolve_input(&args.join(" "), config::SEARCH_ENGINE.url_template)
        .unwrap_or_else(|| Url::parse(config::HOME_PAGE).expect("HOME_PAGE should be a valid URL"));

    let event_loop = EventLoop::<app::WakeUp>::with_user_event()
        .build()
        .expect("Failed to start the event loop");
    let mut app = app::App::new(event_loop.create_proxy(), start_url);
    event_loop.run_app(&mut app).expect("Event loop failed");
}
