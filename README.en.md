<p align="center">
  <a href="README.md">简体中文</a> · <b>English</b>
</p>

<p align="center">
  <img src="images/icon.png" width="112" height="112" alt="Evihcra App Icon" />
</p>

<h1 align="center">Evihcra (Bern Native Port)</h1>

<p align="center">
  <b>Make archives bigger—while keeping them 100% standard and extractable.</b><br/>
  A single Rust + Bern codebase compiled into native apps for macOS, Windows, Linux, Android, and iOS, reusing the upstream C/C++17 engine untouched.
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-Apache--2.0-blue.svg" alt="License: Apache-2.0" /></a>
  <a href="https://github.com/AimesSoft/Bern"><img src="https://img.shields.io/badge/Framework-Bern%200.3.7-005FB8.svg" alt="Framework: Bern 0.3.7" /></a>
  <img src="https://img.shields.io/badge/Platforms-macOS%20%7C%20Windows%20%7C%20Linux%20%7C%20Android%20%7C%20iOS-555555.svg" alt="Platforms: macOS | Windows | Linux | Android | iOS" />
  <a href="https://github.com/MCDFsteve/evihcra-bern/actions/workflows/build.yml"><img src="https://github.com/MCDFsteve/evihcra-bern/actions/workflows/build.yml/badge.svg" alt="Build Status" /></a>
</p>

> [!NOTE]
> This project is an independent third-party cross-platform native UI port of [Henglie/Evihcra](https://github.com/Henglie/Evihcra), built with [AimesSoft/Bern](https://github.com/AimesSoft/Bern). It reuses the upstream C/C++17 archive and cryptography engine (`0.1.4`) with **zero modifications**.

---

## 📱 Screenshots

### Windows 11 (WinUI 3)

<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/images/windows-dark.png" width="100%" alt="Windows 11 Dark Mode" /><br/>
      <sub>Dark Mode</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/images/windows-light.png" width="100%" alt="Windows 11 Light Mode" /><br/>
      <sub>Light Mode</sub>
    </td>
  </tr>
</table>

<details>
  <summary>View Bloatli (<code>.br</code>) dynamic options panel</summary>
  <br/>
  <p align="center">
    <img src="docs/images/windows-bloatli.png" width="85%" alt="Windows 11 Bloatli .br dynamic UI" /><br/>
    <sub>Automatically adapts quality level (0–11) and decoder controls when Bloatli (.br) is selected</sub>
  </p>
</details>

### macOS (SwiftUI)

<table>
  <tr>
    <td align="center" width="60%">
      <img src="docs/images/macos-dark.png" width="100%" alt="macOS Dark Main Window" /><br/>
      <sub>Dark Main Window</sub>
    </td>
    <td align="center" width="40%">
      <img src="docs/images/macos-about.png" width="100%" alt="macOS Standalone About Window" /><br/>
      <sub>Standalone About Window</sub>
    </td>
  </tr>
</table>

### Linux (GTK 4 + libadwaita)

<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/images/linux-dark.png" width="100%" alt="Linux Dark Mode" /><br/>
      <sub>Dark Mode</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/images/linux-light.png" width="100%" alt="Linux Light Mode" /><br/>
      <sub>Light Mode</sub>
    </td>
  </tr>
</table>

### iOS (SwiftUI)

<table>
  <tr>
    <td align="center">
      <img src="docs/images/ios-dark.png" width="250" alt="iOS Dark Mode" /><br/>
      <sub>Dark Mode</sub>
    </td>
    <td align="center">
      <img src="docs/images/ios-light.png" width="250" alt="iOS Light Mode" /><br/>
      <sub>Light Mode</sub>
    </td>
    <td align="center">
      <img src="docs/images/ios-decoder.png" width="250" alt="iOS Bloatli Decompressor Sheet" /><br/>
      <sub>Bloatli Decompressor Sheet</sub>
    </td>
  </tr>
</table>

### Android (Jetpack Compose Material 3)

<table>
  <tr>
    <td align="center">
      <img src="docs/images/android-light.png" width="250" alt="Android Light Mode" /><br/>
      <sub>Light Mode</sub>
    </td>
    <td align="center">
      <img src="docs/images/android-dark.png" width="250" alt="Android Dark Mode" /><br/>
      <sub>Dark Mode</sub>
    </td>
    <td align="center">
      <img src="docs/images/android-result.png" width="250" alt="Android 300.000% Result & Share" /><br/>
      <sub>300.000% Output &amp; Share Sheet</sub>
    </td>
  </tr>
</table>

### Platform & Backend Matrix

| Platform | Native UI Stack | Distribution Artifacts | Verification Status |
|---|---|---|---|
| **macOS** | SwiftUI (native macOS app) | `.dmg` (ad-hoc signed) | End-to-end verified on hardware |
| **Windows** | WinUI 3 / XAML Islands | `*-setup.exe` (per-user installer), portable `.zip` | End-to-end verified on hardware |
| **Linux** | GTK 4 + libadwaita | `.deb`, portable `.tar.gz` | End-to-end verified on Ubuntu 25.04 (native build & ZIP extraction) |
| **Android** | Jetpack Compose Material 3 | `.apk` (`arm64-v8a`, Android 8.0+ / API 26) | End-to-end verified on device / emulator |
| **iOS** | SwiftUI | `.ipa` (ad-hoc package) | End-to-end verified via simulator / device workflow |

---

## ✨ Features & Supported Formats

### Core Concept

Faithful to upstream Evihcra, this app produces **standard, spec-compliant archives that are larger than the original input** and can be extracted cleanly by everyday archivers (7-Zip, WinRAR, macOS Archive Utility, etc.)—**never by appending meaningless junk padding**.

All size expansion is achieved through valid encoding tables, block boundaries, and format-compliant codec templates. Everything runs 100% locally offline with zero telemetry. The target ratio is defined as:

> **Ratio = Final Archive Size ÷ Total Original Input Size × 100%**
>
> For example, `300%` creates a valid archive roughly 3× the total size of the input files.

### Supported Archive Formats

| Format | Input Scope | Codec | Encryption / Notes |
|---|---|---|---|
| **ZIP / ZIP64** | Multiple files, folders, empty entries | DEFLATE | **ZIP AES-256** (AE-2) / **ZipCrypto**; automatically switches to **ZIP64** when needed |
| **7z** | Multiple files, folders, empty entries | DEFLATE / LZMA2 | **7z AES-256** (supports Unicode passwords) |
| **GZIP** | Single file | DEFLATE | Unencrypted; use `tar.gz` for directories |
| **zlib** | Single file | DEFLATE | Unencrypted; use `tar.zlib` for directories |
| **XZ** | Single file | LZMA2 | Unencrypted; use `tar.xz` for directories |
| **tar.gz / tar.xz / tar.zlib** | Multiple files, folders | TAR + matching codec | Standard TAR container wrapped in the chosen stream codec |
| **DOCX / XLSX / PPTX** | Single existing Office document | In-place inner ZIP re-encoding | Preserves all document part bytes without double-wrapping; opens directly in Office suites |
| **Bloatli (`.br` / `.tar.br`)** | Single file / multiple files & folders | Standard RFC 7932 Brotli stream | Supports **levels 0–11**; includes built-in **Bloatli decompressor** and system `.br` file association |

### Engine & UI Highlights

- **Three Creation Modes**:
  - **Target Ratio**: Enter a desired percentage (e.g., `300%`), estimate the output size and achievable ratio beforehand, then build the archive.
  - **Target Size**: Switch the target unit to `B`, `KiB`–`GiB`, or `KB`–`GB` to plan and build archives to a target byte size (with signed byte-difference reporting and independent ratio/size text persistence).
  - **Maximize**: Push the active codec template to its maximum valid expansion ratio (including DEFLATE mixed-width 15-bit fat blocks and improved Bloatli level-11 bounds).
- **Encryption**: ZIP AES-256, ZipCrypto (ASCII passwords), and 7z AES-256 (Unicode passwords). Passwords are used only in memory and never persisted.
- **Custom mtime**: Optionally override entry modification timestamps (`mtime`) for deterministic builds or archive testing.
- **Streaming Progress & Cancellation**: Streams data without artificial size caps, reports live byte and percentage progress, and cleans up partial temporary files safely when canceled.
- **Themes & Responsive Layout**: Supports **System / Light / Dark** appearance; renders a two-pane layout on desktop and automatically adapts to a single-column mobile layout (`< 600px`) with native sheets and share actions.
- **Localization**: Ships with **7 UI languages** (`zh-Hans`, `en`, `ja`, `ko`, `fr`, `ru`, `tr`).
  > Note: Arabic (`ar` / RTL layout) from upstream Evihcra will be added once the Bern runtime gains full RTL support.

---

## 📥 Download & Installation

Prebuilt packages for all five platforms are available from [GitHub Releases](https://github.com/MCDFsteve/evihcra-bern/releases) or [GitHub Actions Artifacts](https://github.com/MCDFsteve/evihcra-bern/actions/workflows/build.yml):

- **macOS (`.dmg`)**
  - Mount the `.dmg` and drag the app into `/Applications`.
  - Releases are ad-hoc signed. If macOS Gatekeeper warns that the developer cannot be verified on first launch, allow it via **System Settings → Privacy & Security → Open Anyway**, or strip the quarantine attribute in Terminal:
    ```bash
    xattr -cr "/Applications/Evihcra.app"
    ```
    *(If your macOS locale displays the Chinese bundle name, pass `"/Applications/不压缩包 Evihcra.app"` instead.)*
- **Windows (`*-setup.exe` & portable `.zip`)**
  - `*-setup.exe` installs per-user without requiring administrator privileges and registers Start Menu shortcuts plus `.br` file association.
  - A portable `.zip` archive is also provided for extraction and direct execution.
- **Linux (`.deb` & portable `.tar.gz`)**
  - On Debian/Ubuntu-based distributions, install the `.deb` package with `sudo apt install ./evihcra_*.deb`.
  - On other distributions, extract and run the portable `.tar.gz` (requires system GTK 4 and libadwaita libraries).
- **Android (`.apk`, `arm64-v8a`)**
  - Requires Android 8.0 (API 26) or newer on `arm64-v8a`. Install the `.apk` directly; no internet or all-files-access permission is requested.
- **iOS (`.ipa`)**
  - Distributed as an ad-hoc `.ipa` without App Store signing. Sideload using **AltStore**, **Sideloadly**, or re-sign with your own Apple Developer certificate.

---

## 🏗️ Architecture & Building from Source

### Workspace Layout

The project is configured via [`Bern.toml`](Bern.toml) and organized into 4 workspace crates:

```text
evihcra-bern/
├── Bern.toml                 # Bern manifest (metadata, icons, .br association, i18n, targets)
├── Cargo.toml                # Rust workspace configuration
├── crates/
│   ├── evihcra-ffi/          # Unmodified upstream C/C++17 core (vendor/Evihcra 0.1.4) & safe FFI bridge
│   ├── evihcra-protocol/     # #[bern::protocol] shared state, commands, and localized value types
│   ├── evihcra-core/         # EvihcraEngine (planning, streaming creation, Bloatli decode, cancel)
│   └── evihcra-ui/           # Declarative Bern UI (desktop two-pane, mobile single-column, dialogs)
└── docs/images/              # Cross-platform documentation screenshots
```

### Prerequisites

- **Rust**: `1.99.0` (pinned via [`rust-toolchain.toml`](rust-toolchain.toml))
- **Bern CLI**: `0.3.7` (see [AimesSoft/Bern](https://github.com/AimesSoft/Bern) for installation instructions)
- **Platform SDKs**: A C/C++17 toolchain plus the target platform SDK (Xcode for macOS/iOS, MSVC + Windows SDK for Windows, GTK 4 + libadwaita dev packages for Linux, Android SDK & NDK for Android)

### Build & Package Commands

```bash
# 1. Validate protocol, UI, localization coverage, and project config
bern check

# 2. Build for a specific target platform
bern build --target macos
bern build --target windows
bern build --target linux
bern build --target android
bern build --target ios

# 3. Package distributable artifacts (.dmg / -setup.exe & .zip / .deb & .tar.gz / .apk / .ipa)
bern package --target macos
bern package --target windows
bern package --target linux
bern package --target android
bern package --target ios
```

---

## 🙏 Acknowledgments & License

### Acknowledgments

- **Henglie / EternalBlaze (恒烈)** — Author of upstream [Henglie/Evihcra](https://github.com/Henglie/Evihcra), including the reverse-compression algorithms, Bloatli encoder, and self-contained C/C++17 core engine.
- **[AimesSoft/Bern](https://github.com/AimesSoft/Bern)** — Declarative Rust framework that compiles one codebase into native UI across desktop and mobile platforms.
- **Statically linked third-party libraries in the upstream core**:
  - **Mbed TLS 3.6.5** (Apache-2.0) — AES, SHA-1 / SHA-256, and HMAC / PBKDF2 cryptography primitives.
  - **Google Brotli 1.2.1** (MIT) — Standard Brotli decoder and common sources.

### License

This repository is licensed under the **Apache License 2.0**. See [`LICENSE`](LICENSE) and [`NOTICE`](NOTICE) for full license text and third-party attributions.
