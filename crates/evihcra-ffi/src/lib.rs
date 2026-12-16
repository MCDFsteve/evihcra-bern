//! Safe Rust FFI bindings for the Evihcra C++ core archive engine.

use std::ffi::{c_char, c_void, CStr, CString};
use std::fmt;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::ptr::{self, NonNull};
use std::sync::Arc;

mod sys {
    use std::ffi::{c_char, c_void};

    #[repr(C)]
    pub struct EvihcraCancelToken {
        _private: [u8; 0],
    }

    pub type EvihcraProgressCallback =
        Option<unsafe extern "C" fn(done: u64, total: u64, user_data: *mut c_void)>;

    #[repr(C)]
    pub struct EvihcraOptions {
        pub inputs: *const *const c_char,
        pub input_count: usize,
        pub output: *const c_char,
        pub format: *const c_char,
        pub codec: *const c_char,
        pub encryption: *const c_char,
        pub password: *const c_char,
        pub target: f64,
        pub tolerance: f64,
        pub maximize: bool,
        pub pure: bool,
        pub max_blocks: u64,
        pub max_input: u64,
        pub max_output: u64,
        pub bloatli_quality: i32,
        pub mtime_mode: *const c_char,
        pub custom_mtime: *const c_char,
        pub has_target_size: bool,
        pub target_size: u64,
        pub size_tolerance: i64,
    }

    #[repr(C)]
    pub struct EvihcraMember {
        pub path: *mut c_char,
        pub name: *mut c_char,
        pub size: u64,
        pub directory: bool,
        pub resolved_mtime_unix: i64,
    }

    #[repr(C)]
    pub struct EvihcraEncodingPlan {
        pub width: u32,
        pub blocks: u64,
        pub packed_size: u64,
        pub lower_blocks: u64,
        pub fat_blocks: u64,
        pub xz_blocks: u64,
        pub xz_streams: u64,
        pub gzip_members: u64,
        pub bloatli_dictionary_blocks: u64,
        pub bloatli_full_trees: bool,
        pub bloatli_window: u32,
        pub bloatli_end_marker: bool,
    }

    #[repr(C)]
    pub struct EvihcraPlanResult {
        pub ok: bool,
        pub error_key: *mut c_char,
        pub error_detail: *mut c_char,
        pub source_size: u64,
        pub stream_size: u64,
        pub archive_size: u64,
        pub ratio: f64,
        pub error: f64,
        pub uses_tar: bool,
        pub uses_zip64: bool,
        pub repacked_document: bool,
        pub archive_mtime_unix: i64,
        pub size_error: i64,
        pub members: *mut EvihcraMember,
        pub member_count: usize,
        pub streams: *mut EvihcraEncodingPlan,
        pub stream_count: usize,
        pub plan_json: *mut c_char,
    }

    #[repr(C)]
    pub struct EvihcraDecodeResult {
        pub ok: bool,
        pub error_key: *mut c_char,
        pub error_detail: *mut c_char,
        pub input_bytes: u64,
        pub output_bytes: u64,
    }

    #[repr(C)]
    pub struct EvihcraParseSizeResult {
        pub ok: bool,
        pub error_key: *mut c_char,
        pub error_detail: *mut c_char,
        pub bytes: u64,
    }

    extern "C" {
        pub fn evihcra_cancel_new() -> *mut EvihcraCancelToken;
        pub fn evihcra_cancel_trigger(token: *mut EvihcraCancelToken);
        pub fn evihcra_cancel_reset(token: *mut EvihcraCancelToken);
        pub fn evihcra_cancel_is_cancelled(token: *const EvihcraCancelToken) -> bool;
        pub fn evihcra_cancel_free(token: *mut EvihcraCancelToken);

        pub fn evihcra_plan_archive(
            opts: *const EvihcraOptions,
            cancel: *mut EvihcraCancelToken,
            progress_cb: EvihcraProgressCallback,
            progress_user_data: *mut c_void,
        ) -> EvihcraPlanResult;

        pub fn evihcra_create_archive(
            opts: *const EvihcraOptions,
            cancel: *mut EvihcraCancelToken,
            progress_cb: EvihcraProgressCallback,
            progress_user_data: *mut c_void,
        ) -> EvihcraPlanResult;

        pub fn evihcra_plan_result_free(result: *mut EvihcraPlanResult);

        pub fn evihcra_decode_bloatli(
            input: *const c_char,
            output: *const c_char,
            max_input: u64,
            max_output: u64,
            cancel: *mut EvihcraCancelToken,
            progress_cb: EvihcraProgressCallback,
            progress_user_data: *mut c_void,
        ) -> EvihcraDecodeResult;

        pub fn evihcra_decode_result_free(result: *mut EvihcraDecodeResult);
        pub fn evihcra_parse_byte_size(
            text: *const c_char,
            allow_zero: bool,
        ) -> EvihcraParseSizeResult;
        pub fn evihcra_parse_size_result_free(result: *mut EvihcraParseSizeResult);

        pub fn evihcra_string_free(s: *mut c_char);
        pub fn evihcra_text(key: *const c_char, language: *const c_char) -> *mut c_char;
        pub fn evihcra_languages_count() -> usize;
        pub fn evihcra_language_at(index: usize) -> *const c_char;
        pub fn evihcra_language_name(language: *const c_char) -> *mut c_char;
        pub fn evihcra_language_from_locale(locale_tag: *const c_char) -> *mut c_char;
        pub fn evihcra_supported_language(language: *const c_char) -> bool;
        pub fn evihcra_current_local_time_string() -> *mut c_char;
        pub fn evihcra_version() -> *const c_char;
        pub fn evihcra_repository() -> *const c_char;
        pub fn evihcra_build_date() -> *const c_char;
        pub fn evihcra_compiler() -> *const c_char;
    }
}

/// Error returned by the Evihcra C++ core or FFI validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CoreError {
    /// Machine-readable Evihcra error key (e.g. `"cancelled"`, `"output_exists"`, `"read"`).
    pub key: String,
    /// Additional diagnostic detail (often the key itself or a path/message).
    pub detail: String,
}

impl CoreError {
    pub fn new(key: impl Into<String>, detail: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            detail: detail.into(),
        }
    }

    /// Returns true if the operation was cancelled via [`CancelToken`].
    pub fn is_cancelled(&self) -> bool {
        self.key == "cancelled"
    }

    /// Looks up the localized message for [`Self::key`] in the given language (e.g. `"zh"`, `"en"`).
    pub fn localized_message(&self, language: &str) -> String {
        text(&self.key, language)
    }
}

impl fmt::Display for CoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.detail.is_empty() || self.detail == self.key {
            write!(f, "{}", self.key)
        } else {
            write!(f, "{}: {}", self.key, self.detail)
        }
    }
}

impl std::error::Error for CoreError {}

struct CancelTokenInner {
    ptr: NonNull<sys::EvihcraCancelToken>,
}

// SAFETY: `EvihcraCancelToken` contains only `std::atomic_bool` and all FFI
// operations on it use atomic loads/stores; it is freed only when the last
// `Arc<CancelTokenInner>` drops.
unsafe impl Send for CancelTokenInner {}
unsafe impl Sync for CancelTokenInner {}

impl Drop for CancelTokenInner {
    fn drop(&mut self) {
        unsafe {
            sys::evihcra_cancel_free(self.ptr.as_ptr());
        }
    }
}

/// Thread-safe, cloneable cancellation handle backed by a C++ `std::atomic_bool`.
#[derive(Clone)]
pub struct CancelToken {
    inner: Arc<CancelTokenInner>,
}

impl CancelToken {
    /// Creates a new non-cancelled token.
    pub fn new() -> Self {
        let raw = unsafe { sys::evihcra_cancel_new() };
        let ptr = NonNull::new(raw).expect("allocate EvihcraCancelToken");
        Self {
            inner: Arc::new(CancelTokenInner { ptr }),
        }
    }

    /// Signals cancellation to any operation observing this token.
    pub fn cancel(&self) {
        unsafe {
            sys::evihcra_cancel_trigger(self.inner.ptr.as_ptr());
        }
    }

    /// Resets the token back to the non-cancelled state.
    pub fn reset(&self) {
        unsafe {
            sys::evihcra_cancel_reset(self.inner.ptr.as_ptr());
        }
    }

    /// Returns whether cancellation has been requested.
    pub fn is_cancelled(&self) -> bool {
        unsafe { sys::evihcra_cancel_is_cancelled(self.inner.ptr.as_ptr()) }
    }

    fn as_ptr(&self) -> *mut sys::EvihcraCancelToken {
        self.inner.ptr.as_ptr()
    }
}

impl Default for CancelToken {
    fn default() -> Self {
        Self::new()
    }
}

impl fmt::Debug for CancelToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CancelToken")
            .field("cancelled", &self.is_cancelled())
            .finish()
    }
}

/// Configuration for [`plan_archive`] and [`create_archive`].
#[derive(Debug, Clone)]
pub struct Options {
    pub inputs: Vec<PathBuf>,
    pub output: PathBuf,
    pub format: String,
    pub codec: String,
    pub encryption: String,
    pub password: String,
    pub target: f64,
    pub tolerance: f64,
    pub maximize: bool,
    pub pure: bool,
    pub max_blocks: u64,
    pub max_input: u64,
    pub max_output: u64,
    pub bloatli_quality: i32,
    pub mtime_mode: String,
    pub custom_mtime: String,
    /// Optional target output archive size in bytes (overrides `target`).
    pub target_size: Option<u64>,
    /// Allowed byte error when `target_size` is set (`-1` selects the nearest representable size).
    pub size_tolerance: i64,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            inputs: Vec::new(),
            output: PathBuf::new(),
            format: "zip".to_string(),
            codec: "deflate".to_string(),
            encryption: "none".to_string(),
            password: String::new(),
            target: 300.0,
            tolerance: -1.0,
            maximize: false,
            pure: false,
            max_blocks: 0,
            max_input: 0,
            max_output: 0,
            bloatli_quality: 11,
            mtime_mode: "source".to_string(),
            custom_mtime: String::new(),
            target_size: None,
            size_tolerance: -1,
        }
    }
}

/// Configuration for [`decode_bloatli`].
#[derive(Debug, Clone)]
pub struct DecodeOptions {
    pub input: PathBuf,
    /// When `None`, validates and counts the RFC 7932 stream without writing output.
    pub output: Option<PathBuf>,
    pub max_input: u64,
    pub max_output: u64,
}

impl DecodeOptions {
    /// Creates options to validate/count a Bloatli stream without writing output.
    pub fn validate(input: impl Into<PathBuf>) -> Self {
        Self {
            input: input.into(),
            output: None,
            max_input: 0,
            max_output: 0,
        }
    }

    /// Creates options to decode a Bloatli stream into `output`.
    pub fn to_file(input: impl Into<PathBuf>, output: impl Into<PathBuf>) -> Self {
        Self {
            input: input.into(),
            output: Some(output.into()),
            max_input: 0,
            max_output: 0,
        }
    }
}

/// A single member entry inside an archive plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Member {
    pub path: PathBuf,
    pub name: String,
    pub size: u64,
    pub directory: bool,
    pub resolved_mtime_unix: i64,
}

/// Per-stream encoding parameters computed by the Evihcra planner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EncodingPlan {
    pub width: u32,
    pub blocks: u64,
    pub packed_size: u64,
    pub lower_blocks: u64,
    pub fat_blocks: u64,
    pub xz_blocks: u64,
    pub xz_streams: u64,
    pub gzip_members: u64,
    pub bloatli_dictionary_blocks: u64,
    pub bloatli_full_trees: bool,
    pub bloatli_window: u32,
    pub bloatli_end_marker: bool,
}

/// Result returned by [`plan_archive`] and [`create_archive`].
#[derive(Debug, Clone)]
pub struct Plan {
    pub members: Vec<Member>,
    pub streams: Vec<EncodingPlan>,
    pub source_size: u64,
    pub stream_size: u64,
    pub archive_size: u64,
    pub ratio: f64,
    pub error: f64,
    pub uses_tar: bool,
    pub uses_zip64: bool,
    pub repacked_document: bool,
    pub archive_mtime_unix: i64,
    /// Signed `archive_size - target_size` in bytes when `Options::target_size` was set.
    pub size_error: i64,
    /// Canonical JSON representation produced by `evihcra::plan_json`.
    pub plan_json: String,
}

/// Result returned by [`decode_bloatli`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecodeResult {
    pub input_bytes: u64,
    pub output_bytes: u64,
}

/// RAII wrapper for a null-terminated password buffer that zeroizes memory on drop.
struct ZeroizingCString {
    bytes: Vec<u8>,
}

impl ZeroizingCString {
    fn new(value: &str) -> Result<Self, CoreError> {
        if value.as_bytes().contains(&0) {
            return Err(CoreError::new(
                "invalid_argument",
                "password contains interior NUL byte",
            ));
        }
        let mut bytes = Vec::with_capacity(value.len() + 1);
        bytes.extend_from_slice(value.as_bytes());
        bytes.push(0);
        Ok(Self { bytes })
    }

    fn as_ptr(&self) -> *const c_char {
        self.bytes.as_ptr() as *const c_char
    }
}

impl Drop for ZeroizingCString {
    fn drop(&mut self) {
        for b in &mut self.bytes {
            unsafe {
                ptr::write_volatile(b, 0);
            }
        }
    }
}

struct ProgressContext<'a> {
    callback: &'a mut dyn FnMut(u64, u64),
}

unsafe extern "C" fn progress_trampoline(done: u64, total: u64, user_data: *mut c_void) {
    if user_data.is_null() {
        return;
    }
    let ctx = &mut *(user_data as *mut ProgressContext<'_>);
    let _ = catch_unwind(AssertUnwindSafe(|| {
        (ctx.callback)(done, total);
    }));
}

fn path_to_cstring(path: &Path, label: &str) -> Result<CString, CoreError> {
    let s = path
        .to_str()
        .ok_or_else(|| CoreError::new("unicode", format!("{label} is not valid UTF-8")))?;
    CString::new(s)
        .map_err(|_| CoreError::new("invalid_argument", format!("{label} contains NUL byte")))
}

fn str_to_cstring(value: &str, label: &str) -> Result<CString, CoreError> {
    CString::new(value)
        .map_err(|_| CoreError::new("invalid_argument", format!("{label} contains NUL byte")))
}

unsafe fn copy_cstr(ptr: *const c_char) -> String {
    if ptr.is_null() {
        String::new()
    } else {
        CStr::from_ptr(ptr).to_string_lossy().into_owned()
    }
}

unsafe fn take_owned_string(ptr: *mut c_char) -> String {
    if ptr.is_null() {
        return String::new();
    }
    let s = CStr::from_ptr(ptr).to_string_lossy().into_owned();
    sys::evihcra_string_free(ptr);
    s
}

struct PlanResultGuard(sys::EvihcraPlanResult);

impl Drop for PlanResultGuard {
    fn drop(&mut self) {
        unsafe {
            sys::evihcra_plan_result_free(&mut self.0);
        }
    }
}

struct DecodeResultGuard(sys::EvihcraDecodeResult);

impl Drop for DecodeResultGuard {
    fn drop(&mut self) {
        unsafe {
            sys::evihcra_decode_result_free(&mut self.0);
        }
    }
}

struct ParseSizeResultGuard(sys::EvihcraParseSizeResult);

impl Drop for ParseSizeResultGuard {
    fn drop(&mut self) {
        unsafe {
            sys::evihcra_parse_size_result_free(&mut self.0);
        }
    }
}

fn run_archive_op(
    options: &Options,
    write: bool,
    cancel: Option<&CancelToken>,
    progress: Option<&mut dyn FnMut(u64, u64)>,
) -> Result<Plan, CoreError> {
    let input_cstrings: Vec<CString> = options
        .inputs
        .iter()
        .enumerate()
        .map(|(i, p)| path_to_cstring(p, &format!("inputs[{i}]")))
        .collect::<Result<_, _>>()?;
    let input_ptrs: Vec<*const c_char> = input_cstrings.iter().map(|s| s.as_ptr()).collect();

    let output = path_to_cstring(&options.output, "output")?;
    let format = str_to_cstring(&options.format, "format")?;
    let codec = str_to_cstring(&options.codec, "codec")?;
    let encryption = str_to_cstring(&options.encryption, "encryption")?;
    let password = ZeroizingCString::new(&options.password)?;
    let mtime_mode = str_to_cstring(&options.mtime_mode, "mtime_mode")?;
    let custom_mtime = str_to_cstring(&options.custom_mtime, "custom_mtime")?;

    let ffi_opts = sys::EvihcraOptions {
        inputs: if input_ptrs.is_empty() {
            ptr::null()
        } else {
            input_ptrs.as_ptr()
        },
        input_count: input_ptrs.len(),
        output: output.as_ptr(),
        format: format.as_ptr(),
        codec: codec.as_ptr(),
        encryption: encryption.as_ptr(),
        password: password.as_ptr(),
        target: options.target,
        tolerance: options.tolerance,
        maximize: options.maximize,
        pure: options.pure,
        max_blocks: options.max_blocks,
        max_input: options.max_input,
        max_output: options.max_output,
        bloatli_quality: options.bloatli_quality,
        mtime_mode: mtime_mode.as_ptr(),
        custom_mtime: custom_mtime.as_ptr(),
        has_target_size: options.target_size.is_some(),
        target_size: options.target_size.unwrap_or(0),
        size_tolerance: options.size_tolerance,
    };

    let cancel_ptr = cancel.map_or(ptr::null_mut(), CancelToken::as_ptr);

    let mut progress_ctx = progress.map(|callback| ProgressContext { callback });
    let (progress_cb, progress_data): (sys::EvihcraProgressCallback, *mut c_void) =
        match progress_ctx.as_mut() {
            Some(ctx) => (
                Some(progress_trampoline),
                (ctx as *mut ProgressContext<'_>).cast::<c_void>(),
            ),
            None => (None, ptr::null_mut()),
        };

    let raw = unsafe {
        if write {
            sys::evihcra_create_archive(&ffi_opts, cancel_ptr, progress_cb, progress_data)
        } else {
            sys::evihcra_plan_archive(&ffi_opts, cancel_ptr, progress_cb, progress_data)
        }
    };
    let guard = PlanResultGuard(raw);
    let r = &guard.0;

    if !r.ok {
        let key = unsafe { copy_cstr(r.error_key) };
        let detail = unsafe { copy_cstr(r.error_detail) };
        return Err(CoreError::new(
            if key.is_empty() {
                "internal".to_string()
            } else {
                key
            },
            detail,
        ));
    }

    let mut members = Vec::with_capacity(r.member_count);
    if !r.members.is_null() && r.member_count > 0 {
        let slice = unsafe { std::slice::from_raw_parts(r.members, r.member_count) };
        for m in slice {
            members.push(Member {
                path: PathBuf::from(unsafe { copy_cstr(m.path) }),
                name: unsafe { copy_cstr(m.name) },
                size: m.size,
                directory: m.directory,
                resolved_mtime_unix: m.resolved_mtime_unix,
            });
        }
    }

    let mut streams = Vec::with_capacity(r.stream_count);
    if !r.streams.is_null() && r.stream_count > 0 {
        let slice = unsafe { std::slice::from_raw_parts(r.streams, r.stream_count) };
        for s in slice {
            streams.push(EncodingPlan {
                width: s.width,
                blocks: s.blocks,
                packed_size: s.packed_size,
                lower_blocks: s.lower_blocks,
                fat_blocks: s.fat_blocks,
                xz_blocks: s.xz_blocks,
                xz_streams: s.xz_streams,
                gzip_members: s.gzip_members,
                bloatli_dictionary_blocks: s.bloatli_dictionary_blocks,
                bloatli_full_trees: s.bloatli_full_trees,
                bloatli_window: s.bloatli_window,
                bloatli_end_marker: s.bloatli_end_marker,
            });
        }
    }

    let plan_json = unsafe { copy_cstr(r.plan_json) };

    Ok(Plan {
        members,
        streams,
        source_size: r.source_size,
        stream_size: r.stream_size,
        archive_size: r.archive_size,
        ratio: r.ratio,
        error: r.error,
        uses_tar: r.uses_tar,
        uses_zip64: r.uses_zip64,
        repacked_document: r.repacked_document,
        archive_mtime_unix: r.archive_mtime_unix,
        size_error: r.size_error,
        plan_json,
    })
}

/// Computes an archive expansion plan without writing the output archive.
pub fn plan_archive(
    options: &Options,
    cancel: Option<&CancelToken>,
    progress: Option<&mut dyn FnMut(u64, u64)>,
) -> Result<Plan, CoreError> {
    run_archive_op(options, false, cancel, progress)
}

/// Plans and writes an archive to `options.output`.
pub fn create_archive(
    options: &Options,
    cancel: Option<&CancelToken>,
    progress: Option<&mut dyn FnMut(u64, u64)>,
) -> Result<Plan, CoreError> {
    run_archive_op(options, true, cancel, progress)
}

/// Validates or decodes a Bloatli (`.br`) stream using the pinned Brotli decoder.
pub fn decode_bloatli(
    options: &DecodeOptions,
    cancel: Option<&CancelToken>,
    progress: Option<&mut dyn FnMut(u64, u64)>,
) -> Result<DecodeResult, CoreError> {
    let input = path_to_cstring(&options.input, "input")?;
    let output = match &options.output {
        Some(path) => Some(path_to_cstring(path, "output")?),
        None => None,
    };

    let cancel_ptr = cancel.map_or(ptr::null_mut(), CancelToken::as_ptr);

    let mut progress_ctx = progress.map(|callback| ProgressContext { callback });
    let (progress_cb, progress_data): (sys::EvihcraProgressCallback, *mut c_void) =
        match progress_ctx.as_mut() {
            Some(ctx) => (
                Some(progress_trampoline),
                (ctx as *mut ProgressContext<'_>).cast::<c_void>(),
            ),
            None => (None, ptr::null_mut()),
        };

    let raw = unsafe {
        sys::evihcra_decode_bloatli(
            input.as_ptr(),
            output.as_ref().map_or(ptr::null(), |s| s.as_ptr()),
            options.max_input,
            options.max_output,
            cancel_ptr,
            progress_cb,
            progress_data,
        )
    };
    let guard = DecodeResultGuard(raw);
    let r = &guard.0;

    if !r.ok {
        let key = unsafe { copy_cstr(r.error_key) };
        let detail = unsafe { copy_cstr(r.error_detail) };
        return Err(CoreError::new(
            if key.is_empty() {
                "internal".to_string()
            } else {
                key
            },
            detail,
        ));
    }

    Ok(DecodeResult {
        input_bytes: r.input_bytes,
        output_bytes: r.output_bytes,
    })
}

/// Parses an unsigned byte count with optional `B`, SI (`KB..TB`), or IEC (`K/KiB..T/TiB`) suffix.
pub fn parse_byte_size(text: &str, allow_zero: bool) -> Result<u64, CoreError> {
    let text_c = str_to_cstring(text, "size")?;
    let raw = unsafe { sys::evihcra_parse_byte_size(text_c.as_ptr(), allow_zero) };
    let guard = ParseSizeResultGuard(raw);
    let r = &guard.0;
    if !r.ok {
        let key = unsafe { copy_cstr(r.error_key) };
        let detail = unsafe { copy_cstr(r.error_detail) };
        return Err(CoreError::new(
            if key.is_empty() {
                "number".to_string()
            } else {
                key
            },
            detail,
        ));
    }
    Ok(r.bytes)
}

/// Looks up a localized Evihcra UI/error string by key and language code (default `"zh"`).
pub fn text(key: &str, language: &str) -> String {
    let Ok(key_c) = CString::new(key) else {
        return String::new();
    };
    let Ok(lang_c) = CString::new(language) else {
        return String::new();
    };
    unsafe { take_owned_string(sys::evihcra_text(key_c.as_ptr(), lang_c.as_ptr())) }
}

/// Returns all language codes supported by Evihcra (e.g. `["zh", "en", "ja", ...]`).
pub fn languages() -> Vec<String> {
    let count = unsafe { sys::evihcra_languages_count() };
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let ptr = unsafe { sys::evihcra_language_at(i) };
        if !ptr.is_null() {
            out.push(unsafe { copy_cstr(ptr) });
        }
    }
    out
}

/// Returns the native display name for a language code (e.g. `"zh"` -> `"简体中文"`).
pub fn language_name(language: &str) -> String {
    let Ok(lang_c) = CString::new(language) else {
        return String::new();
    };
    unsafe { take_owned_string(sys::evihcra_language_name(lang_c.as_ptr())) }
}

/// Normalizes a BCP-47 / POSIX locale tag (e.g. `"zh-CN"`, `"ja_JP"`) to a supported language code.
pub fn language_from_locale(locale_tag: &str) -> String {
    let Ok(tag_c) = CString::new(locale_tag) else {
        return "en".to_string();
    };
    unsafe { take_owned_string(sys::evihcra_language_from_locale(tag_c.as_ptr())) }
}

/// Returns whether `language` is in [`languages()`].
pub fn supported_language(language: &str) -> bool {
    let Ok(lang_c) = CString::new(language) else {
        return false;
    };
    unsafe { sys::evihcra_supported_language(lang_c.as_ptr()) }
}

/// Returns the current local time formatted as `"YYYY-MM-DD HH:MM:SS"`.
pub fn current_local_time_string() -> String {
    unsafe { take_owned_string(sys::evihcra_current_local_time_string()) }
}

/// Returns the Evihcra core version string from `VERSION`.
pub fn version() -> &'static str {
    unsafe {
        let ptr = sys::evihcra_version();
        if ptr.is_null() {
            ""
        } else {
            CStr::from_ptr(ptr).to_str().unwrap_or("")
        }
    }
}

/// Returns the upstream Evihcra repository URL.
pub fn repository() -> &'static str {
    unsafe {
        let ptr = sys::evihcra_repository();
        if ptr.is_null() {
            ""
        } else {
            CStr::from_ptr(ptr).to_str().unwrap_or("")
        }
    }
}

/// Returns the UTC build date string embedded at compile time (`YYYY-MM-DD`).
pub fn build_date() -> &'static str {
    unsafe {
        let ptr = sys::evihcra_build_date();
        if ptr.is_null() {
            ""
        } else {
            CStr::from_ptr(ptr).to_str().unwrap_or("")
        }
    }
}

/// Returns the compiler identifier string embedded at compile time.
pub fn compiler() -> &'static str {
    unsafe {
        let ptr = sys::evihcra_compiler();
        if ptr.is_null() {
            ""
        } else {
            CStr::from_ptr(ptr).to_str().unwrap_or("")
        }
    }
}
