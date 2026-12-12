# Skopia Browser

A small, simple web browser for **Windows** and **macOS** (Linux works too).

It is deliberately basic: tabs, back/forward/reload, one bar for both web addresses and
searches, and a clean start page. It's a starting point that's easy to read and build on.

![The start page](docs/screenshots/start-page.png)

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

## Download

Every push to GitHub builds the browser automatically. To get a build:

1. Open the repository on GitHub and click the **Actions** tab.
2. Click the latest green **Build** run.
3. Scroll to **Artifacts** and download `skopia-browser-windows-x64` or `skopia-browser-macos-arm64`.

* **Windows:** unzip, then double-click `skopia-browser.exe`. Keep the two `.dll` files next to it.
  If SmartScreen warns you, click *More info → Run anyway*. The app isn't code-signed yet.
* **macOS:** unzip `skopia-browser-macos.zip`, then **right-click** `Skopia Browser.app` → **Open**
  (needed the first time because the app isn't notarized yet).

## Build it yourself

You need [Git](https://git-scm.com) 2.29 or newer (this repository uses SHA-256 object IDs), [Rust](https://rustup.rs) plus a few platform tools. The first build takes
20–60 minutes because Servo is large; after that, rebuilding your changes takes seconds.

### Windows

1. Install [Rust](https://rustup.rs). When asked, let it install the **Visual Studio C++ Build Tools**.
2. Install LLVM, CMake and Ninja (in PowerShell):
   ```powershell
   winget install LLVM.LLVM Kitware.CMake Ninja-build.Ninja
   ```
3. Tell the build where LLVM is, then build and run (in PowerShell, from the repo folder):
   ```powershell
   $env:LIBCLANG_PATH = "C:\Program Files\LLVM\bin"
   cargo build
   ./scripts/package-windows.ps1 -TargetDir target\debug
   cargo run
   ```
   `package-windows.ps1` copies two graphics DLLs (ANGLE) next to the `.exe`. You only need to run it
   again after `cargo clean` or after switching between debug and `--release` builds.

   > Tip: if you hit "path too long" errors, clone the repo to a short path like `C:\src\browser`.

### macOS

1. Install the Xcode command-line tools: `xcode-select --install`
2. Install [Rust](https://rustup.rs) and [Homebrew](https://brew.sh), then: `brew install cmake pkg-config`
3. Build and run:
   ```bash
   cargo run
   ```

### Linux (Ubuntu/Debian)

```bash
sudo apt install build-essential clang cmake libfontconfig-dev libfreetype6-dev libgl1-mesa-dri \
  libegl1-mesa-dev libgles2-mesa-dev libharfbuzz-dev libudev-dev libunwind-dev libx11-dev \
  libxkbcommon-dev libxkbcommon-x11-0 xorg-dev
cargo run
```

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
