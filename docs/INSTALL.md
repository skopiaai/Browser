# Installing Skopia Browser

There are two ways to get the browser:

* **[Just use it](#part-1-just-use-it-download-a-ready-made-build)**: download a ready-made build. Takes 2 minutes.
* **[Work on it](#part-2-work-on-it-set-up-your-computer-for-development)**: set up your computer to build it from source code. Needed if you want to change the code. Takes about an hour the first time (mostly waiting).

---

## Part 1: Just use it (download a ready-made build)

GitHub builds ready-to-run versions of the browser whenever code lands on `main`, and
whenever someone asks for one by hand (see [Need a fresh build?](#need-a-fresh-build) below).
The downloads are called **artifacts**.

### Step 1: Download the build

1. Open the repository on GitHub: <https://github.com/skopiaai/Browser>
2. Click the **Actions** tab at the top.
3. In the list, click the most recent run named **Build** that has a **green tick ✅** and
   lists **Windows** and **macOS** jobs. (A red ✗ means that build failed, and quick
   Linux-only runs have no downloads. Pick another one.)
4. Scroll down to the **Artifacts** section at the bottom of the page.
5. Click the one for your computer:

| Your computer | Download |
|---|---|
| Windows 10 / 11 (64-bit) | `skopia-browser-windows-x64` |
| Mac with Apple Silicon (M1, M2, M3, M4...) | `skopia-browser-macos-arm64` |
| Mac with an Intel chip | No download yet. [Build it yourself](#part-2-work-on-it-set-up-your-computer-for-development) |
| Linux | No download yet. [Build it yourself](#part-2-work-on-it-set-up-your-computer-for-development) |

> **Not sure which Mac you have?** Click the Apple menu  → **About This Mac**.
> If it says *Chip: Apple M…*, you have Apple Silicon. If it says *Processor: Intel…*, you have an Intel Mac.

> **Can't see the Artifacts?** You must be signed in to GitHub and have access to the repository.
> Artifacts are deleted after 90 days, so pick a recent run.

#### Need a fresh build?

1. **Actions** tab → click **Build** in the left-hand list.
2. Click the **Run workflow** button on the right, choose the branch, click **Run workflow**.
3. Wait (about 40–60 minutes), then open that run and download from **Artifacts**.

Please don't start these for every small change: Windows and Mac builds use a lot of
the organization's GitHub Actions minutes.

### Step 2: Install on Windows

1. Find the downloaded `skopia-browser-windows-x64.zip` in your **Downloads** folder.
2. Right-click it → **Extract All…** → **Extract**.
3. Move the extracted folder somewhere permanent, e.g. `C:\Program Files\Skopia Browser` or your Documents.
   The folder contains `skopia-browser.exe` and two files, `libEGL.dll` and `libGLESv2.dll`.
   **Keep all three together.** The browser needs the two `.dll` files to draw the screen.
4. Double-click `skopia-browser.exe`.
5. If you see **"Windows protected your PC"** (SmartScreen): click **More info** → **Run anyway**.
   This appears because the app isn't code-signed yet. It's safe to run your own team's build.
6. *(Optional)* Make a shortcut: right-click `skopia-browser.exe` → **Show more options** →
   **Send to** → **Desktop (create shortcut)**. Or right-click → **Pin to Start**.

**If it doesn't start:**

| Problem | Fix |
|---|---|
| Error mentioning `VCRUNTIME140.dll` or `MSVCP140.dll` | Install the [Microsoft Visual C++ Redistributable (x64)](https://aka.ms/vs/17/release/vc_redist.x64.exe), then try again. |
| Error mentioning `libEGL.dll` or `libGLESv2.dll` | The `.dll` files aren't next to the `.exe`. Put all three files in the same folder. |
| Nothing happens at all | Open **PowerShell** in that folder and run `.\skopia-browser.exe`. Any error message will appear there. Send it to your mentor. |

### Step 2: Install on macOS

1. Open your **Downloads** folder and double-click `skopia-browser-macos-arm64.zip` to unzip it.
   Inside is another file, `skopia-browser-macos.zip`. Double-click that too.
   You now have **Skopia Browser.app**.
2. Drag **Skopia Browser.app** into your **Applications** folder.
3. Open it **the first time** like this (only needed once):
   * **Right-click** (or Control-click) the app → **Open** → click **Open** in the warning.
   * On **macOS 15 (Sequoia) or newer**, if there's no *Open* button: click **Done**, then open
     **System Settings** → **Privacy & Security**, scroll down, and click **Open Anyway** next to
     "Skopia Browser was blocked". Then open the app again.

   This is needed because the app isn't notarized by Apple yet.
4. After that, open it like any other app (Launchpad, Spotlight, or the Dock).
   To keep it in the Dock, right-click its Dock icon → **Options** → **Keep in Dock**.

**If macOS says the app "is damaged and can't be opened":** this is the same
"not notarized" check. Open the **Terminal** app and run:

```bash
xattr -dr com.apple.quarantine "/Applications/Skopia Browser.app"
```

Then open the app again.

### Step 3: Try it out

* Type a web address like `wikipedia.org` or a search like `weather today` in the bar at the top, then press **Enter**.
* Press **Ctrl+T** (Windows) or **Cmd+T** (Mac) for a new tab.
* All the keyboard shortcuts are listed in the [README](../README.md#keyboard-shortcuts) and on the browser's own
  `browser:about` page.

### Updating

There is no auto-update yet. To update, download a newer artifact and replace the old files/app.
(Adding auto-update would make a great project!)

---

## Part 2: Work on it (set up your computer for development)

Do this once per computer. After it's done, see [CONTRIBUTING.md](../CONTRIBUTING.md) for the
day-to-day workflow (making changes and opening pull requests).

### Windows 10 / 11

Open **PowerShell** (press Start, type *PowerShell*, press Enter) and follow along.

1. **Install the tools** (one command; accept any prompts):
   ```powershell
   winget install Git.Git Rustlang.Rustup LLVM.LLVM Kitware.CMake Ninja-build.Ninja
   ```
2. **Install the C++ compiler.** Rust needs Microsoft's build tools on Windows:
   ```powershell
   winget install Microsoft.VisualStudio.2022.BuildTools --override "--quiet --wait --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
   ```
   This is a large download (a few GB) and can take 10–20 minutes.
3. **Close PowerShell and open a new one** so it picks up the new programs. Check they work:
   ```powershell
   git --version
   cargo --version
   clang --version
   ```
   Each should print a version number. Git must be **2.29 or newer**.
   If `cargo` complains that no default toolchain is set, run `rustup default stable`.
4. **Tell Rust where LLVM is** (only needed once, then reopen PowerShell):
   ```powershell
   setx LIBCLANG_PATH "C:\Program Files\LLVM\bin"
   ```
5. **Download the code.** Use a short folder path. Long paths can break the build on Windows:
   ```powershell
   mkdir C:\src
   cd C:\src
   git clone https://github.com/skopiaai/Browser.git browser
   cd browser
   ```
   If Git asks you to sign in, choose **Sign in with your browser**.
6. **Build and run:**
   ```powershell
   cargo build
   .\scripts\package-windows.ps1 -TargetDir target\debug
   cargo run
   ```
   The first `cargo build` takes **20–60 minutes**. That's normal, because it compiles the whole web
   engine. Later builds only recompile your changes and take seconds. The `package-windows.ps1` step copies
   two graphics DLLs next to the program; run it again only after `cargo clean`.

### macOS (Apple Silicon or Intel)

Open the **Terminal** app (press Cmd+Space, type *Terminal*, press Enter) and follow along.

1. **Install Apple's command-line tools** (includes Git and the C compiler):
   ```bash
   xcode-select --install
   ```
   Click **Install** in the window that pops up, and wait for it to finish.
2. **Install Homebrew** (a package manager) by following the one-line instructions on <https://brew.sh>,
   then install the build tools:
   ```bash
   brew install cmake pkg-config git
   ```
3. **Install Rust:**
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```
   Press Enter to accept the defaults, then **close and reopen Terminal**.
4. **Check everything works:**
   ```bash
   git --version     # must be 2.29 or newer
   cargo --version
   ```
5. **Download the code, build and run:**
   ```bash
   mkdir -p ~/src && cd ~/src
   git clone https://github.com/skopiaai/Browser.git browser
   cd browser
   cargo run
   ```
   The first build takes **20–60 minutes**. Later builds take seconds.

### Linux (Ubuntu / Debian)

```bash
sudo apt update
sudo apt install git build-essential clang cmake curl libfontconfig-dev libfreetype6-dev \
  libgl1-mesa-dri libegl1-mesa-dev libgles2-mesa-dev libharfbuzz-dev libudev-dev \
  libunwind-dev libx11-dev libxkbcommon-dev libxkbcommon-x11-0 xorg-dev
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh     # then reopen the terminal
git clone https://github.com/skopiaai/Browser.git browser
cd browser
cargo run
```

### Recommended editor

[Visual Studio Code](https://code.visualstudio.com) with the **rust-analyzer** extension gives you
auto-completion, inline errors and "go to definition" (Ctrl/Cmd+click), which is very handy for
exploring Servo's API. Open the `browser` folder with **File → Open Folder**.

### Troubleshooting the build

| Error message contains... | Fix |
|---|---|
| `Unable to find libclang` | LLVM isn't installed or `LIBCLANG_PATH` isn't set (Windows step 4). Reopen the terminal after setting it. |
| `mismatched algorithms` / `does not support this repository's hash algorithm` | Your Git is too old. This repository needs **Git 2.29+**. Update Git. |
| `linker 'link.exe' not found` (Windows) | The Visual Studio Build Tools are missing (Windows step 2). |
| `STL1000: Unexpected compiler version, expected Clang …` (Windows) | Your Visual Studio is newer than your LLVM. Either update LLVM (`winget upgrade LLVM.LLVM`) or use the **Visual Studio 2022** Build Tools as in Windows step 2. |
| `cmake` not found | Install CMake (see the setup steps above), then reopen the terminal. |
| `path too long` / `filename too long` (Windows) | Clone into a short path like `C:\src\browser`. |
| `No space left on device` | The build needs about 15 GB free. Run `cargo clean` to delete old builds. |
| `libxkbcommon-x11.so could not be loaded` (Linux) | `sudo apt install libxkbcommon-x11-0` |
| Anything else | Copy the **first** `error:` line (not the last), search for it, then ask in the team chat. |
