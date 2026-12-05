//! Cross-platform file path resolution and Android SAF (`content://`) staging bridge.

use bern::CommandError;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static STAGING_SEQ: AtomicU64 = AtomicU64::new(1);

/// Resolved local filesystem backing for a queued input entry.
#[derive(Clone, Debug)]
pub struct StagedInput {
    /// Original URL or path string for deduplication and display.
    pub source_key: String,
    /// Canonical local path passed to `evihcra_ffi`.
    pub local_path: PathBuf,
    /// Display file/folder name.
    pub name: String,
    /// Display parent location string.
    pub location: String,
    /// Full path or source URL shown in tooltips.
    pub full_path: String,
    /// Whether this input is a directory.
    pub is_dir: bool,
    /// File size in bytes (`0` for directories).
    pub size_bytes: u64,
    /// Temporary staging directory owned by this entry (deleted on removal/drop).
    pub owned_staging_dir: Option<PathBuf>,
}

/// Strip Windows verbatim path prefixes (`\\?\` and `\\?\UNC\`) produced by
/// `std::fs::canonicalize()` on Windows.
///
/// Evihcra's C++ core inspects ancestor components via `std::filesystem::symlink_status()`,
/// which fails with `ERROR_INVALID_PARAMETER` on `\\?\C:`. Removing the verbatim prefix
/// keeps UI paths readable and allows C++ validation to succeed, while leaving Unix paths
/// untouched.
pub fn strip_windows_verbatim_prefix(path: PathBuf) -> PathBuf {
    let Some(text) = path.to_str() else {
        return path;
    };
    if let Some(rest) = text
        .strip_prefix(r"\\?\UNC\")
        .or_else(|| text.strip_prefix(r"\\?\unc\"))
    {
        return PathBuf::from(format!(r"\\{rest}"));
    }
    if let Some(rest) = text.strip_prefix(r"\\?\") {
        return PathBuf::from(rest);
    }
    path
}

/// Canonicalize an existing path, or canonicalize its deepest existing ancestor
/// and append the remaining relative components.
///
/// This resolves macOS `/var -> /private/var` symlinks so Evihcra's C++ core
/// (which rejects symbolic links in input/output paths) accepts temp/cache paths
/// even when the destination file does not yet exist, and strips Windows `\\?\`
/// verbatim prefixes so `std::filesystem::symlink_status()` succeeds on Windows.
pub fn canonicalize_existing_or_parent(path: &Path) -> PathBuf {
    if let Ok(canon) = fs::canonicalize(path) {
        return strip_windows_verbatim_prefix(canon);
    }
    let mut missing = Vec::new();
    let mut cursor = path;
    loop {
        if let Ok(canon) = fs::canonicalize(cursor) {
            let mut result = strip_windows_verbatim_prefix(canon);
            for part in missing.into_iter().rev() {
                result.push(part);
            }
            return result;
        }
        match (cursor.parent(), cursor.file_name()) {
            (Some(parent), Some(name)) if parent != cursor => {
                missing.push(name.to_os_string());
                cursor = parent;
            }
            _ => return strip_windows_verbatim_prefix(path.to_path_buf()),
        }
    }
}

/// Base directory for temporary SAF staging files and intermediate archives.
pub fn staging_root() -> PathBuf {
    let base = bern::storage::cache_dir()
        .or_else(bern::platform::external_files_dir)
        .unwrap_or_else(std::env::temp_dir);
    canonicalize_existing_or_parent(&base).join("evihcra-staging")
}

/// Allocate a fresh, unique temporary staging directory.
pub fn allocate_staging_dir(prefix: &str) -> Result<PathBuf, CommandError> {
    let seq = STAGING_SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = staging_root().join(format!("{prefix}-{}-{seq}", std::process::id()));
    fs::create_dir_all(&dir).map_err(|error| {
        CommandError::new(
            "staging_failed",
            format!("cannot create staging directory {}: {error}", dir.display()),
        )
    })?;
    Ok(canonicalize_existing_or_parent(&dir))
}

/// Default writable directory for auto-derived output archives.
pub fn default_output_dir(first_local_input: Option<&Path>) -> PathBuf {
    #[cfg(target_os = "ios")]
    {
        let _ = first_local_input;
        if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
            let docs = home.join("Documents");
            if fs::create_dir_all(&docs).is_ok() {
                return canonicalize_existing_or_parent(&docs);
            }
        }
        if let Some(data) = bern::storage::data_dir() {
            return canonicalize_existing_or_parent(&data);
        }
        return canonicalize_existing_or_parent(&std::env::temp_dir());
    }

    #[cfg(target_os = "android")]
    {
        let _ = first_local_input;
        if let Some(ext) = bern::platform::external_files_dir() {
            let out = ext.join("Evihcra");
            if fs::create_dir_all(&out).is_ok() {
                return canonicalize_existing_or_parent(&out);
            }
            return canonicalize_existing_or_parent(&ext);
        }
        if let Some(data) = bern::storage::data_dir() {
            return canonicalize_existing_or_parent(&data);
        }
        return canonicalize_existing_or_parent(&std::env::temp_dir());
    }

    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    {
        if let Some(parent) = first_local_input
            .and_then(Path::parent)
            .filter(|p| !p.as_os_str().is_empty() && p.is_dir())
        {
            return canonicalize_existing_or_parent(parent);
        }
        if let Some(home) = std::env::var_os("HOME")
            .or_else(|| std::env::var_os("USERPROFILE"))
            .map(PathBuf::from)
        {
            let docs = home.join("Documents");
            if docs.is_dir() {
                return canonicalize_existing_or_parent(&docs);
            }
            if home.is_dir() {
                return canonicalize_existing_or_parent(&home);
            }
        }
        canonicalize_existing_or_parent(&std::env::temp_dir())
    }
}

/// Sanitize a single filename component coming from a document provider.
fn sanitize_component(name: &str, fallback: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if matches!(c, '/' | '\\' | ':' | '\0') || c.is_control() {
                '_'
            } else {
                c
            }
        })
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() || trimmed == "." || trimmed == ".." {
        fallback.to_string()
    } else {
        trimmed.to_string()
    }
}

/// Shorten a parent directory path for display (abbreviating `$HOME` as `~` on Unix).
pub fn display_location(path: &Path) -> String {
    let parent = path.parent().unwrap_or(path);
    #[cfg(unix)]
    if let Some(home) = std::env::var_os("HOME").map(PathBuf::from) {
        let canon_home = fs::canonicalize(&home).unwrap_or(home);
        if let Ok(rel) = parent.strip_prefix(&canon_home) {
            if rel.as_os_str().is_empty() {
                return "~".to_string();
            }
            return format!("~/{}", rel.display());
        }
    }
    parent.to_string_lossy().into_owned()
}

/// Resolve a `MediaSource` URL (local `file://`, raw local path, or virtual
/// `content://` document/tree URI) into a local path readable by `evihcra_ffi`.
pub fn resolve_input_source(url_or_path: &str, prefer_dir: bool) -> Result<StagedInput, CommandError> {
    let trimmed = url_or_path.trim();
    if trimmed.is_empty() {
        return Err(CommandError::new("invalid_source", "empty input source"));
    }

    // 1. Local `file://` URL or plain filesystem path.
    let local_candidate = bern::files::file_path(trimmed).or_else(|| {
        if !trimmed.contains("://") && !trimmed.starts_with("content:") && !trimmed.starts_with("blob:") {
            Some(PathBuf::from(trimmed))
        } else {
            None
        }
    });

    if let Some(path) = local_candidate {
        let canonical = canonicalize_existing_or_parent(&path);
        let meta = fs::metadata(&canonical).map_err(|error| {
            CommandError::new(
                "source_unavailable",
                format!("cannot read {}: {error}", canonical.display()),
            )
        })?;
        let is_dir = meta.is_dir();
        let size_bytes = if is_dir { 0 } else { meta.len() };
        let name = canonical
            .file_name()
            .and_then(|n| n.to_str())
            .map(str::to_string)
            .unwrap_or_else(|| canonical.to_string_lossy().into_owned());
        let location = display_location(&canonical);
        let full_path = canonical.to_string_lossy().into_owned();
        return Ok(StagedInput {
            source_key: full_path.clone(),
            local_path: canonical,
            name,
            location,
            full_path,
            is_dir,
            size_bytes,
            owned_staging_dir: None,
        });
    }

    // 2. Virtual document or folder URI (e.g. Android `content://`).
    let staging_dir = allocate_staging_dir("input")?;
    let is_folder = prefer_dir || bern::files::list(trimmed).is_ok();

    if is_folder {
        // Prefer the platform host's recursive folder importer when available.
        let imported = match bern::platform::import_folder(trimmed, &staging_dir) {
            Ok(root) => canonicalize_existing_or_parent(&root),
            Err(_) => {
                // Fall back to `bern::files::walk` + `bern::files::open`.
                let folder_name = bern::files::name(trimmed)
                    .map(|n| sanitize_component(&n, "folder"))
                    .unwrap_or_else(|| "folder".to_string());
                let root = staging_dir.join(&folder_name);
                fs::create_dir_all(&root).map_err(|error| {
                    let _ = fs::remove_dir_all(&staging_dir);
                    CommandError::new("staging_failed", error.to_string())
                })?;
                let entries = bern::files::walk(trimmed, |_| true).inspect_err(|_| {
                    let _ = fs::remove_dir_all(&staging_dir);
                })?;
                for entry in entries {
                    let mut target = root.clone();
                    for part in entry.path.split('/').filter(|p| !p.is_empty()) {
                        target.push(sanitize_component(part, "_"));
                    }
                    if entry.folder {
                        if let Err(error) = fs::create_dir_all(&target) {
                            let _ = fs::remove_dir_all(&staging_dir);
                            return Err(CommandError::new("staging_failed", error.to_string()));
                        }
                    } else {
                        if let Some(parent) = target.parent()
                            && let Err(error) = fs::create_dir_all(parent)
                        {
                            let _ = fs::remove_dir_all(&staging_dir);
                            return Err(CommandError::new("staging_failed", error.to_string()));
                        }
                        let mut src = match bern::files::open(&entry.url) {
                            Ok(file) => file,
                            Err(error) => {
                                let _ = fs::remove_dir_all(&staging_dir);
                                return Err(error);
                            }
                        };
                        let copy_res = (|| -> io::Result<()> {
                            let mut dst = fs::File::create(&target)?;
                            io::copy(&mut src, &mut dst)?;
                            Ok(())
                        })();
                        if let Err(error) = copy_res {
                            let _ = fs::remove_dir_all(&staging_dir);
                            return Err(CommandError::new("staging_failed", error.to_string()));
                        }
                    }
                }
                canonicalize_existing_or_parent(&root)
            }
        };
        let name = imported
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("folder")
            .to_string();
        return Ok(StagedInput {
            source_key: trimmed.to_string(),
            local_path: imported,
            name,
            location: trimmed.to_string(),
            full_path: trimmed.to_string(),
            is_dir: true,
            size_bytes: 0,
            owned_staging_dir: Some(staging_dir),
        });
    }

    // Virtual single file (`content://` document).
    let file_name = bern::files::name(trimmed)
        .map(|n| sanitize_component(&n, "file"))
        .unwrap_or_else(|| "file".to_string());
    let dest = staging_dir.join(&file_name);
    let mut reader = match bern::files::open(trimmed) {
        Ok(file) => file,
        Err(error) => {
            let _ = fs::remove_dir_all(&staging_dir);
            return Err(error);
        }
    };
    let copy_result = (|| -> io::Result<u64> {
        let mut writer = fs::File::create(&dest)?;
        io::copy(&mut reader, &mut writer)
    })();
    let size_bytes = match copy_result {
        Ok(bytes) => bytes,
        Err(error) => {
            let _ = fs::remove_dir_all(&staging_dir);
            return Err(CommandError::new(
                "staging_failed",
                format!("cannot stage {trimmed}: {error}"),
            ));
        }
    };
    let canonical = canonicalize_existing_or_parent(&dest);
    Ok(StagedInput {
        source_key: trimmed.to_string(),
        local_path: canonical,
        name: file_name,
        location: trimmed.to_string(),
        full_path: trimmed.to_string(),
        is_dir: false,
        size_bytes,
        owned_staging_dir: Some(staging_dir),
    })
}

/// Resolve a `MediaSource` or path string intended as an output destination.
/// Returns `Ok(PathBuf)` for local paths, or `Err(uri)` if it is a virtual URI
/// (e.g. Android `content://` document tree) that needs staging + `export_path`.
pub fn parse_output_target(url_or_path: &str) -> Result<PathBuf, String> {
    let trimmed = url_or_path.trim();
    if let Some(local) = bern::files::file_path(trimmed) {
        return Ok(canonicalize_existing_or_parent(&local));
    }
    if trimmed.contains("://") || trimmed.starts_with("content:") {
        return Err(trimmed.to_string());
    }
    Ok(canonicalize_existing_or_parent(Path::new(trimmed)))
}

/// Remove a staging directory best-effort without failing the caller.
pub fn cleanup_staging_dir(dir: &Path) {
    let _ = fs::remove_dir_all(dir);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strip_windows_verbatim_prefix_handles_drive_and_unc_paths() {
        assert_eq!(
            strip_windows_verbatim_prefix(PathBuf::from(r"\\?\C:\Users\demo\notes.txt")),
            PathBuf::from(r"C:\Users\demo\notes.txt")
        );
        assert_eq!(
            strip_windows_verbatim_prefix(PathBuf::from(r"\\?\UNC\server\share\a.txt")),
            PathBuf::from(r"\\server\share\a.txt")
        );
        assert_eq!(
            strip_windows_verbatim_prefix(PathBuf::from(r"\\?\unc\server\share\a.txt")),
            PathBuf::from(r"\\server\share\a.txt")
        );
        assert_eq!(
            strip_windows_verbatim_prefix(PathBuf::from("/Users/demo/notes.txt")),
            PathBuf::from("/Users/demo/notes.txt")
        );
        assert_eq!(
            strip_windows_verbatim_prefix(PathBuf::from(r"C:\Users\demo\notes.txt")),
            PathBuf::from(r"C:\Users\demo\notes.txt")
        );
    }
}
