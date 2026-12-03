# 야채한글 (Yachae Hangul / `hwpx-studio`)

> **Language:** English | [한국어 (README.ko.md)](README.ko.md)

Welcome! **야채한글 (Yachae Hangul)** is a fast, native desktop Hangul word processor (`yachae-hangul`) and command-line document converter (`hwpx-cli`) written in Rust.

You do **not** need any programming experience to install or use it. Just pick your operating system below and follow the steps one by one.

---

## What Is 야채한글 (`hwpx-studio`)?

- **Two tools included:**
  - **`yachae-hangul`** — A native desktop Hangul word processor with a familiar Hancom 한글 2018-style ribbon, outline sidebar, and document tabs.
  - **`hwpx-cli`** — An optional command-line helper for inspecting and batch-converting documents.
- **Broad Hangul file compatibility:**
  - Opens and saves standard **KS X 6101 (`.hwpx`)** documents (compatible with Hancom Office 한글 2018 and newer).
  - Opens legacy **HWP 5.0 (`.hwp`)** files and converts them to `.hwpx`.
  - Exports and imports **Markdown (`.md`)** and exports **HTML (`.html`)**.
- **Key Hangul editing highlights:**
  - **6-way Hangul paragraph alignment:** `양쪽` (Justify), `왼쪽` (Left), `가운데` (Center), `오른쪽` (Right), `배분` (Distribute), and `나눔` (Divide).
  - **Korean typography:** Korean syllable wrapping (`어절`/`글자` flow) and horizontal width scaling (`장평`).
  - **2D merged-cell tables:** `row_span` / `col_span` cell merging, 9-way cell alignment, cell shading, and `F5` cell block selection.
  - **Quick formatting & layout:** `Alt+C` `모양 복사` (Format Painter), automatic pagination across A4/letter pages, and **1–3 column (`다단`)** layouts.
  - **Themes:** Switch anytime between `기본 스킨 (한컴 블루)`, `파스텔 스킨 (야채 민트)`, and `어두운 스킨 (다크)`.

---

## Quick Jump — Pick Your Operating System

| Operating System | Fastest Way to Start | Estimated Time | Jump to Guide |
| :--- | :--- | :--- | :--- |
| **Windows 10 / 11** | Double-click prebuilt `.exe` (if present) or build with Rust | 1 min (prebuilt) / ~10 min (first build) | [Windows Installation](#windows-installation-windows-10--11) |
| **macOS (Apple Silicon & Intel)** | Run the included macOS `.app` bundle script | ~8–10 min (first build) | [macOS Installation](#macos-installation-apple-silicon-m1m2m3m4--intel) |
| **Linux (Ubuntu, Fedora, Arch)** | Install GUI libraries + Korean Nanum fonts, then build | ~8–10 min (first build) | [Linux Installation](#linux-installation-ubuntu--debian--mint-fedora-arch) |

---

## Before You Start — Getting the Files

First, get the `hwpx-studio` folder onto your computer using **either** method below.

### Method 1: Download as a ZIP file (Easiest for beginners)

1. Download the project ZIP file from the repository page (click **Code → Download ZIP**).
2. Find the downloaded `.zip` file in your **Downloads** folder.
3. Extract (unzip) it:
   - **Windows:** Right-click the `.zip` file → click **Extract All...** → click **Extract**.
   - **macOS:** Double-click the `.zip` file. A regular folder appears next to it.
   - **Linux:** Right-click the `.zip` file → click **Extract Here**.
4. Open the extracted folder and locate the **`hwpx-studio`** folder inside it.

### Method 2: Download with Git (Optional)

If you already have `git` installed, open your terminal and run:

```bash
git clone <repository-url>
cd <repository-folder>/hwpx-studio
```

### How to Open a Command Window Inside `hwpx-studio`

Several steps below ask you to paste a command into a terminal inside the `hwpx-studio` folder. Here is the easiest way on each system:

- **Windows:** Open the `hwpx-studio` folder in **File Explorer** → click the address bar at the top (where the folder path is shown) → type `powershell` → press **Enter**.
- **macOS:** Press **`Cmd + Space`** → type `Terminal` → press **Return**. Then type `cd ` (with a space at the end), drag the `hwpx-studio` folder from Finder into the Terminal window, and press **Return**.
- **Linux:** Open the `hwpx-studio` folder in your file manager → right-click an empty area → click **Open in Terminal** (or press `Ctrl + Alt + T` and run `cd /path/to/hwpx-studio`).

> **Tip:** Whenever a guide shows a gray code box, copy the command inside it, paste it into your terminal window, and press **Enter** (or **Return**).

---

## Windows Installation (Windows 10 / 11)

> **Korean Fonts Included:** Windows 10 and 11 already include Korean fonts (`맑은 고딕`, `바탕`, `굴림`). You do **not** need to install any extra fonts.

### Option A: Fastest — Already Built (`yachae-hangul.exe`)

If your `hwpx-studio` folder already contains a prebuilt app:

1. Open the **`hwpx-studio`** folder in **File Explorer**.
2. Open the **`target`** folder, then open the **`release`** folder (`hwpx-studio\target\release`).
3. Look for **`yachae-hangul.exe`** and **double-click** it to launch 야채한글 right away!

*(Optional)* To put a shortcut on your Desktop: right-click `yachae-hangul.exe` → click **Show more options** (on Windows 11) → **Send to → Desktop (create shortcut)**.

If you do **not** see `target\release\yachae-hangul.exe`, follow **Option B** below.

### Option B: Building from Source (Step by Step)

#### Step 1: Install Visual Studio Build Tools (C++ Linker)

Rust on Windows needs Microsoft's free C++ build tools (`link.exe`) in order to turn source code into a `.exe` program.

1. Go to the official Microsoft download page: **<https://visualstudio.microsoft.com/visual-cpp-build-tools/>**
2. Click **Download Build Tools** and run the downloaded installer.
3. In the installer window, check the box for **"Desktop development with C++"** (in Korean Windows: **"C++를 사용한 데스크톱 개발"**).
4. Click **Install** (bottom right) and wait for it to finish.

> **Shortcut:** If you run the Rust installer in Step 2 first, `rustup-init.exe` will detect if C++ Build Tools are missing and offer to install them automatically for you!

#### Step 2: Install Rust

1. Go to **<https://rustup.rs>** and click the download button for **`rustup-init.exe`**.
2. Double-click `rustup-init.exe` to open it.
3. When it asks how to proceed, type **`1`** and press **Enter** to accept the default installation.
4. Wait until it prints `Rust is installed now. Great!`, then press **Enter** to close the installer.
5. **Important:** If you already had PowerShell open, **close it completely and open a new PowerShell window** so Windows recognizes the new `cargo` command.

#### Step 3: Build 야채한글

1. Open **PowerShell** inside the `hwpx-studio` folder (see [How to Open a Command Window](#how-to-open-a-command-window-inside-hwpx-studio)).
2. Paste this command and press **Enter**:

```powershell
cargo build --release
```

3. Wait patiently while it builds. The very first build downloads required libraries and compiles everything (usually **1 to 3 minutes**). Later builds are much faster.

#### Step 4: Launch 야채한글

In the same PowerShell window, run:

```powershell
.\target\release\yachae-hangul.exe
```

Or open `hwpx-studio\target\release` in **File Explorer** and double-click **`yachae-hangul.exe`**. You can also create a Desktop shortcut (right-click `yachae-hangul.exe` → **Send to → Desktop (create shortcut)**) so you never need PowerShell again.

---

## macOS Installation (Apple Silicon M1/M2/M3/M4 & Intel)

> **Korean Fonts Included:** macOS already ships with Korean fonts (`AppleSDGothicNeo`, `AppleMyungjo`, and `AppleGothic`), so Korean text renders cleanly out of the box.

### Option A: Fastest — Download Prebuilt Universal `.dmg` Installer (GitHub)

A Universal `.dmg` installer (works on both Apple Silicon M1–M4 and Intel Macs) can be built automatically on GitHub via the **`Build macOS DMG Installer`** workflow ([`.github/workflows/macos-dmg.yml`](../.github/workflows/macos-dmg.yml)):

1. Download `yachae-hangul-<version>-macos-universal.dmg` from the repository's **Releases** page (or run **Actions → Build macOS DMG Installer → Run workflow** and download the artifact).
2. Double-click the `.dmg` file to open it.
3. Drag **`야채한글.app`** onto the **`Applications`** folder icon inside the window.
4. Eject the disk image and open **야채한글** from **Applications**, **Launchpad**, or **Spotlight**.

> **macOS Gatekeeper Note (First Launch):** If macOS displays a security popup saying the app cannot be opened because it is from an unidentified developer, **Right-click** (or **Control-click**) `야채한글.app` → click **Open** → click **Open** again in the confirmation dialog. (On newer macOS versions, you can also click **Open Anyway** under **System Settings → Privacy & Security**.)

### Option B: Build the `.dmg` or `.app` Locally on a Mac

#### Step 1: Open Terminal & Install Apple Command Line Tools

1. Press **`Cmd + Space`** to open Spotlight Search.
2. Type **`Terminal`** and press **Return**.
3. Paste the following command and press **Return**:

```bash
xcode-select --install
```

4. A popup window will appear asking to install command line developer tools. Click **Install**, agree to the license, and wait for it to finish.
   *(If Terminal says they are already installed, you can move straight to Step 2.)*

#### Step 2: Install Rust

In **Terminal**, paste this command and press **Return**:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

1. When prompted, type **`1`** and press **Return** (default installation).
2. Once finished, activate Rust in your current Terminal window by running:

```bash
source "$HOME/.cargo/env"
```

*(Or simply quit Terminal with `Cmd + Q` and open it again.)*

#### Step 3: Build the Native macOS `.dmg` Installer (or `.app` Bundle)

`hwpx-studio` includes two macOS packaging scripts:
- [`scripts/build_macos_dmg.sh`](scripts/build_macos_dmg.sh) — Builds a **Universal** (Apple Silicon + Intel) `야채한글.app` and packages it into a drag-to-Applications **`.dmg`** installer with the app icon.
- [`scripts/build_macos_app.sh`](scripts/build_macos_app.sh) — Builds just the **`야채한글.app`** bundle (pass `--universal` for a Universal binary, or omit it for a faster host-only build).

Navigate to the folder containing `hwpx-studio` (or if you are already inside `hwpx-studio`, skip the first `cd` line) and run:

```bash
cd hwpx-studio
chmod +x scripts/build_macos_app.sh scripts/build_macos_dmg.sh
./scripts/build_macos_dmg.sh
```

Wait 2–4 minutes while both Apple Silicon and Intel release binaries compile and package into `target/release/yachae-hangul-0.1.0-macos-universal.dmg`. (For a faster build targeting only your current Mac, run `./scripts/build_macos_dmg.sh --arch native`.)

#### Step 4: Install from the `.dmg`

Open the generated installer:

```bash
open "target/release/yachae-hangul-0.1.0-macos-universal.dmg"
```

Drag **`야채한글.app`** onto the **`Applications`** icon, then launch **야채한글** from **Launchpad**, **Spotlight**, or **Applications**. (Or launch the built bundle directly with `open "target/release/야채한글.app"`.)

---

## Linux Installation (Ubuntu / Debian / Mint, Fedora, Arch)

### Step 1: Install Required Libraries & Korean Nanum Fonts

야채한글 needs standard desktop GUI libraries (GTK3, XCB, XKB, OpenSSL) **and** Korean Nanum fonts so Korean characters display properly instead of blank boxes (`□□□`).

> **Why `fonts-nanum` matters on Linux:** In [`crates/hwpx-app/src/fonts.rs`](crates/hwpx-app/src/fonts.rs), the app explicitly loads:
> - `/usr/share/fonts/truetype/nanum/NanumGothic.ttf`
> - `/usr/share/fonts/truetype/nanum/NanumGothicBold.ttf`
> - `/usr/share/fonts/truetype/nanum/NanumMyeongjo.ttf`

Open your Terminal (`Ctrl + Alt + T`) and run the command matching your Linux distribution:

#### Ubuntu / Debian / Linux Mint

```bash
sudo apt update && sudo apt install -y build-essential pkg-config libgtk-3-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev libxkbcommon-dev libssl-dev fonts-nanum
```

#### Fedora

```bash
sudo dnf install -y gcc pkg-config gtk3-devel libxcb-devel libxkbcommon-devel openssl-devel naver-nanum-gothic-fonts naver-nanum-myeongjo-fonts
```

#### Arch Linux / Manjaro

```bash
sudo pacman -S --needed base-devel pkgconf gtk3 libxcb libxkbcommon openssl ttf-nanum
```

#### Verify the Nanum Font Folder (Important for Fedora & Arch)

Ubuntu/Debian places Nanum fonts directly in `/usr/share/fonts/truetype/nanum/`. Some other distributions (such as Fedora or Arch) place them in a different folder. Check with:

```bash
ls /usr/share/fonts/truetype/nanum/
```

If that folder does not exist or is missing `NanumGothic.ttf`, `NanumGothicBold.ttf`, or `NanumMyeongjo.ttf`, link them into place automatically:

```bash
sudo mkdir -p /usr/share/fonts/truetype/nanum
for f in NanumGothic.ttf NanumGothicBold.ttf NanumMyeongjo.ttf; do
  SRC=$(find /usr/share/fonts -name "$f" 2>/dev/null | head -n 1)
  [ -n "$SRC" ] && sudo ln -sf "$SRC" "/usr/share/fonts/truetype/nanum/$f"
done
```

### Step 2: Install Rust

Paste this command in Terminal and press **Enter**:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

1. Type **`1`** and press **Enter** for the default installation.
2. Activate Rust in your current Terminal:

```bash
source "$HOME/.cargo/env"
```

### Step 3: Build & Launch 야채한글

From the folder containing `hwpx-studio`, run:

```bash
cd hwpx-studio && cargo build --release && ./target/release/yachae-hangul
```

After the first build completes, you can start 야채한글 anytime from inside `hwpx-studio` by running:

```bash
./target/release/yachae-hangul
```

---

## Essential Keyboard Shortcuts Cheat Sheet

야채한글 follows familiar **한컴 한글 2018** shortcuts so your muscle memory works right away.

> **macOS Users:** Use **`Cmd (⌘)`** wherever you see `Ctrl`, and **`Option (⌥)`** wherever you see `Alt`.

### File & Editing

| Shortcut | Action (Korean) | Description |
| :--- | :--- | :--- |
| `Ctrl + N` | 새 문서 | Open a new blank document tab |
| `Ctrl + O` | 열기 | Open an `.hwpx` or `.hwp` file |
| `Ctrl + S` | 저장 | Save the current `.hwpx` document |
| `Ctrl + P` | 인쇄 미리보기 | Open print preview |
| `Ctrl + Z` | 되돌리기 | Undo last change |
| `Ctrl + Y` | 다시 실행 | Redo undone change (`Ctrl + Shift + Z` also works) |
| `Ctrl + F` / `Ctrl + H` | 찾기 / 바꾸기 | Find & Replace text |
| `Ctrl + Enter` | 쪽 나누기 | Insert a manual page break |

### Text & Paragraph Formatting

| Shortcut | Action (Korean) | Description |
| :--- | :--- | :--- |
| `Ctrl + B` | 진하게 | Toggle **Bold** |
| `Ctrl + I` | 기울임 | Toggle *Italic* |
| `Ctrl + U` | 밑줄 | Toggle Underline |
| `Alt + L` | 글자 모양 | Open Character Shape dialog (font, size, `장평`, color) |
| `Alt + T` | 문단 모양 | Open Paragraph Shape dialog (spacing, indent, margins) |
| `Alt + C` | 모양 복사 | Format Painter — copy style from one paragraph to another |

### 6-Way Hangul Alignment

| Shortcut | Alignment (Korean) | Description |
| :--- | :--- | :--- |
| `Ctrl + Shift + M` | 양쪽 정렬 | Justify (`Ctrl + Shift + J` also works) |
| `Ctrl + Shift + L` | 왼쪽 정렬 | Align Left |
| `Ctrl + Shift + C` | 가운데 정렬 | Align Center |
| `Ctrl + Shift + R` | 오른쪽 정렬 | Align Right |
| `Ctrl + Shift + T` | 배분 정렬 | Distribute evenly across line width |
| `Ctrl + Shift + I` | 나눔 정렬 | Divide / split alignment |

### Tables, Page Setup & Hangul Tools

| Shortcut | Action (Korean) | Description |
| :--- | :--- | :--- |
| `F5` | 표 셀 블록 선택 | Toggle table cell block selection (use arrow keys; `Esc` to exit) |
| `F7` | 편집 용지 | Open Page Setup dialog (paper size, margins, orientation) |
| `F8` | 맞춤법 검사 | Run Korean proofreading / spell check |
| `F9` | 한자 변환 | Open Hanja conversion dialog |
| `Ctrl + F3` | 상용구 | Open text snippets |
| `Ctrl + F10` | 문자표 | Open special character map |
| `Ctrl + F1` | 리본 접기 / 펴기 | Collapse or expand the top ribbon toolbar |

---

## Optional: Command-Line Tool (`hwpx-cli`)

When you run `cargo build --release`, you also get **`hwpx-cli`** — a lightweight command-line tool for creating, inspecting, and converting Hangul files without opening the desktop app.

- **Windows path:** `.\target\release\hwpx-cli.exe`
- **macOS / Linux path:** `./target/release/hwpx-cli`

*(The examples below use `./target/release/hwpx-cli`; on Windows PowerShell, replace that prefix with `.\target\release\hwpx-cli.exe`.)*

### All 6 Subcommands

1. **Create a sample Korean `.hwpx` document (`sample`):**
   ```bash
   ./target/release/hwpx-cli sample my_sample.hwpx
   ```
   *(There is also a ready-made [`sample.hwpx`](sample.hwpx) in this folder you can test with.)*

2. **Inspect file structure, metadata, and word counts (`inspect`):**
   ```bash
   ./target/release/hwpx-cli inspect sample.hwpx
   ```
   *(Works on both `.hwpx` and legacy `.hwp` files.)*

3. **Convert `.hwpx` or `.hwp` to Markdown (`to-md`):**
   ```bash
   ./target/release/hwpx-cli to-md report.hwpx report.md
   ```
   *(Omit `report.md` to print the Markdown straight to the terminal.)*

4. **Convert `.hwpx` or `.hwp` to HTML (`to-html`):**
   ```bash
   ./target/release/hwpx-cli to-html report.hwpx report.html
   ```
   *(Omit `report.html` to print the HTML straight to the terminal.)*

5. **Create an `.hwpx` document from a Markdown file (`from-md`):**
   ```bash
   ./target/release/hwpx-cli from-md notes.md notes.hwpx
   ```

6. **Upgrade a legacy HWP 5.0 (`.hwp`) file to KS X 6101 (`.hwpx`) (`hwp-to-hwpx`):**
   ```bash
   ./target/release/hwpx-cli hwp-to-hwpx old_document.hwp new_document.hwpx
   ```

---

## Troubleshooting (Beginner FAQ)

### 1. `'cargo' is not recognized` (Windows) or `cargo: command not found` (macOS / Linux)

Your terminal opened **before** Rust was installed, so it does not know where `cargo` lives yet.
- **Windows:** Close your PowerShell window completely and open a brand-new PowerShell window.
- **macOS / Linux:** Run `source "$HOME/.cargo/env"` (or close and reopen Terminal).

### 2. `linker 'link.exe' not found` on Windows

Microsoft's C++ Build Tools are missing or the C++ workload was not checked.
1. Open **Visual Studio Installer** (or download it from <https://visualstudio.microsoft.com/visual-cpp-build-tools/>).
2. Click **Modify** → make sure **"Desktop development with C++"** is checked → click **Modify / Install**.
3. Close and reopen PowerShell, then run `cargo build --release` again.

### 3. `Access is denied (os error 5)` when rebuilding on Windows

Windows cannot overwrite `yachae-hangul.exe` while it is still running.
1. **Close all open `야채한글` windows** first.
2. Run `cargo build --release` again in PowerShell.

### 4. Korean text looks like empty squares (`□□□`) on Linux

The app could not find the Nanum font files it expects at `/usr/share/fonts/truetype/nanum/`.
1. Make sure you installed the Nanum font package for your distro (`fonts-nanum` on Ubuntu/Debian/Mint, `naver-nanum-gothic-fonts` + `naver-nanum-myeongjo-fonts` on Fedora, or `ttf-nanum` on Arch).
2. Verify the font file exists:
   ```bash
   ls -l /usr/share/fonts/truetype/nanum/NanumGothic.ttf
   ```
3. If the file is missing, run the symlink snippet in [Verify the Nanum Font Folder](#verify-the-nanum-font-folder-important-for-fedora--arch), then restart `yachae-hangul`.

### 5. Updating to a Newer Version & Running Self-Tests

If you downloaded the project with `git` and want to update to the latest version:

```bash
git pull
cargo build --release
```

*(On macOS, run `./scripts/build_macos_app.sh` again to refresh `야채한글.app`.)*

To verify that every part of `hwpx-studio` (file reader, writer, HWP 5.0 parser, converters, and tools) passes its built-in checks, run:

```bash
cargo test --workspace
```

---

## License

`hwpx-studio` is distributed under the **MIT License**.
