/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/. */

//! The "omnibox" logic: turning whatever the user typed in the address bar
//! into a URL to load.
//!
//! * `example.com`            → `https://example.com/`
//! * `https://example.com`    → loaded as-is
//! * `localhost:8080`         → `http://localhost:8080/`
//! * `how do magnets work`    → a search with the configured search engine
//!
//! This module has no dependency on Servo or the UI, so it is easy to unit test:
//! run `cargo test` to try it out.

use url::Url;

/// URL schemes that we will load when the user types them explicitly.
const ALLOWED_SCHEMES: &[&str] = &[
    "http",
    "https",
    "file",
    "data",
    "about",
    crate::config::INTERNAL_SCHEME,
];

/// Work out which URL to load for some address-bar input.
///
/// `search_url_template` must contain `{}`, which is replaced by the
/// URL-encoded search terms. Returns `None` for empty input.
pub fn resolve_input(input: &str, search_url_template: &str) -> Option<Url> {
    let input = input.trim();
    if input.is_empty() {
        return None;
    }

    // 1. Something with a scheme we know, e.g. "https://servo.org" or "browser:newtab".
    if let Ok(url) = Url::parse(input) {
        // Spaces are only allowed in `data:` URLs (e.g. "data:text/html,<p>Hello world</p>").
        let spaces_ok = url.scheme() == "data" || !input.contains(char::is_whitespace);
        if ALLOWED_SCHEMES.contains(&url.scheme()) && spaces_ok {
            return Some(url);
        }
    }

    // 2. Something that looks like a host name, e.g. "servo.org/about" or "localhost:3000".
    if !input.contains(char::is_whitespace) && looks_like_host(input) {
        let scheme = if is_local(input) { "http" } else { "https" };
        if let Ok(url) = Url::parse(&format!("{scheme}://{input}")) {
            return Some(url);
        }
    }

    // 3. Anything else is a search.
    Some(search_url(input, search_url_template))
}

/// Build the search URL for `query`.
pub fn search_url(query: &str, search_url_template: &str) -> Url {
    let encoded: String = url::form_urlencoded::byte_serialize(query.as_bytes()).collect();
    let url = search_url_template.replace("{}", &encoded);
    Url::parse(&url).expect("search URL template should produce a valid URL")
}

/// The part of `input` before any path, query or fragment, without a port.
fn host_part(input: &str) -> &str {
    let end = input.find(['/', '?', '#']).unwrap_or(input.len());
    let host_and_port = &input[..end];
    // Strip a port number such as ":8080".
    match host_and_port.rsplit_once(':') {
        Some((host, port)) if !port.is_empty() && port.chars().all(|c| c.is_ascii_digit()) => host,
        _ => host_and_port,
    }
}

fn is_local(input: &str) -> bool {
    let host = host_part(input);
    host == "localhost" || host.parse::<std::net::Ipv4Addr>().is_ok()
}

fn looks_like_host(input: &str) -> bool {
    let host = host_part(input);
    if host == "localhost" || host.parse::<std::net::Ipv4Addr>().is_ok() {
        return true;
    }
    // Needs at least one dot, no empty labels, and a top-level domain made of letters,
    // e.g. "example.com" but not "1.5" or "hello.".
    let labels: Vec<&str> = host.split('.').collect();
    if labels.len() < 2 || labels.iter().any(|label| label.is_empty()) {
        return false;
    }
    let tld = labels.last().unwrap();
    tld.len() >= 2 && tld.chars().all(|c| c.is_alphabetic())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEARCH: &str = "https://search.example/?q={}";

    fn resolve(input: &str) -> String {
        resolve_input(input, SEARCH)
            .map(|url| url.to_string())
            .unwrap_or_default()
    }

    #[test]
    fn empty_input_loads_nothing() {
        assert_eq!(resolve_input("   ", SEARCH), None);
    }

    #[test]
    fn full_urls_are_kept() {
        assert_eq!(resolve("https://servo.org"), "https://servo.org/");
        assert_eq!(
            resolve("http://example.com/a?b=c"),
            "http://example.com/a?b=c"
        );
        assert_eq!(resolve("browser:newtab"), "browser:newtab");
        assert!(resolve("data:text/html,<p>Hello world</p>").starts_with("data:text/html,"));
    }

    #[test]
    fn bare_domains_get_https() {
        assert_eq!(resolve("servo.org"), "https://servo.org/");
        assert_eq!(
            resolve("en.wikipedia.org/wiki/Rust"),
            "https://en.wikipedia.org/wiki/Rust"
        );
    }

    #[test]
    fn local_addresses_get_http() {
        assert_eq!(resolve("localhost:8080"), "http://localhost:8080/");
        assert_eq!(resolve("127.0.0.1/test"), "http://127.0.0.1/test");
    }

    #[test]
    fn everything_else_is_a_search() {
        assert_eq!(
            resolve("rust programming"),
            "https://search.example/?q=rust+programming"
        );
        assert_eq!(resolve("hello"), "https://search.example/?q=hello");
        assert_eq!(resolve("1.5"), "https://search.example/?q=1.5");
        assert_eq!(
            resolve("c++ & rust"),
            "https://search.example/?q=c%2B%2B+%26+rust"
        );
    }

    #[test]
    fn unknown_schemes_are_searched_not_opened() {
        // `javascript:` URLs typed in the address bar are a classic attack vector.
        assert_eq!(
            resolve("javascript:alert(1)"),
            "https://search.example/?q=javascript%3Aalert%281%29"
        );
    }
}
