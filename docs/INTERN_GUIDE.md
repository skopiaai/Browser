# Intern guide

Welcome! This guide explains how the browser works and suggests tasks to start with.
Read the [README](../README.md) first, and set up your computer with [INSTALL.md](INSTALL.md).

## The big picture

A browser has two halves:

1. **The engine** turns HTML/CSS/JavaScript into pixels. We use [Servo](https://servo.org), a
   Rust library. We don't modify Servo: we *embed* it, like a game embeds a physics engine.
2. **The "chrome"** is everything around the page: tabs, buttons, address bar, dialogs.
   That's what this repository contains, and it's what you'll mostly work on.

```
          ┌───────────────────────── window (winit) ─────────────────────────┐
          │  toolbar.rs  [Tab 1] [Tab 2] [+]                                  │
          │              ⏴ ⏵ ↻ 🏠 [ address bar............................ ]  │
          ├───────────────────────────────────────────────────────────────────┤
          │                                                                   │
          │       the web page, painted by Servo (one WebView per tab)        │
          │                                                                   │
          └───────────────────────────────────────────────────────────────────┘
```

### How information flows

```
 Operating system ──events──▶ app.rs ──▶ browser.rs ──┬──▶ toolbar.rs (egui)   → returns UiActions
   (mouse, keys,                                       │
    resize...)                                         └──▶ Servo WebView        (page input)

 Servo ──notifications──▶ engine.rs (EngineDelegate) ──queues EngineEvents──▶ browser.rs
   (title changed, new frame,
    popup opened, alert()...)
```

Two ideas keep the code simple:

* **The toolbar never changes anything directly.** `toolbar::show()` draws the UI and returns a
  list of `UiAction`s (`Back`, `NewTab`, `Navigate(text)`...). `Browser::perform()` carries
  them out. To add a button: add a `UiAction` variant, draw the button in `toolbar.rs`, and
  handle the action in `perform()`.
* **Servo's notifications are queued.** Servo calls methods on `EngineDelegate` while it works.
  Instead of acting immediately, the delegate stores `EngineEvent`s, and `Browser::spin_engine()`
  handles them afterwards. To react to something new from Servo, implement the matching
  `WebViewDelegate` method in `engine.rs` (see the [docs](https://docs.rs/servo/latest/servo/trait.WebViewDelegate.html)).

### Key Servo concepts

| Concept | What it is |
|---|---|
| `Servo` | The engine instance. Call `spin_event_loop()` to let it do work. |
| `WebView` | One web page (we use one per tab). `load(url)`, `go_back(1)`, `reload()`, `page_title()`... |
| `WebViewDelegate` | Trait we implement to get notified about a WebView (`engine.rs`). |
| `EmbedderControl` | Requests from a page for UI we must draw: `<select>` dropdowns, `alert()`... (`dialogs.rs`) |
| `ProtocolHandler` | Serves our own URL scheme, `browser:` (`internal_pages.rs`). |

The Servo API docs are at <https://docs.rs/servo>. Servo's own demo browser, *servoshell*,
is a great reference when you're stuck: <https://github.com/servo/servo/tree/main/ports/servoshell>.

## Workflow

Every change goes through a branch and a pull request. The full step-by-step guide,
including how to open a PR and handle review, is in **[CONTRIBUTING.md](../CONTRIBUTING.md)**.
The short version:

1. `git switch main && git pull`, then `git switch -c your-name/my-feature`
2. Change code, then `cargo run` to try it.
3. `cargo fmt`, `cargo test` and `cargo clippy -- -D warnings` before committing.
4. Commit, `git push -u origin your-name/my-feature`, and open a pull request on GitHub.
   GitHub Actions builds Windows + macOS versions for you to test.

Debugging tips:

* `RUST_LOG=info cargo run` prints log messages, including `console.log` from web pages.
  `RUST_LOG=skopia_browser=debug` shows only our own debug messages.
* `cargo run -- 'data:text/html,<button onclick="alert(1)">test</button>'` is a quick way
  to load a tiny test page.

## Good first tasks

Roughly ordered from easiest to hardest. Each one is self-contained.

### Small (an afternoon)

1. **Restyle the start page.** Edit `resources/newtab.html` (plain HTML/CSS). Add a logo, or a
   few shortcut tiles for favourite sites.
2. **Search engine picker.** Add more engines in `config.rs` and let the user choose on the start page
   or with a toolbar menu (`egui::ComboBox`).
3. **"Stop loading" button.** While `model.loading` is true, show ✕ instead of ↻. Servo 0.9 has no stop
   method yet, so a simple version could load `about:blank`, or keep the button disabled with a tooltip.
4. **Zoom indicator.** Show the current zoom (e.g. "110%") in the toolbar when it isn't 100%, and reset
   it when clicked. See `Browser::set_zoom` and `WebView::page_zoom()`.
5. **Show favicons in tabs.** `WebView::favicon()` returns an image; upload it as an egui texture
   (servoshell's `gui.rs` → `load_pending_favicons` shows how).
6. **Middle-click a link to open it in a new tab.** Look at `EngineDelegate::request_create_new`.

### Medium (a few days)

7. **Dropdown first-click fix.** In Servo 0.9, the first click on a `<select>` that isn't focused yet
   opens and immediately closes the dropdown (a second click works). The cause is in Servo's
   `htmlselectelement.rs` → `handle_event`: the dropdown is hidden on *focus* events where it should
   probably be *blur*. Either work around it in `dialogs.rs`/`browser.rs` or report/fix it upstream in Servo.
8. **File uploads.** Implement `EmbedderControl::FilePicker` in `dialogs.rs` using the
   [`rfd`](https://docs.rs/rfd) crate for native open-file dialogs.
9. **Right-click menu.** Implement `EmbedderControl::ContextMenu` (Back / Reload / Copy link...).
10. **History page.** Record visited URLs + titles (in `notify_url_changed`) and serve a
    `browser:history` page from `internal_pages.rs`.
11. **Bookmarks.** A ☆ button that saves the current page to a JSON file in the user's config directory
    (see the [`dirs`](https://docs.rs/dirs) crate), shown on the start page.
12. **Find in page (Ctrl+F).** Hint: `WebView::evaluate_javascript` with `window.find()`.

### Bigger (a few weeks)

13. **Remember open tabs** between sessions.
14. **Downloads.** Intercept downloads and save them with a progress indicator.
15. **Private mode and settings page.** A `browser:settings` page backed by a config file.
16. **App icon, code signing and installers** (`.msi` for Windows, notarized `.dmg` for macOS).
17. **Multi-process mode.** Servo can run each page in a separate sandboxed process
    (`servo::run_content_process`). It's more secure, so try to enable it.

## Ground rules

* Keep it **simple and readable**. This codebase is meant to be learned from, so add comments that
  explain *why*.
* Write unit tests for logic that doesn't need a window (see `omnibox.rs` and `tabs.rs`).
* Upgrading Servo: bump the version in `Cargo.toml`, run `cargo build`, and fix whatever changed.
  Check Servo's release notes first.
