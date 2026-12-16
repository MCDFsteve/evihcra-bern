//! Protocol of Evihcra: shared value types, read-only state and commands
//! between the Rust engine, every native UI frontend and external channels.

/// Commands and state of the Evihcra archive engine.
#[bern::protocol(namespace = "evihcra", version = 1)]
pub mod evihcra {
    use bern::prelude::*;

    /// Window appearance preference (exact Bern variant names: System / Light / Dark).
    #[value]
    pub enum Appearance {
        #[label(tr! {
            "zh-Hans" => "跟随系统",
            "en" => "System",
            "ja" => "システムに従う",
            "ko" => "시스템 설정",
            "fr" => "Système",
            "ru" => "Системное",
            "tr" => "Sistem"
        })]
        System,
        #[label(tr! {
            "zh-Hans" => "浅色",
            "en" => "Light",
            "ja" => "ライト",
            "ko" => "밝게",
            "fr" => "Clair",
            "ru" => "Светлое",
            "tr" => "Açık"
        })]
        Light,
        #[label(tr! {
            "zh-Hans" => "深色",
            "en" => "Dark",
            "ja" => "ダーク",
            "ko" => "어둡게",
            "fr" => "Sombre",
            "ru" => "Тёмное",
            "tr" => "Koyu"
        })]
        Dark,
    }

    /// Supported GUI archive formats in exact upstream order and display names.
    #[value]
    pub enum ArchiveFormat {
        #[label(tr! {
            "zh-Hans" => "ZIP", "en" => "ZIP", "ja" => "ZIP", "ko" => "ZIP",
            "fr" => "ZIP", "ru" => "ZIP", "tr" => "ZIP"
        })]
        Zip,
        #[label(tr! {
            "zh-Hans" => "7z", "en" => "7z", "ja" => "7z", "ko" => "7z",
            "fr" => "7z", "ru" => "7z", "tr" => "7z"
        })]
        SevenZip,
        #[label(tr! {
            "zh-Hans" => "GZIP", "en" => "GZIP", "ja" => "GZIP", "ko" => "GZIP",
            "fr" => "GZIP", "ru" => "GZIP", "tr" => "GZIP"
        })]
        Gzip,
        #[label(tr! {
            "zh-Hans" => "zlib", "en" => "zlib", "ja" => "zlib", "ko" => "zlib",
            "fr" => "zlib", "ru" => "zlib", "tr" => "zlib"
        })]
        Zlib,
        #[label(tr! {
            "zh-Hans" => "XZ", "en" => "XZ", "ja" => "XZ", "ko" => "XZ",
            "fr" => "XZ", "ru" => "XZ", "tr" => "XZ"
        })]
        Xz,
        #[label(tr! {
            "zh-Hans" => "TAR + GZIP", "en" => "TAR + GZIP", "ja" => "TAR + GZIP", "ko" => "TAR + GZIP",
            "fr" => "TAR + GZIP", "ru" => "TAR + GZIP", "tr" => "TAR + GZIP"
        })]
        TarGz,
        #[label(tr! {
            "zh-Hans" => "TAR + XZ", "en" => "TAR + XZ", "ja" => "TAR + XZ", "ko" => "TAR + XZ",
            "fr" => "TAR + XZ", "ru" => "TAR + XZ", "tr" => "TAR + XZ"
        })]
        TarXz,
        #[label(tr! {
            "zh-Hans" => "TAR + zlib", "en" => "TAR + zlib", "ja" => "TAR + zlib", "ko" => "TAR + zlib",
            "fr" => "TAR + zlib", "ru" => "TAR + zlib", "tr" => "TAR + zlib"
        })]
        TarZlib,
        #[label(tr! {
            "zh-Hans" => "DOCX", "en" => "DOCX", "ja" => "DOCX", "ko" => "DOCX",
            "fr" => "DOCX", "ru" => "DOCX", "tr" => "DOCX"
        })]
        Docx,
        #[label(tr! {
            "zh-Hans" => "XLSX", "en" => "XLSX", "ja" => "XLSX", "ko" => "XLSX",
            "fr" => "XLSX", "ru" => "XLSX", "tr" => "XLSX"
        })]
        Xlsx,
        #[label(tr! {
            "zh-Hans" => "PPTX", "en" => "PPTX", "ja" => "PPTX", "ko" => "PPTX",
            "fr" => "PPTX", "ru" => "PPTX", "tr" => "PPTX"
        })]
        Pptx,
        #[label(tr! {
            "zh-Hans" => "Bloatli (.br)", "en" => "Bloatli (.br)", "ja" => "Bloatli (.br)", "ko" => "Bloatli (.br)",
            "fr" => "Bloatli (.br)", "ru" => "Bloatli (.br)", "tr" => "Bloatli (.br)"
        })]
        Br,
        #[label(tr! {
            "zh-Hans" => "TAR + Bloatli (.tar.br)", "en" => "TAR + Bloatli (.tar.br)", "ja" => "TAR + Bloatli (.tar.br)", "ko" => "TAR + Bloatli (.tar.br)",
            "fr" => "TAR + Bloatli (.tar.br)", "ru" => "TAR + Bloatli (.tar.br)", "tr" => "TAR + Bloatli (.tar.br)"
        })]
        TarBr,
    }

    /// Stream codec choice for formats with selectable codecs (7z).
    #[value]
    pub enum ArchiveCodec {
        #[label(tr! {
            "zh-Hans" => "DEFLATE", "en" => "DEFLATE", "ja" => "DEFLATE", "ko" => "DEFLATE",
            "fr" => "DEFLATE", "ru" => "DEFLATE", "tr" => "DEFLATE"
        })]
        Deflate,
        #[label(tr! {
            "zh-Hans" => "LZMA2", "en" => "LZMA2", "ja" => "LZMA2", "ko" => "LZMA2",
            "fr" => "LZMA2", "ru" => "LZMA2", "tr" => "LZMA2"
        })]
        Lzma2,
    }

    /// Password encryption mode for ZIP and 7z archives.
    #[value]
    pub enum EncryptionMode {
        #[label(tr! {
            "zh-Hans" => "不加密",
            "en" => "None",
            "ja" => "なし",
            "ko" => "없음",
            "fr" => "Aucun",
            "ru" => "Нет",
            "tr" => "Yok"
        })]
        None,
        #[label(tr! {
            "zh-Hans" => "AES-256", "en" => "AES-256", "ja" => "AES-256", "ko" => "AES-256",
            "fr" => "AES-256", "ru" => "AES-256", "tr" => "AES-256"
        })]
        Aes256,
        #[label(tr! {
            "zh-Hans" => "ZipCrypto（弱保护）",
            "en" => "ZipCrypto (weak)",
            "ja" => "ZipCrypto（弱い保護）",
            "ko" => "ZipCrypto (취약)",
            "fr" => "ZipCrypto (faible)",
            "ru" => "ZipCrypto (слабая защита)",
            "tr" => "ZipCrypto (zayıf)"
        })]
        ZipCrypto,
    }

    /// Archive member modification timestamp mode.
    #[value]
    pub enum MtimeMode {
        #[label(tr! {
            "zh-Hans" => "源文件时间",
            "en" => "Source file time",
            "ja" => "元ファイルの日時",
            "ko" => "원본 파일 시간",
            "fr" => "Date du fichier",
            "ru" => "Время файла",
            "tr" => "Kaynak dosya zamanı"
        })]
        Source,
        #[label(tr! {
            "zh-Hans" => "当前系统时间",
            "en" => "System time",
            "ja" => "現在のシステム時刻",
            "ko" => "현재 시스템 시간",
            "fr" => "Heure du système",
            "ru" => "Текущее время",
            "tr" => "Sistem zamanı"
        })]
        Now,
        #[label(tr! {
            "zh-Hans" => "自定义时间",
            "en" => "Custom time",
            "ja" => "カスタム日時",
            "ko" => "사용자 지정 시간",
            "fr" => "Date personnalisée",
            "ru" => "Своё время",
            "tr" => "Özel zaman"
        })]
        Custom,
        #[label(tr! {
            "zh-Hans" => "固定 (1980-01-01)",
            "en" => "Fixed (1980-01-01)",
            "ja" => "固定 (1980-01-01)",
            "ko" => "고정 (1980-01-01)",
            "fr" => "Fixe (1980-01-01)",
            "ru" => "Фикс. (1980-01-01)",
            "tr" => "Sabit (1980-01-01)"
        })]
        Fixed,
    }

    /// Target unit selector matching upstream GUIs (`%` for expansion ratio, or byte units).
    #[value]
    pub enum TargetUnit {
        #[label(tr! {
            "zh-Hans" => "%", "en" => "%", "ja" => "%", "ko" => "%",
            "fr" => "%", "ru" => "%", "tr" => "%"
        })]
        Percent,
        #[label(tr! {
            "zh-Hans" => "B", "en" => "B", "ja" => "B", "ko" => "B",
            "fr" => "B", "ru" => "B", "tr" => "B"
        })]
        Byte,
        #[label(tr! {
            "zh-Hans" => "KiB", "en" => "KiB", "ja" => "KiB", "ko" => "KiB",
            "fr" => "KiB", "ru" => "KiB", "tr" => "KiB"
        })]
        KiB,
        #[label(tr! {
            "zh-Hans" => "MiB", "en" => "MiB", "ja" => "MiB", "ko" => "MiB",
            "fr" => "MiB", "ru" => "MiB", "tr" => "MiB"
        })]
        MiB,
        #[label(tr! {
            "zh-Hans" => "GiB", "en" => "GiB", "ja" => "GiB", "ko" => "GiB",
            "fr" => "GiB", "ru" => "GiB", "tr" => "GiB"
        })]
        GiB,
        #[label(tr! {
            "zh-Hans" => "KB", "en" => "KB", "ja" => "KB", "ko" => "KB",
            "fr" => "KB", "ru" => "KB", "tr" => "KB"
        })]
        KB,
        #[label(tr! {
            "zh-Hans" => "MB", "en" => "MB", "ja" => "MB", "ko" => "MB",
            "fr" => "MB", "ru" => "MB", "tr" => "MB"
        })]
        MB,
        #[label(tr! {
            "zh-Hans" => "GB", "en" => "GB", "ja" => "GB", "ko" => "GB",
            "fr" => "GB", "ru" => "GB", "tr" => "GB"
        })]
        GB,
    }

    /// One file or folder queued for archive creation.
    #[value]
    pub struct InputEntry {
        /// Stable row identity for table/list keys and removal.
        pub id: i64,
        /// Display name of the file or folder.
        #[content]
        pub name: String,
        /// Human-readable binary size (e.g. `203.6 KiB`) or localized folder tag.
        #[content]
        pub size_text: String,
        /// Parent directory or document URI display location.
        #[content]
        pub location: String,
        /// Full path or source URL for tooltips/details.
        #[content]
        pub full_path: String,
        /// Whether this entry is a folder.
        pub is_dir: bool,
        /// Byte size of a regular file (0 for directories).
        pub size_bytes: i64,
    }

    /// Choice item for numeric level pickers (Bloatli level 0..=11).
    #[value]
    pub struct LevelOption {
        pub value: i64,
        #[content]
        pub label: String,
    }

    /// Complete read-only application state observed by all UI frontends.
    #[state]
    pub struct State {
        /// Active window appearance preference.
        pub appearance: Appearance,

        /// Queued input files and folders.
        pub entries: Vec<InputEntry>,
        /// Number of queued input entries.
        pub entry_count: i64,
        /// Whether at least one input entry is queued.
        pub has_entries: bool,
        /// Whether at least one queued row is selected in the desktop table.
        pub has_selection: bool,

        /// Selected archive format.
        pub format: ArchiveFormat,
        /// Selected codec (effective for 7z).
        pub codec: ArchiveCodec,
        /// Selected encryption mode (effective for ZIP and 7z).
        pub encryption: EncryptionMode,
        /// Parsed target expansion percentage (default `300.0`).
        pub target_percent: f64,
        /// Raw editable target value text shown in the text field (ratio or byte-size magnitude).
        #[content]
        pub target_text: String,
        /// Selected target unit (`%` for ratio mode, or a byte unit for target-size mode).
        pub target_unit: TargetUnit,
        /// Whether target byte-size mode is active (`target_unit != TargetUnit::Percent`).
        pub using_target_size: bool,
        /// Whether maximize mode is active for the current format family.
        pub maximize: bool,
        /// Bloatli expansion level (`0..=11`, default `11`).
        pub bloatli_quality: i64,
        /// Static choice list `0..=11` for Bloatli level pickers.
        pub bloatli_levels: Vec<LevelOption>,
        /// Archive member modification time mode.
        pub mtime_mode: MtimeMode,
        /// Custom timestamp text (`YYYY-MM-DD HH:MM:SS`).
        #[content]
        pub custom_mtime: String,
        /// Destination archive file path (or empty for automatic derivation).
        #[content]
        pub output_path: String,
        /// Monotonically incremented whenever the UI should clear its password field.
        pub password_clear_key: i64,

        /// Show codec selector (true only for 7z).
        pub show_codec: bool,
        /// Show Bloatli level selector (true only for `.br` and `.tar.br`).
        pub show_bloatli_quality: bool,
        /// Whether encryption is available for the current format (`zip` or `7z`).
        pub can_encrypt: bool,
        /// Whether `ZipCrypto` is valid for the current format (`zip` only).
        pub allow_zip_crypto: bool,
        /// Whether the password input should be shown (`can_encrypt && encryption != None`).
        pub needs_password: bool,
        /// Whether the current format supports modification timestamps.
        pub can_set_mtime: bool,
        /// Whether the custom timestamp field should be shown (`can_set_mtime && mtime_mode == Custom`).
        pub can_edit_custom_mtime: bool,
        /// Whether the target percentage input is editable (`!maximize`).
        pub can_edit_target: bool,
        /// Dynamic ratio explanation (e.g. `300% = 原始体积的 3 倍`).
        #[content]
        pub multiplier_hint: String,

        /// Whether an estimate or archive creation result is available.
        pub has_result: bool,
        /// True after `create_archive` succeeds; false when only estimated or cleared.
        pub result_is_written: bool,
        /// Formatted original source size (or immediate sum / on-preview notice).
        #[content]
        pub result_source_size: String,
        /// Formatted archive size (`—` when no result).
        #[content]
        pub result_archive_size: String,
        /// Formatted actual expansion ratio (`300.000%`, `—`, or `N/A`).
        #[content]
        pub result_ratio: String,
        /// Whether a signed byte difference from target size is available for the active result.
        pub has_size_difference: bool,
        /// Formatted signed byte difference from target size (e.g. `+128 B`, `-64 B`).
        #[content]
        pub result_size_difference: String,
        /// Most recently written archive output path.
        #[content]
        pub last_output_path: String,
        /// Whether the reveal-in-file-manager action is enabled.
        pub can_reveal_output: bool,
        /// Whether the open/share output action is enabled.
        pub can_share_output: bool,

        /// High-frequency busy state for archive estimation/creation.
        #[stream]
        pub busy: bool,
        /// Normalized progress ratio (`0.0..=1.0`).
        #[stream]
        pub progress: f64,
        /// True while total progress bytes are not yet known.
        #[stream]
        pub progress_indeterminate: bool,
        /// Live status bar message.
        #[stream]
        #[content]
        pub status_text: String,
        /// Whether `status_text` represents an error condition.
        #[stream]
        pub status_is_error: bool,

        /// Selected Bloatli `.br` input path for decompression.
        #[content]
        pub decode_input_path: String,
        /// Selected or derived output path for Bloatli decompression.
        #[content]
        pub decode_output_path: String,
        /// Last successfully decoded Bloatli output file path.
        #[content]
        pub decode_last_output: String,
        /// Whether the last decoded output can be opened in the system archive manager/viewer.
        pub decode_can_open_output: bool,
        /// Whether a Bloatli decode/verify task is running.
        #[stream]
        pub decode_busy: bool,
        /// Live status message of the Bloatli decoder.
        #[stream]
        #[content]
        pub decode_status: String,
        /// Whether `decode_status` represents an error condition.
        #[stream]
        pub decode_is_error: bool,

        /// Evihcra C++ core version string.
        #[content]
        pub core_version: String,
        /// UTC build date embedded at compile time.
        #[content]
        pub build_date: String,
        /// Upstream Evihcra repository URL.
        #[content]
        pub repository_url: String,
        /// C++ compiler identification string.
        #[content]
        pub compiler_info: String,
        /// Target CPU architecture label (e.g. `ARM64`, `x64`).
        #[content]
        pub arch_info: String,
        /// Embedded third-party license summary.
        #[content]
        pub license_summary: String,
        /// Feedback line for About dialog copy actions.
        #[content]
        pub about_feedback: String,
    }

    /// Commands accepted by the Evihcra engine.
    #[commands]
    pub trait Commands {
        /// Add one or more picked files.
        fn add_files(&mut self, sources: Vec<MediaSource>) -> Result<(), CommandError>;

        /// Add a picked folder.
        fn add_folder(&mut self, folder: MediaSource) -> Result<(), CommandError>;

        /// Add a single dropped file or folder.
        fn add_dropped(&mut self, source: MediaSource) -> Result<(), CommandError>;

        /// Remove queued entries by their stable ids.
        fn remove_entries(&mut self, ids: Vec<i64>) -> Result<(), CommandError>;

        /// Remove a single queued entry by its stable id.
        fn remove_entry(&mut self, id: i64) -> Result<(), CommandError>;

        /// Report currently selected entry ids from the UI table.
        #[idempotent]
        fn set_selected_entries(&mut self, ids: Vec<i64>) -> Result<(), CommandError>;

        /// Remove all queued entries and clean up staged copies.
        fn clear_entries(&mut self) -> Result<(), CommandError>;

        /// Change the selected archive format, syncing Bloatli maximize memory,
        /// codec/encryption/mtime constraints, and output filename extension.
        #[idempotent]
        fn set_format(&mut self, format: ArchiveFormat) -> Result<(), CommandError>;

        /// Change the stream codec (used by 7z).
        #[idempotent]
        fn set_codec(&mut self, codec: ArchiveCodec) -> Result<(), CommandError>;

        /// Change the encryption mode (used by ZIP and 7z).
        #[idempotent]
        fn set_encryption(&mut self, encryption: EncryptionMode) -> Result<(), CommandError>;

        /// Set target expansion percentage numerically.
        #[idempotent]
        fn set_target_percent(&mut self, percent: f64) -> Result<(), CommandError>;

        /// Update target expansion text from an editable input field.
        #[idempotent]
        fn set_target_text(&mut self, text: String) -> Result<(), CommandError>;

        /// Switch the target unit (`%` or byte unit), preserving ratio and size text independently.
        #[idempotent]
        fn set_target_unit(&mut self, unit: TargetUnit) -> Result<(), CommandError>;

        /// Toggle maximize mode for the current format family.
        #[idempotent]
        fn set_maximize(&mut self, enabled: bool) -> Result<(), CommandError>;

        /// Set Bloatli expansion level (`0..=11`).
        #[idempotent]
        fn set_bloatli_quality(&mut self, quality: i64) -> Result<(), CommandError>;

        /// Set archive member modification time mode.
        #[idempotent]
        fn set_mtime_mode(&mut self, mode: MtimeMode) -> Result<(), CommandError>;

        /// Set custom modification timestamp text.
        #[idempotent]
        fn set_custom_mtime(&mut self, text: String) -> Result<(), CommandError>;

        /// Set destination output path from a save dialog `MediaSource`.
        #[idempotent]
        fn set_output_source(&mut self, out: MediaSource) -> Result<(), CommandError>;

        /// Set destination output path directly from text input.
        #[idempotent]
        fn set_output_path_text(&mut self, path: String) -> Result<(), CommandError>;

        /// Set and persist window appearance preference.
        #[idempotent]
        fn set_appearance(&mut self, appearance: Appearance) -> Result<(), CommandError>;

        /// Start an asynchronous dry-run size estimation (`plan_archive`).
        fn estimate(&mut self, password: String) -> Result<(), CommandError>;

        /// Start asynchronous archive creation (`create_archive`).
        fn create_archive(&mut self, password: String) -> Result<(), CommandError>;

        /// Cancel any active archive or Bloatli decode task.
        fn cancel_task(&mut self) -> Result<(), CommandError>;

        /// Reveal the last generated output archive in the system file manager.
        fn reveal_output(&mut self) -> Result<(), CommandError>;

        /// Open or share the last generated output archive via the host platform.
        fn open_or_share_output(&mut self) -> Result<(), CommandError>;

        /// Select a `.br` input source for the Bloatli decoder and auto-derive output path.
        fn set_decode_input(&mut self, input: MediaSource) -> Result<(), CommandError>;

        /// Select a destination path for the Bloatli decoder from a save dialog.
        fn set_decode_output(&mut self, output: MediaSource) -> Result<(), CommandError>;

        /// Edit the Bloatli decoder destination path text directly.
        #[idempotent]
        fn set_decode_output_text(&mut self, path: String) -> Result<(), CommandError>;

        /// Start asynchronous Bloatli decoding (or verification when `output` is `None`).
        fn decode_bloatli(
            &mut self,
            input: MediaSource,
            output: Option<MediaSource>,
        ) -> Result<(), CommandError>;

        /// Start asynchronous Bloatli decoding using the current `decode_input_path`
        /// and `decode_output_path` fields.
        fn run_decode_bloatli(&mut self) -> Result<(), CommandError>;

        /// Open the last decoded Bloatli output file in the system viewer / archive manager.
        fn open_decoded_output(&mut self) -> Result<(), CommandError>;

        /// Open the upstream Evihcra GitHub repository in the default browser.
        fn open_repository(&mut self) -> Result<(), CommandError>;

        /// Copy formatted About metadata to the system clipboard.
        fn copy_about_info(&mut self) -> Result<(), CommandError>;

        /// Copy the upstream repository URL to the system clipboard.
        fn copy_repo_url(&mut self) -> Result<(), CommandError>;
    }
}
