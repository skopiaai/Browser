# Skopia Browser

A small, simple web browser for **Windows** and **macOS** (Linux works too).

It is deliberately basic: tabs, back/forward/reload, one bar for both web addresses and
searches, and a clean start page. It's a starting point that's easy to read and build on.

![The start page](docs/screenshots/start-page.png)

## 👋 Start here

| I want to... | Read |
|---|---|
| **Install and use** the browser on Windows or Mac | [docs/INSTALL.md → Part 1](docs/INSTALL.md#part-1-just-use-it-download-a-ready-made-build) |
| **Set up my computer** to work on the code | [docs/INSTALL.md → Part 2](docs/INSTALL.md#part-2-work-on-it-set-up-your-computer-for-development) |
| **Understand how the code works** and find a task | [docs/INTERN_GUIDE.md](docs/INTERN_GUIDE.md) |
| **Make a change and open a pull request** | [CONTRIBUTING.md](CONTRIBUTING.md) |

## Why not Chromium?

Almost every browser today (Chrome, Edge, Brave, Opera, Arc, Electron apps...) runs on
Google's Chromium engine. Skopia Browser uses **[Servo](https://servo.org)** instead:

| | Skopia Browser (Servo) | Chromium-based browsers |
|---|---|---|
| Language | **Rust**: memory-safe, which rules out most memory-corruption bugs (use-after-free, buffer overflows) | C++ |
| JavaScript engine | **SpiderMonkey** (the engine also used by Firefox) | V8 |
| Governance | Linux Foundation Europe, open source (MPL-2.0) | Controlled by Google |
| Size of the code you need to understand | ~2,700 lines in this repo | Millions |

Other privacy-friendly defaults:

* Searches go to **DuckDuckGo** (no tracking). Change it in `src/config.rs`.
* Bare domains open over **HTTPS** (`example.com` → `https://example.com`).
* `javascript:` URLs typed in the address bar are treated as searches, not run.
* Pop-ups like `alert()` are clearly labelled "This page says:" so pages can't impersonate the browser.
* Permission requests (camera, notifications...) always ask you first.

> **Honest caveat:** Servo is a younger engine than Chromium or Firefox's Gecko. Most sites
> work, but some complex web apps may not render perfectly yet. Each Servo release improves
> this, and upgrading is a one-line change in `Cargo.toml`.

## Download and install

Windows and macOS versions are built on GitHub whenever code lands on `main` (or by hand with
**Run workflow**): open the **Actions** tab → latest green **Build** run with Windows and macOS
jobs → **Artifacts**. Step-by-step instructions for each kind of computer
(including what to do about security warnings) are in **[docs/INSTALL.md](docs/INSTALL.md)**.

## Build it yourself

You need Git (2.29 or newer), Rust, and a few platform tools. Full one-time setup for
Windows, macOS and Linux is in **[docs/INSTALL.md → Part 2](docs/INSTALL.md#part-2-work-on-it-set-up-your-computer-for-development)**.
After that, it's just:

```bash
cargo run
```

The first build takes 20–60 minutes because Servo is large; after that, rebuilding takes seconds.
(On Windows, also run `./scripts/package-windows.ps1 -TargetDir target\debug` once after the first build.)

### Useful commands

```bash
cargo run                         # start the browser (debug build: slower, but builds faster)
cargo run -- servo.org            # start with a specific page
cargo run --release               # optimised build: much faster browsing
cargo test                        # run the unit tests
RUST_LOG=info cargo run           # show log messages, including web pages' console.log()
```

## Keyboard shortcuts

On macOS, use `Cmd` wherever this says `Ctrl`.

| Shortcut | Action |
|---|---|
| `Ctrl+L` / `F6` | Focus the address bar |
| `Ctrl+T` | New tab |
| `Ctrl+W` | Close tab |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Next / previous tab |
| `Ctrl+1` … `Ctrl+8`, `Ctrl+9` | Go to tab 1–8, last tab |
| `Ctrl+R` / `F5` | Reload |
| `Alt+←` / `Alt+→` (macOS: `Cmd+[` / `Cmd+]`) | Back / forward |
| `Ctrl +` / `Ctrl -` / `Ctrl 0` | Zoom in / out / reset |
| `Ctrl+Q` | Quit |

## How the code is organised

```
src/
├── main.rs            Program entry point
├── config.rs          ⭐ Name, home page, search engine, window size: start here!
├── app.rs             Receives events from the operating system
├── browser.rs         The window: tabs, mouse/keyboard routing, drawing
├── toolbar.rs         ⭐ The tab strip and navigation bar (egui UI)
├── dialogs.rs         alert()/confirm()/prompt(), <select> dropdowns, permission prompts
├── engine.rs          Receives notifications from Servo (title changed, popup opened...)
├── omnibox.rs         Decides whether address-bar text is a URL or a search (with tests)
├── tabs.rs            The ordered list of tabs (with tests)
├── internal_pages.rs  Serves built-in pages such as browser:newtab
└── keyboard.rs        Key-code translation table (rarely needs changes)
resources/
├── newtab.html        ⭐ The start page: plain HTML/CSS, edit freely
└── about.html         browser:about
```

The UI is built with [egui](https://www.egui.rs/), a beginner-friendly Rust GUI library, and the
web content is rendered by [Servo](https://docs.rs/servo).

**New to the project? Read [docs/INTERN_GUIDE.md](docs/INTERN_GUIDE.md)**. It explains how
everything fits together and lists good first tasks.

## License

[Mozilla Public License 2.0](LICENSE), the same license as Servo. `src/keyboard.rs` is adapted
from Servo's reference browser, servoshell.
