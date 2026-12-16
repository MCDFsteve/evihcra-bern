//! Format capability helpers, suffix replacement, binary size formatting,
//! and localized ratio hint generation matching upstream Evihcra conventions.

use evihcra_ffi::CoreError;
use evihcra_protocol::evihcra::{ArchiveCodec, ArchiveFormat, EncryptionMode, MtimeMode, TargetUnit};
use std::path::{Path, PathBuf};

/// Known archive extensions ordered longest-first for case-insensitive stripping.
const KNOWN_SUFFIXES: &[&str] = &[
    ".tar.zlib",
    ".tar.bz2",
    ".tar.gz",
    ".tar.xz",
    ".tar.br",
    ".docx",
    ".xlsx",
    ".pptx",
    ".gzip",
    ".zlib",
    ".zip",
    ".7z",
    ".bz2",
    ".xz",
    ".gz",
    ".br",
];

/// Compound extensions preserved as a unit when numbering colliding filenames.
const COMPOUND_SUFFIXES: &[&str] = &[
    ".tar.zlib",
    ".tar.bz2",
    ".tar.gz",
    ".tar.xz",
    ".tar.br",
];

/// Core engine format identifier passed to `evihcra_ffi::Options::format`.
pub fn format_core_name(format: &ArchiveFormat) -> &'static str {
    match format {
        ArchiveFormat::Zip => "zip",
        ArchiveFormat::SevenZip => "7z",
        ArchiveFormat::Gzip => "gzip",
        ArchiveFormat::Zlib => "zlib",
        ArchiveFormat::Xz => "xz",
        ArchiveFormat::TarGz => "tar.gz",
        ArchiveFormat::TarXz => "tar.xz",
        ArchiveFormat::TarZlib => "tar.zlib",
        ArchiveFormat::Docx => "docx",
        ArchiveFormat::Xlsx => "xlsx",
        ArchiveFormat::Pptx => "pptx",
        ArchiveFormat::Br => "br",
        ArchiveFormat::TarBr => "tar.br",
    }
}

/// Default filename extension (without leading dot) for a format.
pub fn format_extension(format: &ArchiveFormat) -> &'static str {
    match format {
        ArchiveFormat::Gzip => "gz",
        other => format_core_name(other),
    }
}

/// Whether the format belongs to the Bloatli family (`.br` / `.tar.br`).
pub fn is_bloatli(format: &ArchiveFormat) -> bool {
    matches!(format, ArchiveFormat::Br | ArchiveFormat::TarBr)
}

/// Whether the format exposes the codec selector in the GUI (`7z` only).
pub fn shows_codec(format: &ArchiveFormat) -> bool {
    matches!(format, ArchiveFormat::SevenZip)
}

/// Whether the format supports password encryption (`zip` and `7z`).
pub fn supports_encryption(format: &ArchiveFormat) -> bool {
    matches!(format, ArchiveFormat::Zip | ArchiveFormat::SevenZip)
}

/// Whether `ZipCrypto` is permitted for this format (`zip` only).
pub fn allows_zip_crypto(format: &ArchiveFormat) -> bool {
    matches!(format, ArchiveFormat::Zip)
}

/// Whether the format stores member modification timestamps.
pub fn supports_mtime(format: &ArchiveFormat) -> bool {
    !matches!(
        format,
        ArchiveFormat::Zlib | ArchiveFormat::Xz | ArchiveFormat::Br
    )
}

/// Effective codec string passed to the C++ core for `(format, selected_codec)`.
pub fn effective_codec(format: &ArchiveFormat, codec: &ArchiveCodec) -> &'static str {
    match format {
        ArchiveFormat::Br | ArchiveFormat::TarBr => "bloatli",
        ArchiveFormat::Xz | ArchiveFormat::TarXz => "lzma2",
        ArchiveFormat::SevenZip => match codec {
            ArchiveCodec::Deflate => "deflate",
            ArchiveCodec::Lzma2 => "lzma2",
        },
        _ => "deflate",
    }
}

/// Core engine encryption string.
pub fn encryption_core_name(enc: &EncryptionMode) -> &'static str {
    match enc {
        EncryptionMode::None => "none",
        EncryptionMode::Aes256 => "aes256",
        EncryptionMode::ZipCrypto => "zipcrypto",
    }
}

/// Core engine modification time mode string.
pub fn mtime_core_name(mode: &MtimeMode) -> &'static str {
    match mode {
        MtimeMode::Source => "source",
        MtimeMode::Now => "now",
        MtimeMode::Custom => "custom",
        MtimeMode::Fixed => "fixed",
    }
}

/// Whether the selected target unit specifies an absolute archive byte size.
pub fn is_size_unit(unit: &TargetUnit) -> bool {
    !matches!(unit, TargetUnit::Percent)
}

/// Unit suffix string understood by `evihcra::parse_byte_size` (or `"%"`).
pub fn target_unit_suffix(unit: &TargetUnit) -> &'static str {
    match unit {
        TargetUnit::Percent => "%",
        TargetUnit::Byte => "B",
        TargetUnit::KiB => "KiB",
        TargetUnit::MiB => "MiB",
        TargetUnit::GiB => "GiB",
        TargetUnit::KB => "KB",
        TargetUnit::MB => "MB",
        TargetUnit::GB => "GB",
    }
}

/// Strip a known archive suffix (longest-first, case-insensitive) from `filename`.
pub fn strip_known_archive_suffix(filename: &str) -> &str {
    let lower = filename.to_ascii_lowercase();
    for suffix in KNOWN_SUFFIXES {
        if lower.ends_with(suffix) && filename.len() > suffix.len() {
            return &filename[..filename.len() - suffix.len()];
        }
    }
    filename
}

/// Replace any known archive suffix on `path` with the extension of `new_format`.
pub fn replace_output_extension(path: &str, new_format: &ArchiveFormat) -> String {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let p = Path::new(trimmed);
    let Some(file_name) = p.file_name().and_then(|n| n.to_str()) else {
        return trimmed.to_string();
    };
    let stem = strip_known_archive_suffix(file_name);
    let new_name = format!("{stem}.{}", format_extension(new_format));
    match p.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => {
            parent.join(new_name).to_string_lossy().into_owned()
        }
        _ => new_name,
    }
}

/// Derive a default Bloatli decode output path next to `input` (or in `fallback_dir`),
/// stripping `.br` case-insensitively or appending `.out`, and avoiding existing files.
pub fn derive_bloatli_decode_output(input: &Path, fallback_dir: Option<&Path>) -> PathBuf {
    let file_name = input
        .file_name()
        .and_then(|n| n.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("decoded");
    let lower = file_name.to_ascii_lowercase();
    let decoded_name = if lower.ends_with(".br") && file_name.len() > 3 {
        file_name[..file_name.len() - 3].to_string()
    } else {
        format!("{file_name}.out")
    };
    let dir = fallback_dir
        .map(Path::to_path_buf)
        .or_else(|| {
            input
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .map(Path::to_path_buf)
        })
        .unwrap_or_else(std::env::temp_dir);
    unique_non_existing_path(dir.join(decoded_name))
}

/// Split a filename into `(stem, extension_with_dot)` while keeping compound
/// archive suffixes (`.tar.gz`, `.tar.br`, etc.) intact.
fn split_stem_and_ext(file_name: &str) -> (&str, &str) {
    let lower = file_name.to_ascii_lowercase();
    for suffix in COMPOUND_SUFFIXES {
        if lower.ends_with(suffix) && file_name.len() > suffix.len() {
            let split = file_name.len() - suffix.len();
            return (&file_name[..split], &file_name[split..]);
        }
    }
    if let Some(dot) = file_name.rfind('.')
        && dot > 0
    {
        return (&file_name[..dot], &file_name[dot..]);
    }
    (file_name, "")
}

/// If `candidate` already exists on disk, append ` (1)`, ` (2)`, ... before the extension.
pub fn unique_non_existing_path(candidate: PathBuf) -> PathBuf {
    if !candidate.exists() {
        return candidate;
    }
    let parent = candidate
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default();
    let file_name = candidate
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Archive");
    let (stem, ext) = split_stem_and_ext(file_name);
    for index in 1u64..100_000 {
        let numbered = parent.join(format!("{stem} ({index}){ext}"));
        if !numbered.exists() {
            return numbered;
        }
    }
    candidate
}

/// Format byte sizes using Evihcra's binary unit convention (`B`, `KiB`..`EiB`).
/// Values `< 1024` show exact bytes; scaled values `< 10` use 2 decimals, `>= 10` use 1 decimal.
pub fn readable_size(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KiB", "MiB", "GiB", "TiB", "PiB", "EiB"];
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64;
    let mut unit = 0usize;
    while value >= 1024.0 && unit + 1 < UNITS.len() {
        value /= 1024.0;
        unit += 1;
    }
    if value < 10.0 {
        format!("{value:.2} {}", UNITS[unit])
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

/// Format an expansion percentage with 3 decimal places (e.g. `300.000%`).
pub fn format_percentage(ratio: f64) -> String {
    format!("{ratio:.3}%")
}

/// Format target difference in percentage points with explicit sign (e.g. `+0.000 pp`).
pub fn format_delta_pp(delta: f64) -> String {
    format!("{delta:+.3} pp")
}

/// Format target byte-size difference with explicit sign (e.g. `+128 B`, `-64 B`, `+0 B`).
pub fn format_signed_bytes(delta: i64) -> String {
    if delta >= 0 {
        format!("+{delta} B")
    } else {
        format!("{delta} B")
    }
}

/// Format a floating-point number cleanly without trailing fractional zeros.
pub fn format_compact_number(value: f64) -> String {
    if !value.is_finite() {
        return String::new();
    }
    let rounded = (value * 1_000_000.0).round() / 1_000_000.0;
    if (rounded.fract()).abs() < 1e-9 {
        format!("{}", rounded as i64)
    } else {
        let s = format!("{rounded:.6}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// Parse user-entered target percentage text (must be finite and `> 0`).
pub fn parse_target_percent(text: &str) -> Option<f64> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    let value: f64 = trimmed.parse().ok()?;
    (value.is_finite() && value > 0.0).then_some(value)
}

/// Parse user-entered target byte-size magnitude with the selected [`TargetUnit`].
pub fn parse_target_size_input(text: &str, unit: &TargetUnit) -> Result<u64, CoreError> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(CoreError::new("number", "empty target size"));
    }
    let normalized = if !trimmed.contains('.') && trimmed.matches(',').count() == 1 {
        trimmed.replace(',', ".")
    } else {
        trimmed.to_string()
    };
    let combined = format!("{normalized} {}", target_unit_suffix(unit));
    evihcra_ffi::parse_byte_size(&combined, false)
}

/// Build the localized ratio/size explanation hint.
/// Returns an empty string while maximize mode is active so the UI does not
/// show a contradictory fixed-target hint alongside a disabled target field.
pub fn format_multiplier_hint(
    target_text: &str,
    using_size: bool,
    maximize: bool,
    lang: &str,
) -> String {
    if maximize {
        return String::new();
    }
    if using_size {
        return evihcra_ffi::text("size_brief", lang);
    }
    let Some(percent) = parse_target_percent(target_text) else {
        return evihcra_ffi::text("ratio_brief", lang);
    };
    if (percent - 300.0).abs() < 1e-9 {
        return evihcra_ffi::text("ratio_brief", lang);
    }
    let pct = format_compact_number(percent);
    let mult = format_compact_number(percent / 100.0);
    match lang {
        "zh" => format!("{pct}% = 原始体积的 {mult} 倍"),
        "ja" => format!("{pct}% = 元のサイズの {mult} 倍"),
        "ko" => format!("{pct}% = 원본 크기의 {mult}배"),
        "fr" => format!("{pct}% = {mult}× la taille d’origine"),
        "ru" => format!("{pct}% = {mult}× от исходного размера"),
        "ar" => format!("{pct}% = {mult}× من الحجم الأصلي"),
        "tr" => format!("{pct}% = özgün boyutun {mult} katı"),
        _ => format!("{pct}% = {mult}× the original size"),
    }
}

/// Return the normalized Evihcra language code for the current Bern UI language.
pub fn current_ui_language() -> String {
    let raw = bern::platform::ui_language();
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return "zh".to_string();
    }
    evihcra_ffi::language_from_locale(trimmed)
}

/// Return a human-readable architecture tag matching upstream About info.
pub fn arch_label() -> &'static str {
    match std::env::consts::ARCH {
        "aarch64" => "ARM64",
        "x86_64" => "x64",
        "x86" => "x86",
        "arm" => "ARM",
        other => other,
    }
}
