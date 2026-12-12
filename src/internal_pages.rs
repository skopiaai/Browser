/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! Built-in pages such as `browser:newtab`.
//!
//! Servo lets us register our own URL scheme. When a page with that scheme is
//! requested, Servo calls [`InternalPages::load`] and we answer with HTML that
//! is compiled into the program (so there are no extra files to ship).
//!
//! To add a page: create `resources/<name>.html` and add a line to [`page_for_path`].

use std::future::Future;
use std::pin::Pin;

use http::HeaderValue;
use http::header::CONTENT_TYPE;
use servo::protocol_handler::{
    DoneChannel, FetchContext, NetworkError, ProtocolHandler, Request, ResourceFetchTiming,
    Response, ResponseBody,
};

use crate::config::{APP_NAME, SEARCH_ENGINE};

/// Returns the HTML for `browser:<path>`, or `None` if there is no such page.
fn page_for_path(path: &str) -> Option<String> {
    let template = match path {
        "newtab" => include_str!("../resources/newtab.html"),
        "about" => include_str!("../resources/about.html"),
        _ => return None,
    };
    // Very small templating: replace a few placeholders with values from `config.rs`.
    let search_action = SEARCH_ENGINE
        .url_template
        .split('?')
        .next()
        .unwrap_or(SEARCH_ENGINE.url_template);
    Some(
        template
            .replace("{{APP_NAME}}", APP_NAME)
            .replace("{{SEARCH_ENGINE}}", SEARCH_ENGINE.name)
            .replace("{{SEARCH_ACTION}}", search_action)
            .replace("{{VERSION}}", env!("CARGO_PKG_VERSION")),
    )
}

#[derive(Default)]
pub struct InternalPages;

impl ProtocolHandler for InternalPages {
    fn load<'a>(
        &'a self,
        request: &'a mut Request,
        _done_chan: &mut DoneChannel,
        _context: &FetchContext,
    ) -> Pin<Box<dyn Future<Output = Response> + Send + 'a>> {
        let url = request.current_url();
        let response = match page_for_path(url.path()) {
            Some(html) => {
                let mut response =
                    Response::new(url, ResourceFetchTiming::new(request.timing_type()));
                response.headers.insert(
                    CONTENT_TYPE,
                    HeaderValue::from_static("text/html; charset=utf-8"),
                );
                *response.body.lock() = ResponseBody::Done(html.into_bytes());
                response
            }
            None => Response::network_error(NetworkError::ResourceLoadError(format!(
                "No built-in page called '{}'",
                url.path()
            ))),
        };
        Box::pin(std::future::ready(response))
    }
}

#[cfg(test)]
mod tests {
    use super::page_for_path;

    #[test]
    fn known_pages_exist_and_placeholders_are_filled() {
        for page in ["newtab", "about"] {
            let html = page_for_path(page).expect("page should exist");
            assert!(!html.contains("{{"), "unfilled placeholder in {page}.html");
        }
        assert!(page_for_path("does-not-exist").is_none());
    }
}
