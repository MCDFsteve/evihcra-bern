<p align="center">
  <b>简体中文</b> · <a href="README.en.md">English</a>
</p>

<p align="center">
  <img src="images/icon.png" width="112" height="112" alt="不压缩包 Evihcra 应用图标" />
</p>

<h1 align="center">不压缩包 Evihcra (Bern 原生跨平台版)</h1>

<p align="center">
  <b>把文件“压”得更大，还能被常见解压软件正常还原。</b><br/>
  一套 Rust + Bern 代码，原生编译至 macOS、Windows、Linux、Android 与 iOS 五端，零改动复用上游 C/C++17 核心。
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-Apache--2.0-blue.svg" alt="License: Apache-2.0" /></a>
  <a href="https://github.com/AimesSoft/Bern"><img src="https://img.shields.io/badge/Framework-Bern%200.3.7-005FB8.svg" alt="Framework: Bern 0.3.7" /></a>
  <img src="https://img.shields.io/badge/Platforms-macOS%20%7C%20Windows%20%7C%20Linux%20%7C%20Android%20%7C%20iOS-555555.svg" alt="Platforms: macOS | Windows | Linux | Android | iOS" />
  <a href="https://github.com/MCDFsteve/evihcra-bern/actions/workflows/build.yml"><img src="https://github.com/MCDFsteve/evihcra-bern/actions/workflows/build.yml/badge.svg" alt="Build Status" /></a>
</p>

> [!NOTE]
> 本项目是 [Henglie/Evihcra](https://github.com/Henglie/Evihcra) 的第三方跨平台原生 UI 移植版，基于 [AimesSoft/Bern](https://github.com/AimesSoft/Bern) 构建，**零改动**复用上游 C/C++17 核心归档与加密引擎（`0.1.4`）。

---

## 📱 多端界面展示

### Windows 11（WinUI 3）

<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/images/windows-dark.png" width="100%" alt="Windows 11 深色主界面" /><br/>
      <sub>深色主界面</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/images/windows-light.png" width="100%" alt="Windows 11 浅色主界面" /><br/>
      <sub>浅色主界面</sub>
    </td>
  </tr>
</table>

<details>
  <summary>查看 Bloatli (<code>.br</code>) 格式动态联动界面</summary>
  <br/>
  <p align="center">
    <img src="docs/images/windows-bloatli.png" width="85%" alt="Windows 11 Bloatli .br 动态联动界面" /><br/>
    <sub>切换至 Bloatli (.br) 后自动联动质量等级（0–11）与解码相关选项</sub>
  </p>
</details>

### macOS（SwiftUI）

<table>
  <tr>
    <td align="center" width="60%">
      <img src="docs/images/macos-dark.png" width="100%" alt="macOS 深色主窗口" /><br/>
      <sub>深色主窗口</sub>
    </td>
    <td align="center" width="40%">
      <img src="docs/images/macos-about.png" width="100%" alt="macOS 独立关于窗口" /><br/>
      <sub>独立关于窗口</sub>
    </td>
  </tr>
</table>

### Linux（GTK 4 + libadwaita）

<table>
  <tr>
    <td align="center" width="50%">
      <img src="docs/images/linux-dark.png" width="100%" alt="Linux 深色主界面" /><br/>
      <sub>深色主界面</sub>
    </td>
    <td align="center" width="50%">
      <img src="docs/images/linux-light.png" width="100%" alt="Linux 浅色主界面" /><br/>
      <sub>浅色主界面</sub>
    </td>
  </tr>
</table>

### iOS（SwiftUI）

<table>
  <tr>
    <td align="center">
      <img src="docs/images/ios-dark.png" width="250" alt="iOS 深色模式" /><br/>
      <sub>深色模式</sub>
    </td>
    <td align="center">
      <img src="docs/images/ios-light.png" width="250" alt="iOS 浅色模式" /><br/>
      <sub>浅色模式</sub>
    </td>
    <td align="center">
      <img src="docs/images/ios-decoder.png" width="250" alt="iOS Bloatli 解压 Sheet" /><br/>
      <sub>Bloatli 解压 Sheet</sub>
    </td>
  </tr>
</table>

### Android（Jetpack Compose Material 3）

<table>
  <tr>
    <td align="center">
      <img src="docs/images/android-light.png" width="250" alt="Android 浅色模式" /><br/>
      <sub>浅色模式</sub>
    </td>
    <td align="center">
      <img src="docs/images/android-dark.png" width="250" alt="Android 深色模式" /><br/>
      <sub>深色模式</sub>
    </td>
    <td align="center">
      <img src="docs/images/android-result.png" width="250" alt="Android 300.000% 生成结果与分享" /><br/>
      <sub>300.000% 生成结果与分享操作</sub>
    </td>
  </tr>
</table>

### 五端平台与后端对照表

| 平台 | 原生 UI 技术栈 | 交付产物格式 | 验证状态 |
|---|---|---|---|
| **macOS** | SwiftUI（原生 macOS 应用） | `.dmg`（ad-hoc 签名） | 已实机端到端验证 |
| **Windows** | WinUI 3 / XAML Islands | `*-setup.exe`（免管理员安装器）、便携 `.zip` | 已实机端到端验证 |
| **Linux** | GTK 4 + libadwaita | `.deb`、便携 `.tar.gz` | 已通过 Ubuntu 25.04 实机编译与端到端 ZIP 还原验证 |
| **Android** | Jetpack Compose Material 3 | `.apk`（`arm64-v8a`，Android 8.0+ / API 26） | 已实机 / 模拟器端到端验证 |
| **iOS** | SwiftUI | `.ipa`（ad-hoc 打包） | 已模拟器 / 真机流程端到端验证 |

---

## ✨ 核心功能与支持格式

### 设计理念

延续原版 Evihcra 的核心原则：**生成符合标准规范、可被常见解压软件（如 7-Zip、WinRAR、系统归档工具等）正常还原的“更大体积”归档包，绝不填充无意义垃圾字节。**

归档体积放大完全通过标准算法允许的合法码表、块划分与编码模板开销实现，100% 本地离线运行，不联网、不上传文件。比例计算公式如下：

> **比例 = 最终归档大小 ÷ 原始文件总大小 × 100%**
>
> 例如设置 `300%`，即生成约为原始文件总大小 3 倍的标准归档文件。

### 支持的归档格式

| 格式 | 输入范围 | 编码方式 | 密码保护 / 特性说明 |
|---|---|---|---|
| **ZIP / ZIP64** | 多文件、目录、空文件与空目录 | DEFLATE | 支持 **ZIP AES-256**（AE-2）/ **ZipCrypto**；超出 ZIP32 上限时自动切换 **ZIP64** |
| **7z** | 多文件、目录、空文件与空目录 | DEFLATE / LZMA2 | 支持 **7z AES-256**（支持中文等 Unicode 密码） |
| **GZIP** | 单文件 | DEFLATE | 无密码；目录请使用 `tar.gz` |
| **zlib** | 单文件 | DEFLATE | 无密码；目录请使用 `tar.zlib` |
| **XZ** | 单文件 | LZMA2 | 无密码；目录请使用 `tar.xz` |
| **tar.gz / tar.xz / tar.zlib** | 多文件、目录 | TAR + 对应编码 | 标准 TAR 打包后再做膨胀编码 |
| **DOCX / XLSX / PPTX** | 单个已有 Office 文档 | 内部 ZIP 成员重编码 | 保留全部文档部件字节，不额外套一层 ZIP，可直接由办公软件正常打开 |
| **Bloatli (`.br` / `.tar.br`)** | 单文件 / 多文件与目录 | 标准 RFC 7932 Brotli 流 | 支持 **0–11 级**膨胀编码；内置 **Bloatli 解压器**并注册系统 `.br` 文件关联 |

### 引擎与交互特性

- **三种生成模式**：
  - **目标比例**：输入目标百分比（如 `300%`），可先预估产物大小与实际可达比例，再执行创建。
  - **目标体积**：切换单位至 `B`、`KiB`–`GiB` 或 `KB`–`GB`，按目标字节大小规划并生成归档（结果区同时显示与目标的字节差值，且在 `%` 与字节单位间独立保留输入）。
  - **最大化**：在当前所选格式的合法编码模板内尽量放大体积（含 DEFLATE 15-bit fat block 混合宽度规划与 Bloatli 11 级上限优化）。
- **加密保护**：支持 ZIP AES-256、ZipCrypto 与 7z AES-256；密码仅用于当次流式加密，不落盘保存。
- **自定义 mtime**：支持为归档条目指定统一修改时间（mtime），便于可复现构建与样本测试。
- **实时流式进度与取消**：流式读写与加密，默认不设人为体积上限；任务过程中实时回报进度，随时可安全取消并清理临时文件。
- **原生主题与自适应布局**：支持 **跟随系统 / 浅色 / 深色** 主题切换；桌面端采用双栏工作区，移动端（宽度 `< 600px`）自动切换为单栏自适应布局与原生 Sheet / 系统分享操作。
- **多语言界面**：内置 **7 种界面语言**（`zh-Hans`、`en`、`ja`、`ko`、`fr`、`ru`、`tr`）。
  > 注：原版 Evihcra 中的阿拉伯语（`ar` / RTL 布局）将在 Bern 运行时提供完整 RTL 支持后补齐。

---

## 📥 下载与安装

预构建产物可从本仓库的 [GitHub Releases](https://github.com/MCDFsteve/evihcra-bern/releases) 或 [GitHub Actions Artifacts](https://github.com/MCDFsteve/evihcra-bern/actions/workflows/build.yml) 获取：

- **macOS（`.dmg`）**
  - 打开 `.dmg` 将应用拖入 `Applications` 目录。
  - 当前安装包使用 ad-hoc 签名。首次启动如遇系统 Gatekeeper 提示无法验证开发者或已损坏，可在 **系统设置 → 隐私与安全性** 中点击 **仍要打开**，或在终端移除隔离属性后重新打开：
    ```bash
    xattr -cr "/Applications/不压缩包 Evihcra.app"
    ```
- **Windows（`*-setup.exe` / 便携 `.zip`）**
  - 推荐使用 `*-setup.exe` 安装器，无需管理员权限即可安装并自动配置开始菜单快捷方式与 `.br` 文件关联。
  - 也可下载便携版 `.zip`，解压后直接运行。
- **Linux（`.deb` / 便携 `.tar.gz`）**
  - Debian / Ubuntu 系发行版可直接安装 `.deb` 包：`sudo apt install ./evihcra_*.deb`。
  - 其他发行版可解压 `.tar.gz` 便携包运行（需系统已安装 GTK 4 与 libadwaita 运行库）。
- **Android（`.apk`，`arm64-v8a`）**
  - 支持 Android 8.0（API 26）及以上 `arm64-v8a` 设备，下载 `.apk` 直接安装即可；应用不申请网络权限与全盘文件管理权限，全部通过系统文档选择器导入、保存或分享。
- **iOS（`.ipa`）**
  - 提供 ad-hoc 打包的 `.ipa`，无 App Store 分发签名。请使用 **AltStore**、**Sideloadly** 或自有 Apple Developer 证书重签后侧载安装至设备。

---

## 🏗️ 工程架构与从源码构建

### Workspace 结构

工程配置文件位于 [`Bern.toml`](Bern.toml)，Rust Workspace 包含 4 个核心 crate：

```text
evihcra-bern/
├── Bern.toml                 # Bern 工程清单（元数据、图标、.br 关联、多语言、五端目标）
├── Cargo.toml                # Workspace 配置
├── crates/
│   ├── evihcra-ffi/          # 上游 C/C++17 核心（vendor/Evihcra 0.1.4）与安全 FFI 桥接
│   ├── evihcra-protocol/     # #[bern::protocol] 跨端共享状态、命令与多语言值类型定义
│   ├── evihcra-core/         # EvihcraEngine 业务引擎（预估、流式生成、Bloatli 解压、取消控制）
│   └── evihcra-ui/           # Bern 声明式 UI（桌面双栏、移动单栏与弹窗/Sheet）
└── docs/images/              # 五端文档截图素材
```

### 构建前置条件

- **Rust**：`1.99.0`（仓库根目录已通过 [`rust-toolchain.toml`](rust-toolchain.toml) 固定）
- **Bern CLI**：`0.3.7`（请参考 [AimesSoft/Bern](https://github.com/AimesSoft/Bern) 安装对应版本 CLI）
- **平台工具链**：C/C++17 编译器及目标平台对应 SDK（macOS/iOS 需 Xcode，Windows 需 MSVC + Windows SDK，Linux 需 GTK 4 + libadwaita 开发库，Android 需 Android SDK & NDK）

### 常用命令

```bash
# 1. 检查协议、UI、多语言覆盖与工程配置
bern check

# 2. 按目标平台构建应用
bern build --target macos
bern build --target windows
bern build --target linux
bern build --target android
bern build --target ios

# 3. 打包各平台发行产物（.dmg / -setup.exe & .zip / .deb & .tar.gz / .apk / .ipa）
bern package --target macos
bern package --target windows
bern package --target linux
bern package --target android
bern package --target ios
```

---

## 🙏 致谢与开源协议

### 致谢

- **恒烈 / Henglie / EternalBlaze** — 原项目 [Henglie/Evihcra](https://github.com/Henglie/Evihcra) 的作者，创造了充满巧思的反向压缩算法、Bloatli 编码器与零依赖 C/C++17 核心引擎。
- **[AimesSoft/Bern](https://github.com/AimesSoft/Bern)** — 提供 Rust 声明式跨平台原生 UI 编译框架，让一套代码得以直接驱动五端原生控件。
- **上游核心静态链接的开源组件**：
  - **Mbed TLS 3.6.5**（Apache-2.0）— 提供 AES、SHA-1 / SHA-256、HMAC / PBKDF2 等加密算法实现。
  - **Google Brotli 1.2.1**（MIT）— 提供标准 Brotli 解码器与公共模块。

### 开源协议

本项目采用 **Apache License 2.0** 开源发布，完整协议文本与第三方开源声明请参阅 [`LICENSE`](LICENSE) 与 [`NOTICE`](NOTICE)。
