//! Evihcra Rust business engine powered by `evihcra-ffi` and Bern's command host.

mod format;
mod staging;

use crate::format::{
    allows_zip_crypto, arch_label, current_ui_language, derive_bloatli_decode_output,
    effective_codec, encryption_core_name, format_compact_number, format_core_name,
    format_delta_pp, format_extension, format_multiplier_hint, format_percentage,
    format_signed_bytes, is_bloatli, is_size_unit, mtime_core_name, parse_target_percent,
    parse_target_size_input, readable_size, replace_output_extension, shows_codec,
    supports_encryption, supports_mtime, unique_non_existing_path,
};
use crate::staging::{
    StagedInput, allocate_staging_dir, canonicalize_existing_or_parent, cleanup_staging_dir,
    default_output_dir, parse_output_target, resolve_input_source,
};
use bern::CommandError;
use bern::media::MediaSource;
use bern::storage::Store;
use bern::wake::Waker;
use evihcra_ffi::{CancelToken, CoreError, DecodeOptions, DecodeResult, Options, Plan};
use evihcra_protocol::evihcra::{
    self, Appearance, ArchiveCodec, ArchiveFormat, EncryptionMode, InputEntry, LevelOption,
    MtimeMode, State, TargetUnit,
};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::ptr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const APPEARANCE_STORAGE_KEY: &str = "appearance";
const LICENSE_SUMMARY: &str =
    "Apache-2.0 · Mbed TLS 3.6.5 (Apache-2.0) · Google Brotli 1.2.1 decoder (MIT)";
const PROGRESS_WAKE_INTERVAL: Duration = Duration::from_millis(60);

/// String wrapper that zeroizes its heap bytes on drop.
struct ZeroizingString(String);

impl ZeroizingString {
    fn new(value: String) -> Self {
        Self(value)
    }

    fn as_str(&self) -> &str {
        &self.0
    }
}

impl Drop for ZeroizingString {
    fn drop(&mut self) {
        // SAFETY: zeroing valid UTF-8 bytes to all-NULs leaves valid UTF-8.
        let bytes = unsafe { self.0.as_bytes_mut() };
        for b in bytes {
            unsafe {
                ptr::write_volatile(b, 0);
            }
        }
    }
}

/// Completed archive task payload delivered from worker thread to engine thread.
struct ArchiveOutcome {
    generation: u64,
    write: bool,
    maximize: bool,
    targeted_size: bool,
    output_display: String,
    result: Result<Plan, CoreError>,
}

/// Completed Bloatli decode payload delivered from worker thread to engine thread.
struct DecodeOutcome {
    generation: u64,
    output_path: Option<String>,
    input_is_tar_br: bool,
    result: Result<DecodeResult, CoreError>,
}

/// Shared synchronization mailbox between worker threads and `EvihcraEngine::wake`.
#[derive(Default)]
struct WorkerMailbox {
    archive_done: u64,
    archive_total: u64,
    archive_progress_dirty: bool,
    archive_finished: Option<ArchiveOutcome>,

    decode_done: u64,
    decode_total: u64,
    decode_progress_dirty: bool,
    decode_finished: Option<DecodeOutcome>,
}

/// Stored metadata for one queued input item (including optional SAF staging cleanup).
struct EntryRecord {
    id: i64,
    staged: StagedInput,
}

impl Drop for EntryRecord {
    fn drop(&mut self) {
        if let Some(dir) = &self.staged.owned_staging_dir {
            cleanup_staging_dir(dir);
        }
    }
}

/// Stateful Evihcra engine implementing `evihcra::Commands` and `evihcra::Engine`.
pub struct EvihcraEngine {
    state: State,
    store: Store,
    entries: Vec<EntryRecord>,
    next_entry_id: i64,

    /// Bloatli dual-state maximize memory (mirrors upstream `showingBloatli` / `inactiveMaximum`).
    showing_bloatli: bool,
    inactive_maximize: bool,

    /// Independently preserved input text across `%` ratio and byte-size modes.
    saved_ratio_text: String,
    saved_size_text: String,

    /// Active cancellation handles & monotonic task generations.
    archive_cancel: Option<CancelToken>,
    archive_generation: u64,
    decode_cancel: Option<CancelToken>,
    decode_generation: u64,

    /// Optional SAF staged file for Bloatli decode input (cleaned up when replaced or dropped).
    decode_input_staging: Option<PathBuf>,

    /// Cached engine waker for background worker notifications.
    waker: Option<Waker>,
    mailbox: Arc<Mutex<WorkerMailbox>>,

    /// Set true when the last `wake` updated only `#[stream]` progress fields.
    last_wake_quiet: bool,
}

impl Default for EvihcraEngine {
    fn default() -> Self {
        Self::with_store(Store::host())
    }
}

impl Drop for EvihcraEngine {
    fn drop(&mut self) {
        if let Some(token) = &self.archive_cancel {
            token.cancel();
        }
        if let Some(token) = &self.decode_cancel {
            token.cancel();
        }
        if let Some(dir) = self.decode_input_staging.take() {
            cleanup_staging_dir(&dir);
        }
    }
}

impl EvihcraEngine {
    /// Construct an engine backed by a specific persistence store (used in tests).
    pub fn with_store(store: Store) -> Self {
        let appearance = load_appearance(&store);
        let lang = current_ui_language();
        let bloatli_levels = (0..=11)
            .map(|level| LevelOption {
                value: level,
                label: level.to_string(),
            })
            .collect();

        let mut engine = Self {
            state: State {
                appearance,
                entries: Vec::new(),
                entry_count: 0,
                has_entries: false,
                has_selection: false,
                format: ArchiveFormat::Zip,
                codec: ArchiveCodec::Deflate,
                encryption: EncryptionMode::None,
                target_percent: 300.0,
                target_text: "300".to_string(),
                target_unit: TargetUnit::Percent,
                using_target_size: false,
                maximize: false,
                bloatli_quality: 11,
                bloatli_levels,
                mtime_mode: MtimeMode::Source,
                custom_mtime: String::new(),
                output_path: String::new(),
                password_clear_key: 0,
                show_codec: false,
                show_bloatli_quality: false,
                can_encrypt: true,
                allow_zip_crypto: true,
                needs_password: false,
                can_set_mtime: true,
                can_edit_custom_mtime: false,
                can_edit_target: true,
                multiplier_hint: format_multiplier_hint("300", false, false, &lang),
                has_result: false,
                result_is_written: false,
                result_source_size: "0 B".to_string(),
                result_archive_size: "—".to_string(),
                result_ratio: "—".to_string(),
                has_size_difference: false,
                result_size_difference: String::new(),
                last_output_path: String::new(),
                can_reveal_output: false,
                can_share_output: false,
                busy: false,
                progress: 0.0,
                progress_indeterminate: false,
                status_text: evihcra_ffi::text("ready_short", &lang),
                status_is_error: false,
                decode_input_path: String::new(),
                decode_output_path: String::new(),
                decode_last_output: String::new(),
                decode_can_open_output: false,
                decode_busy: false,
                decode_status: String::new(),
                decode_is_error: false,
                core_version: evihcra_ffi::version().to_string(),
                build_date: evihcra_ffi::build_date().to_string(),
                repository_url: evihcra_ffi::repository().to_string(),
                compiler_info: evihcra_ffi::compiler().to_string(),
                arch_info: arch_label().to_string(),
                license_summary: LICENSE_SUMMARY.to_string(),
                about_feedback: String::new(),
            },
            store,
            entries: Vec::new(),
            next_entry_id: 1,
            showing_bloatli: false,
            inactive_maximize: true,
            saved_ratio_text: "300".to_string(),
            saved_size_text: "10".to_string(),
            archive_cancel: None,
            archive_generation: 0,
            decode_cancel: None,
            decode_generation: 0,
            decode_input_staging: None,
            waker: None,
            mailbox: Arc::new(Mutex::new(WorkerMailbox::default())),
            last_wake_quiet: false,
        };
        engine.recompute_derived();
        engine
    }

    fn capture_waker(&mut self) -> Option<Waker> {
        if let Some(current) = bern::wake::waker() {
            self.waker = Some(current);
        }
        self.waker.clone()
    }

    fn recompute_derived(&mut self) {
        let lang = current_ui_language();
        let fmt = &self.state.format;
        self.state.show_codec = shows_codec(fmt);
        self.state.show_bloatli_quality = is_bloatli(fmt);
        self.state.can_encrypt = supports_encryption(fmt);
        self.state.allow_zip_crypto = allows_zip_crypto(fmt);
        self.state.needs_password =
            self.state.can_encrypt && self.state.encryption != EncryptionMode::None;
        self.state.can_set_mtime = supports_mtime(fmt);
        self.state.can_edit_custom_mtime =
            self.state.can_set_mtime && self.state.mtime_mode == MtimeMode::Custom;
        self.state.can_edit_target = !self.state.maximize;
        self.state.using_target_size = is_size_unit(&self.state.target_unit);
        self.state.multiplier_hint = format_multiplier_hint(
            &self.state.target_text,
            self.state.using_target_size,
            self.state.maximize,
            &lang,
        );
        self.state.entry_count = self.state.entries.len() as i64;
        self.state.has_entries = !self.state.entries.is_empty();
        let has_last = !self.state.last_output_path.is_empty() && !self.state.busy;
        self.state.can_reveal_output = has_last;
        self.state.can_share_output = has_last;
        self.state.decode_can_open_output =
            !self.state.decode_last_output.is_empty() && !self.state.decode_busy;
    }

    /// Recompute immediate original source size display when no result is active.
    fn refresh_idle_source_size(&mut self) {
        let lang = current_ui_language();
        if self.entries.iter().any(|e| e.staged.is_dir) {
            self.state.result_source_size = evihcra_ffi::text("calculated_on_preview", &lang);
        } else {
            let total: u64 = self.entries.iter().map(|e| e.staged.size_bytes).sum();
            self.state.result_source_size = readable_size(total);
        }
    }

    /// Clear preview/result metrics on any option or input change while preserving `last_output_path`.
    fn invalidate_result(&mut self) {
        let lang = current_ui_language();
        self.state.has_result = false;
        self.state.result_is_written = false;
        self.refresh_idle_source_size();
        self.state.result_archive_size = "—".to_string();
        self.state.result_ratio = "—".to_string();
        self.state.has_size_difference = false;
        self.state.result_size_difference.clear();
        if !self.state.busy {
            self.state.status_text = evihcra_ffi::text("ready_short", &lang);
            self.state.status_is_error = false;
            self.state.progress = 0.0;
            self.state.progress_indeterminate = false;
        }
        self.recompute_derived();
    }

    /// Derive a non-colliding default output path from the first queued entry.
    fn derive_default_output_path(&self) -> Option<String> {
        let first = self.entries.first()?;
        let first_local = if first.staged.owned_staging_dir.is_none() {
            Some(first.staged.local_path.as_path())
        } else {
            None
        };
        let dir = default_output_dir(first_local);
        let ext = format_extension(&self.state.format);
        let candidate = dir.join(format!("{}.{ext}", first.staged.name));
        let unique = unique_non_existing_path(candidate);
        Some(canonicalize_existing_or_parent(&unique).to_string_lossy().into_owned())
    }

    /// Add one input URL/path (file or folder), deduplicating by normalized key.
    fn push_input_url(&mut self, url: &str, prefer_dir: bool) -> Result<bool, CommandError> {
        if self.state.busy {
            return Ok(false);
        }
        let staged = resolve_input_source(url, prefer_dir)?;
        if self
            .entries
            .iter()
            .any(|existing| existing.staged.source_key == staged.source_key)
        {
            return Ok(false);
        }

        let lang = current_ui_language();
        let id = self.next_entry_id;
        self.next_entry_id += 1;

        let size_text = if staged.is_dir {
            evihcra_ffi::text("folder", &lang)
        } else {
            readable_size(staged.size_bytes)
        };
        let entry = InputEntry {
            id,
            name: staged.name.clone(),
            size_text,
            location: staged.location.clone(),
            full_path: staged.full_path.clone(),
            is_dir: staged.is_dir,
            size_bytes: staged.size_bytes.min(i64::MAX as u64) as i64,
        };
        self.entries.push(EntryRecord { id, staged });
        self.state.entries.push(entry);

        if self.state.output_path.trim().is_empty()
            && let Some(derived) = self.derive_default_output_path()
        {
            self.state.output_path = derived;
        }
        Ok(true)
    }

    fn set_error_status(&mut self, message: impl Into<String>) {
        self.state.status_text = message.into();
        self.state.status_is_error = true;
    }

    /// Launch `plan_archive` (`write = false`) or `create_archive` (`write = true`)
    /// on a dedicated worker thread.
    fn start_archive_task(&mut self, write: bool, password: String) -> Result<(), CommandError> {
        let password = ZeroizingString::new(password);
        let lang = current_ui_language();

        if self.state.busy {
            return Ok(());
        }
        if self.entries.is_empty() {
            let msg = evihcra_ffi::text("input_required", &lang);
            self.set_error_status(msg);
            if write {
                self.state.password_clear_key = self.state.password_clear_key.saturating_add(1);
            }
            return Ok(());
        }

        // Auto-derive output path if currently empty (especially convenient on mobile).
        if self.state.output_path.trim().is_empty()
            && let Some(derived) = self.derive_default_output_path()
        {
            self.state.output_path = derived;
        }
        if self.state.output_path.trim().is_empty() {
            let msg = evihcra_ffi::text("output_required", &lang);
            self.set_error_status(msg);
            if write {
                self.state.password_clear_key = self.state.password_clear_key.saturating_add(1);
            }
            return Ok(());
        }

        // Validate target percentage or target byte size when maximize is unchecked.
        let (target, target_size) = if self.state.maximize {
            (self.state.target_percent.max(1.0), None)
        } else if is_size_unit(&self.state.target_unit) {
            match parse_target_size_input(&self.state.target_text, &self.state.target_unit) {
                Ok(bytes) => (300.0, Some(bytes)),
                Err(err) => {
                    self.set_error_status(format_core_error(&err, &lang));
                    if write {
                        self.state.password_clear_key =
                            self.state.password_clear_key.saturating_add(1);
                    }
                    return Ok(());
                }
            }
        } else {
            match parse_target_percent(&self.state.target_text) {
                Some(valid) => {
                    self.state.target_percent = valid;
                    (valid, None)
                }
                None => {
                    let msg = evihcra_ffi::text("number", &lang);
                    self.set_error_status(msg);
                    if write {
                        self.state.password_clear_key =
                            self.state.password_clear_key.saturating_add(1);
                    }
                    return Ok(());
                }
            }
        };

        // Validate custom mtime if active.
        let (mtime_mode_str, custom_mtime_str) = if self.state.can_set_mtime {
            let mode = mtime_core_name(&self.state.mtime_mode).to_string();
            let custom = if self.state.mtime_mode == MtimeMode::Custom {
                let trimmed = self.state.custom_mtime.trim();
                if trimmed.is_empty() {
                    let msg = evihcra_ffi::text("mtime_invalid", &lang);
                    self.set_error_status(msg);
                    if write {
                        self.state.password_clear_key =
                            self.state.password_clear_key.saturating_add(1);
                    }
                    return Ok(());
                }
                trimmed.to_string()
            } else {
                String::new()
            };
            (mode, custom)
        } else {
            ("source".to_string(), String::new())
        };

        // Resolve output destination: direct local path vs virtual SAF URI requiring export.
        let output_raw = self.state.output_path.trim().to_string();
        let (local_output, saf_export_tree, output_staging_dir) =
            match parse_output_target(&output_raw) {
                Ok(local) => (local, None, None),
                Err(tree_uri) => {
                    let temp_dir = allocate_staging_dir("output")?;
                    let ext = format_extension(&self.state.format);
                    let stem = self
                        .entries
                        .first()
                        .map(|e| e.staged.name.as_str())
                        .unwrap_or("Evihcra");
                    let temp_file = temp_dir.join(format!("{stem}.{ext}"));
                    (temp_file, Some(tree_uri), Some(temp_dir))
                }
            };

        let inputs: Vec<PathBuf> = self
            .entries
            .iter()
            .map(|e| canonicalize_existing_or_parent(&e.staged.local_path))
            .collect();

        let encryption_str = if self.state.can_encrypt {
            encryption_core_name(&self.state.encryption).to_string()
        } else {
            "none".to_string()
        };
        let password_value = if self.state.needs_password {
            password.as_str().to_string()
        } else {
            String::new()
        };
        let bloatli_quality = if is_bloatli(&self.state.format) {
            self.state.bloatli_quality.clamp(0, 11) as i32
        } else {
            11
        };

        let options = Options {
            inputs,
            output: canonicalize_existing_or_parent(&local_output),
            format: format_core_name(&self.state.format).to_string(),
            codec: effective_codec(&self.state.format, &self.state.codec).to_string(),
            encryption: encryption_str,
            password: password_value,
            target,
            tolerance: -1.0,
            maximize: self.state.maximize,
            pure: false,
            max_blocks: 0,
            max_input: 0,
            max_output: 0,
            bloatli_quality,
            mtime_mode: mtime_mode_str,
            custom_mtime: custom_mtime_str,
            target_size,
            size_tolerance: -1,
        };

        let cancel = CancelToken::new();
        self.archive_generation = self.archive_generation.wrapping_add(1);
        let generation = self.archive_generation;
        self.archive_cancel = Some(cancel.clone());

        self.state.busy = true;
        self.state.progress = 0.0;
        self.state.progress_indeterminate = true;
        self.state.status_text = evihcra_ffi::text("working", &lang);
        self.state.status_is_error = false;
        self.recompute_derived();

        let waker = self.capture_waker();
        let mailbox = Arc::clone(&self.mailbox);
        let maximize = self.state.maximize;
        let targeted_size = target_size.is_some();
        let output_display = local_output.to_string_lossy().into_owned();

        let spawn_result = std::thread::Builder::new()
            .name("evihcra-worker".to_string())
            .spawn(move || {
                // Ensure `options.password` is wiped before leaving this thread.
                struct OptionsPasswordGuard(Options);
                impl Drop for OptionsPasswordGuard {
                    fn drop(&mut self) {
                        // SAFETY: zeroing valid UTF-8 bytes leaves valid UTF-8.
                        let bytes = unsafe { self.0.password.as_bytes_mut() };
                        for b in bytes {
                            unsafe {
                                ptr::write_volatile(b, 0);
                            }
                        }
                    }
                }
                let guard = OptionsPasswordGuard(options);

                let mut last_wake = Instant::now() - PROGRESS_WAKE_INTERVAL;
                let mut on_progress = |done: u64, total: u64| {
                    let now = Instant::now();
                    if now.duration_since(last_wake) >= PROGRESS_WAKE_INTERVAL
                        || (total > 0 && done >= total)
                    {
                        last_wake = now;
                        if let Ok(mut box_guard) = mailbox.lock() {
                            box_guard.archive_done = done;
                            box_guard.archive_total = total;
                            box_guard.archive_progress_dirty = true;
                        }
                        if let Some(w) = &waker {
                            w.wake();
                        }
                    }
                };

                let mut result = if write {
                    evihcra_ffi::create_archive(&guard.0, Some(&cancel), Some(&mut on_progress))
                } else {
                    evihcra_ffi::plan_archive(&guard.0, Some(&cancel), Some(&mut on_progress))
                };

                let mut final_output_display = output_display;
                if write
                    && result.is_ok()
                    && let Some(tree_uri) = saf_export_tree
                {
                    match bern::platform::export_path(&guard.0.output, &tree_uri) {
                        Ok(exported_uri) => {
                            final_output_display = exported_uri;
                        }
                        Err(err) => {
                            result = Err(CoreError::new("write", err.message));
                        }
                    }
                }
                if let Some(dir) = output_staging_dir {
                    cleanup_staging_dir(&dir);
                }

                if let Ok(mut box_guard) = mailbox.lock() {
                    box_guard.archive_finished = Some(ArchiveOutcome {
                        generation,
                        write,
                        maximize,
                        targeted_size,
                        output_display: final_output_display,
                        result,
                    });
                }
                if let Some(w) = &waker {
                    w.wake();
                }
            });

        if spawn_result.is_err() {
            self.state.busy = false;
            self.state.progress_indeterminate = false;
            self.archive_cancel = None;
            self.set_error_status(evihcra_ffi::text("worker_failed", &lang));
            if write {
                self.state.password_clear_key = self.state.password_clear_key.saturating_add(1);
            }
            self.recompute_derived();
        }
        Ok(())
    }

    /// Launch `decode_bloatli` asynchronously on a worker thread.
    fn start_decode_task(
        &mut self,
        input_path: PathBuf,
        output_path: Option<PathBuf>,
        input_display: String,
    ) -> Result<(), CommandError> {
        let lang = current_ui_language();
        if self.state.decode_busy {
            return Ok(());
        }

        let input_canon = canonicalize_existing_or_parent(&input_path);
        let output_canon = output_path.map(|p| canonicalize_existing_or_parent(&p));
        let input_is_tar_br = input_display.to_ascii_lowercase().ends_with(".tar.br")
            || input_canon
                .to_string_lossy()
                .to_ascii_lowercase()
                .ends_with(".tar.br");
        let output_display = output_canon
            .as_ref()
            .map(|p| p.to_string_lossy().into_owned());

        let options = match output_canon {
            Some(out) => DecodeOptions::to_file(input_canon, out),
            None => DecodeOptions::validate(input_canon),
        };

        let cancel = CancelToken::new();
        self.decode_generation = self.decode_generation.wrapping_add(1);
        let generation = self.decode_generation;
        self.decode_cancel = Some(cancel.clone());

        self.state.decode_busy = true;
        self.state.decode_is_error = false;
        self.state.decode_status = evihcra_ffi::text("working", &lang);
        self.recompute_derived();

        let waker = self.capture_waker();
        let mailbox = Arc::clone(&self.mailbox);

        let spawn_result = std::thread::Builder::new()
            .name("evihcra-decode".to_string())
            .spawn(move || {
                let mut last_wake = Instant::now() - PROGRESS_WAKE_INTERVAL;
                let mut on_progress = |done: u64, total: u64| {
                    let now = Instant::now();
                    if now.duration_since(last_wake) >= PROGRESS_WAKE_INTERVAL
                        || (total > 0 && done >= total)
                    {
                        last_wake = now;
                        if let Ok(mut box_guard) = mailbox.lock() {
                            box_guard.decode_done = done;
                            box_guard.decode_total = total;
                            box_guard.decode_progress_dirty = true;
                        }
                        if let Some(w) = &waker {
                            w.wake();
                        }
                    }
                };

                let result =
                    evihcra_ffi::decode_bloatli(&options, Some(&cancel), Some(&mut on_progress));

                if let Ok(mut box_guard) = mailbox.lock() {
                    box_guard.decode_finished = Some(DecodeOutcome {
                        generation,
                        output_path: output_display,
                        input_is_tar_br,
                        result,
                    });
                }
                if let Some(w) = &waker {
                    w.wake();
                }
            });

        if spawn_result.is_err() {
            self.state.decode_busy = false;
            self.decode_cancel = None;
            self.state.decode_status = evihcra_ffi::text("worker_failed", &lang);
            self.state.decode_is_error = true;
            self.recompute_derived();
        }
        Ok(())
    }

    fn apply_archive_outcome(&mut self, outcome: ArchiveOutcome) {
        if outcome.generation != self.archive_generation {
            return;
        }
        let lang = current_ui_language();
        self.state.busy = false;
        self.state.progress_indeterminate = false;
        self.archive_cancel = None;

        // Clear password input after every `create_archive` regardless of outcome.
        if outcome.write {
            self.state.password_clear_key = self.state.password_clear_key.saturating_add(1);
        }

        match outcome.result {
            Ok(plan) => {
                self.state.has_result = true;
                self.state.result_is_written = outcome.write;
                self.state.result_source_size = readable_size(plan.source_size);
                self.state.result_archive_size = readable_size(plan.archive_size);
                self.state.result_ratio = if plan.source_size > 0 {
                    format_percentage(plan.ratio)
                } else {
                    evihcra_ffi::text("not_applicable", &lang)
                };
                if outcome.targeted_size {
                    self.state.has_size_difference = true;
                    self.state.result_size_difference = format_signed_bytes(plan.size_error);
                } else {
                    self.state.has_size_difference = false;
                    self.state.result_size_difference.clear();
                }
                self.state.progress = 1.0;
                self.state.status_is_error = false;

                if outcome.write {
                    self.state.last_output_path = outcome.output_display.clone();
                    let done_label = evihcra_ffi::text("done", &lang);
                    self.state.status_text = format!("{done_label}: {}", outcome.output_display);
                } else {
                    let planned_label = evihcra_ffi::text("planned", &lang);
                    if outcome.targeted_size {
                        let diff_label = evihcra_ffi::text("difference", &lang);
                        self.state.status_text = format!(
                            "{planned_label}: {} B  ·  {diff_label}: {}",
                            plan.archive_size,
                            format_signed_bytes(plan.size_error)
                        );
                    } else if plan.source_size > 0 && !outcome.maximize {
                        let diff_label = evihcra_ffi::text("difference", &lang);
                        self.state.status_text = format!(
                            "{planned_label}: {} B  ·  {diff_label}: {}",
                            plan.archive_size,
                            format_delta_pp(plan.error)
                        );
                    } else {
                        self.state.status_text =
                            format!("{planned_label}: {} B", plan.archive_size);
                    }
                }
            }
            Err(err) => {
                self.state.has_result = false;
                self.state.result_is_written = false;
                self.refresh_idle_source_size();
                self.state.result_archive_size = "—".to_string();
                self.state.result_ratio = "—".to_string();
                self.state.has_size_difference = false;
                self.state.result_size_difference.clear();
                self.state.progress = 0.0;
                self.state.status_is_error = !err.is_cancelled();
                self.state.status_text = format_core_error(&err, &lang);
            }
        }
        self.recompute_derived();
    }

    fn apply_decode_outcome(&mut self, outcome: DecodeOutcome) {
        if outcome.generation != self.decode_generation {
            return;
        }
        let lang = current_ui_language();
        self.state.decode_busy = false;
        self.decode_cancel = None;

        match outcome.result {
            Ok(decoded) => {
                self.state.decode_is_error = false;
                if let Some(out) = outcome.output_path {
                    self.state.decode_last_output = out.clone();
                    let label = evihcra_ffi::text("done", &lang);
                    self.state.decode_status = format!(
                        "{label}: {} ({})",
                        out,
                        readable_size(decoded.output_bytes)
                    );
                    let _ = outcome.input_is_tar_br;
                } else {
                    let valid = evihcra_ffi::text("bloatli_valid", &lang);
                    self.state.decode_status =
                        format!("{valid} · {}", readable_size(decoded.output_bytes));
                }
            }
            Err(err) => {
                self.state.decode_is_error = !err.is_cancelled();
                self.state.decode_status = format_core_error(&err, &lang);
            }
        }
        self.recompute_derived();
    }

    fn handle_opened_url(&mut self, url: &str) {
        let lower = url.to_ascii_lowercase();
        let is_br = lower.ends_with(".br")
            || bern::files::name(url).is_some_and(|n| n.to_ascii_lowercase().ends_with(".br"));
        if is_br {
            let _ = self.set_decode_input_url(url);
        } else {
            let _ = self.push_input_url(url, false);
            self.invalidate_result();
        }
    }

    fn set_decode_input_url(&mut self, url: &str) -> Result<(), CommandError> {
        let staged = resolve_input_source(url, false)?;
        if let Some(old_dir) = self.decode_input_staging.take() {
            cleanup_staging_dir(&old_dir);
        }
        let fallback_dir = if staged.owned_staging_dir.is_some() {
            Some(default_output_dir(None))
        } else {
            None
        };
        let derived = derive_bloatli_decode_output(&staged.local_path, fallback_dir.as_deref());
        self.decode_input_staging = staged.owned_staging_dir;
        self.state.decode_input_path = staged.local_path.to_string_lossy().into_owned();
        self.state.decode_output_path = canonicalize_existing_or_parent(&derived)
            .to_string_lossy()
            .into_owned();
        self.state.decode_status.clear();
        self.state.decode_is_error = false;
        self.recompute_derived();
        Ok(())
    }

    fn formatted_about_info(&self) -> String {
        let lang = current_ui_language();
        let app = evihcra_ffi::text("app", &lang);
        let version_label = evihcra_ffi::text("version_label", &lang);
        let arch_lbl = evihcra_ffi::text("architecture", &lang);
        let author = evihcra_ffi::text("author_line", &lang);
        let repo_label = evihcra_ffi::text("repository_label", &lang);
        let build_label = evihcra_ffi::text("build_date", &lang);
        let compiler_label = evihcra_ffi::text("compiler", &lang);
        format!(
            "{app}\n{version_label}: {}\n{arch_lbl}: {}\n{author}\n{repo_label}\n{}\n{build_label}: {}\n{compiler_label}: {}",
            self.state.core_version,
            self.state.arch_info,
            self.state.repository_url,
            self.state.build_date,
            self.state.compiler_info,
        )
    }
}

impl evihcra::Commands for EvihcraEngine {
    fn add_files(&mut self, sources: Vec<MediaSource>) -> Result<(), CommandError> {
        let mut changed = false;
        for src in sources {
            if self.push_input_url(&src.url, false)? {
                changed = true;
            }
        }
        if changed {
            self.invalidate_result();
        }
        Ok(())
    }

    fn add_folder(&mut self, folder: MediaSource) -> Result<(), CommandError> {
        if self.push_input_url(&folder.url, true)? {
            self.invalidate_result();
        }
        Ok(())
    }

    fn add_dropped(&mut self, source: MediaSource) -> Result<(), CommandError> {
        if self.push_input_url(&source.url, false)? {
            self.invalidate_result();
        }
        Ok(())
    }

    fn remove_entries(&mut self, ids: Vec<i64>) -> Result<(), CommandError> {
        if self.state.busy || ids.is_empty() {
            return Ok(());
        }
        let remove_set: HashSet<i64> = ids.into_iter().collect();
        let before = self.entries.len();
        self.entries.retain(|entry| !remove_set.contains(&entry.id));
        self.state
            .entries
            .retain(|entry| !remove_set.contains(&entry.id));
        if self.entries.len() != before {
            self.state.has_selection = false;
            self.invalidate_result();
        }
        Ok(())
    }

    fn remove_entry(&mut self, id: i64) -> Result<(), CommandError> {
        self.remove_entries(vec![id])
    }

    fn set_selected_entries(&mut self, ids: Vec<i64>) -> Result<(), CommandError> {
        self.state.has_selection = ids
            .iter()
            .any(|id| self.entries.iter().any(|entry| entry.id == *id));
        Ok(())
    }

    fn clear_entries(&mut self) -> Result<(), CommandError> {
        if self.state.busy {
            return Ok(());
        }
        if !self.entries.is_empty() {
            self.entries.clear();
            self.state.entries.clear();
            self.state.has_selection = false;
            self.invalidate_result();
        }
        Ok(())
    }

    fn set_format(&mut self, format: ArchiveFormat) -> Result<(), CommandError> {
        if self.state.busy || self.state.format == format {
            return Ok(());
        }

        // Bloatli dual-state maximize toggle memory.
        let now_bloatli = is_bloatli(&format);
        if now_bloatli != self.showing_bloatli {
            std::mem::swap(&mut self.state.maximize, &mut self.inactive_maximize);
            self.showing_bloatli = now_bloatli;
        }

        // Enforce encryption compatibility with the new format (keep valid selection,
        // otherwise reset to `None` and clear password input).
        let enc_valid = match self.state.encryption {
            EncryptionMode::None => true,
            EncryptionMode::Aes256 => supports_encryption(&format),
            EncryptionMode::ZipCrypto => allows_zip_crypto(&format),
        };
        if !enc_valid {
            self.state.encryption = EncryptionMode::None;
            self.state.password_clear_key = self.state.password_clear_key.saturating_add(1);
        }

        // Replace output extension longest-first.
        if !self.state.output_path.trim().is_empty() {
            self.state.output_path = replace_output_extension(&self.state.output_path, &format);
        }

        self.state.format = format;
        self.invalidate_result();
        Ok(())
    }

    fn set_codec(&mut self, codec: ArchiveCodec) -> Result<(), CommandError> {
        if self.state.busy || self.state.codec == codec {
            return Ok(());
        }
        self.state.codec = codec;
        self.invalidate_result();
        Ok(())
    }

    fn set_encryption(&mut self, encryption: EncryptionMode) -> Result<(), CommandError> {
        if self.state.busy {
            return Ok(());
        }
        let coerced = match encryption {
            EncryptionMode::None => EncryptionMode::None,
            EncryptionMode::Aes256 if self.state.can_encrypt => EncryptionMode::Aes256,
            EncryptionMode::ZipCrypto if self.state.allow_zip_crypto => EncryptionMode::ZipCrypto,
            _ => EncryptionMode::None,
        };
        if coerced == EncryptionMode::None && self.state.encryption != EncryptionMode::None {
            self.state.password_clear_key = self.state.password_clear_key.saturating_add(1);
        }
        if self.state.encryption != coerced {
            self.state.encryption = coerced;
            self.invalidate_result();
        }
        Ok(())
    }

    fn set_target_percent(&mut self, percent: f64) -> Result<(), CommandError> {
        if self.state.busy {
            return Ok(());
        }
        if percent.is_finite() && percent > 0.0 {
            if is_size_unit(&self.state.target_unit) {
                self.saved_size_text = self.state.target_text.clone();
                self.state.target_unit = TargetUnit::Percent;
            }
            self.state.target_percent = percent;
            self.state.target_text = format_compact_number(percent);
            self.saved_ratio_text = self.state.target_text.clone();
            self.invalidate_result();
        }
        Ok(())
    }

    fn set_target_text(&mut self, text: String) -> Result<(), CommandError> {
        if self.state.busy || self.state.target_text == text {
            return Ok(());
        }
        if is_size_unit(&self.state.target_unit) {
            self.saved_size_text = text.clone();
        } else {
            self.saved_ratio_text = text.clone();
            if let Some(parsed) = parse_target_percent(&text) {
                self.state.target_percent = parsed;
            }
        }
        self.state.target_text = text;
        self.invalidate_result();
        Ok(())
    }

    fn set_target_unit(&mut self, unit: TargetUnit) -> Result<(), CommandError> {
        if self.state.busy || self.state.target_unit == unit {
            return Ok(());
        }
        let prev_size = is_size_unit(&self.state.target_unit);
        let next_size = is_size_unit(&unit);
        if next_size != prev_size {
            if next_size {
                self.saved_ratio_text = self.state.target_text.clone();
                self.state.target_text = self.saved_size_text.clone();
            } else {
                self.saved_size_text = self.state.target_text.clone();
                self.state.target_text = self.saved_ratio_text.clone();
                if let Some(parsed) = parse_target_percent(&self.state.target_text) {
                    self.state.target_percent = parsed;
                }
            }
        }
        self.state.target_unit = unit;
        self.invalidate_result();
        Ok(())
    }

    fn set_maximize(&mut self, enabled: bool) -> Result<(), CommandError> {
        if self.state.busy || self.state.maximize == enabled {
            return Ok(());
        }
        self.state.maximize = enabled;
        self.invalidate_result();
        Ok(())
    }

    fn set_bloatli_quality(&mut self, quality: i64) -> Result<(), CommandError> {
        if self.state.busy {
            return Ok(());
        }
        let clamped = quality.clamp(0, 11);
        if self.state.bloatli_quality != clamped {
            self.state.bloatli_quality = clamped;
            self.invalidate_result();
        }
        Ok(())
    }

    fn set_mtime_mode(&mut self, mode: MtimeMode) -> Result<(), CommandError> {
        if self.state.busy || !self.state.can_set_mtime {
            return Ok(());
        }
        if mode == MtimeMode::Custom && self.state.custom_mtime.trim().is_empty() {
            self.state.custom_mtime = evihcra_ffi::current_local_time_string();
        }
        if self.state.mtime_mode != mode {
            self.state.mtime_mode = mode;
            self.invalidate_result();
        }
        Ok(())
    }

    fn set_custom_mtime(&mut self, text: String) -> Result<(), CommandError> {
        if self.state.busy || self.state.custom_mtime == text {
            return Ok(());
        }
        self.state.custom_mtime = text;
        self.invalidate_result();
        Ok(())
    }

    fn set_output_source(&mut self, out: MediaSource) -> Result<(), CommandError> {
        if self.state.busy {
            return Ok(());
        }
        let resolved = match parse_output_target(&out.url) {
            Ok(local) => local.to_string_lossy().into_owned(),
            Err(uri) => uri,
        };
        if self.state.output_path != resolved {
            self.state.output_path = resolved;
            self.invalidate_result();
        }
        Ok(())
    }

    fn set_output_path_text(&mut self, path: String) -> Result<(), CommandError> {
        if self.state.busy || self.state.output_path == path {
            return Ok(());
        }
        self.state.output_path = path;
        self.invalidate_result();
        Ok(())
    }

    fn set_appearance(&mut self, appearance: Appearance) -> Result<(), CommandError> {
        if self.state.appearance == appearance {
            return Ok(());
        }
        self.state.appearance = appearance.clone();
        save_appearance(&self.store, &appearance);
        Ok(())
    }

    fn estimate(&mut self, password: String) -> Result<(), CommandError> {
        self.start_archive_task(false, password)
    }

    fn create_archive(&mut self, password: String) -> Result<(), CommandError> {
        self.start_archive_task(true, password)
    }

    fn cancel_task(&mut self) -> Result<(), CommandError> {
        let lang = current_ui_language();
        if let Some(token) = &self.archive_cancel {
            token.cancel();
            self.state.status_text = evihcra_ffi::text("cancel_pending", &lang);
            self.state.status_is_error = false;
        }
        if let Some(token) = &self.decode_cancel {
            token.cancel();
            self.state.decode_status = evihcra_ffi::text("cancel_pending", &lang);
            self.state.decode_is_error = false;
        }
        Ok(())
    }

    fn reveal_output(&mut self) -> Result<(), CommandError> {
        let target = self.state.last_output_path.trim();
        if target.is_empty() {
            return Ok(());
        }
        bern::platform::reveal_path(Path::new(target))
    }

    fn open_or_share_output(&mut self) -> Result<(), CommandError> {
        let target = self.state.last_output_path.trim();
        if target.is_empty() {
            return Ok(());
        }
        bern::platform::open_path(Path::new(target))
    }

    fn set_decode_input(&mut self, input: MediaSource) -> Result<(), CommandError> {
        if self.state.decode_busy {
            return Ok(());
        }
        self.set_decode_input_url(&input.url)
    }

    fn set_decode_output(&mut self, output: MediaSource) -> Result<(), CommandError> {
        if self.state.decode_busy {
            return Ok(());
        }
        let resolved = match parse_output_target(&output.url) {
            Ok(local) => local.to_string_lossy().into_owned(),
            Err(uri) => uri,
        };
        self.state.decode_output_path = resolved;
        Ok(())
    }

    fn set_decode_output_text(&mut self, path: String) -> Result<(), CommandError> {
        if self.state.decode_busy {
            return Ok(());
        }
        self.state.decode_output_path = path;
        Ok(())
    }

    fn decode_bloatli(
        &mut self,
        input: MediaSource,
        output: Option<MediaSource>,
    ) -> Result<(), CommandError> {
        if self.state.decode_busy {
            return Ok(());
        }
        let staged = resolve_input_source(&input.url, false)?;
        if let Some(old_dir) = self.decode_input_staging.take() {
            cleanup_staging_dir(&old_dir);
        }
        let local_input = staged.local_path.clone();
        self.decode_input_staging = staged.owned_staging_dir;
        self.state.decode_input_path = local_input.to_string_lossy().into_owned();

        let local_output = match output {
            Some(out_src) => match parse_output_target(&out_src.url) {
                Ok(local) => {
                    self.state.decode_output_path = local.to_string_lossy().into_owned();
                    Some(local)
                }
                Err(_) => {
                    let derived =
                        derive_bloatli_decode_output(&local_input, Some(&default_output_dir(None)));
                    self.state.decode_output_path = derived.to_string_lossy().into_owned();
                    Some(derived)
                }
            },
            None => None,
        };

        self.start_decode_task(local_input, local_output, input.url)
    }

    fn run_decode_bloatli(&mut self) -> Result<(), CommandError> {
        if self.state.decode_busy {
            return Ok(());
        }
        let lang = current_ui_language();
        let input_text = self.state.decode_input_path.trim().to_string();
        if input_text.is_empty() {
            self.state.decode_status = evihcra_ffi::text("input_required", &lang);
            self.state.decode_is_error = true;
            return Ok(());
        }
        let input_path = PathBuf::from(&input_text);
        let output_text = self.state.decode_output_path.trim().to_string();
        let output_path = if output_text.is_empty() {
            None
        } else {
            Some(PathBuf::from(output_text))
        };
        self.start_decode_task(input_path, output_path, input_text)
    }

    fn open_decoded_output(&mut self) -> Result<(), CommandError> {
        let target = self.state.decode_last_output.trim();
        if target.is_empty() {
            return Ok(());
        }
        bern::platform::open_path(Path::new(target))
    }

    fn open_repository(&mut self) -> Result<(), CommandError> {
        bern::platform::open_https(&self.state.repository_url)
    }

    fn copy_about_info(&mut self) -> Result<(), CommandError> {
        let lang = current_ui_language();
        let text = self.formatted_about_info();
        match bern::platform::copy_text(&text) {
            Ok(()) => self.state.about_feedback = evihcra_ffi::text("copied", &lang),
            Err(_) => self.state.about_feedback = evihcra_ffi::text("copy_failed", &lang),
        }
        Ok(())
    }

    fn copy_repo_url(&mut self) -> Result<(), CommandError> {
        let lang = current_ui_language();
        match bern::platform::copy_text(&self.state.repository_url) {
            Ok(()) => self.state.about_feedback = evihcra_ffi::text("copied", &lang),
            Err(_) => self.state.about_feedback = evihcra_ffi::text("copy_failed", &lang),
        }
        Ok(())
    }
}

impl evihcra::Engine for EvihcraEngine {
    fn state(&self) -> &State {
        &self.state
    }

    fn wake(&mut self) {
        self.capture_waker();

        let opened = bern::files::take_opened();
        let mut full_state_changed = !opened.is_empty();
        for url in opened {
            self.handle_opened_url(&url);
        }

        let (archive_progress, archive_finished, decode_progress, decode_finished) = {
            let mut guard = self.mailbox.lock().unwrap_or_else(|e| e.into_inner());
            let ap = guard.archive_progress_dirty.then(|| {
                guard.archive_progress_dirty = false;
                (guard.archive_done, guard.archive_total)
            });
            let af = guard.archive_finished.take();
            let dp = guard.decode_progress_dirty.then(|| {
                guard.decode_progress_dirty = false;
                (guard.decode_done, guard.decode_total)
            });
            let df = guard.decode_finished.take();
            (ap, af, dp, df)
        };

        let lang = current_ui_language();

        if let Some((done, total)) = archive_progress
            && self.state.busy
            && archive_finished.is_none()
        {
            let working = evihcra_ffi::text("working", &lang);
            if total > 0 {
                self.state.progress_indeterminate = false;
                self.state.progress = (done as f64 / total as f64).clamp(0.0, 1.0);
                self.state.status_text = format!(
                    "{working} {} / {}",
                    readable_size(done),
                    readable_size(total)
                );
            } else {
                self.state.progress_indeterminate = true;
                self.state.status_text = working;
            }
        }

        if let Some((done, total)) = decode_progress
            && self.state.decode_busy
            && decode_finished.is_none()
        {
            let working = evihcra_ffi::text("working", &lang);
            if total > 0 {
                self.state.decode_status = format!(
                    "{working} {} / {}",
                    readable_size(done),
                    readable_size(total)
                );
            } else {
                self.state.decode_status = working;
            }
        }

        if let Some(outcome) = archive_finished {
            self.apply_archive_outcome(outcome);
            full_state_changed = true;
        }

        if let Some(outcome) = decode_finished {
            self.apply_decode_outcome(outcome);
            full_state_changed = true;
        }

        // Only stream fields changed when no non-stream transition occurred.
        self.last_wake_quiet = !full_state_changed;
    }

    fn quiet(&self) -> bool {
        self.last_wake_quiet
    }
}

fn format_core_error(err: &CoreError, lang: &str) -> String {
    let base = err.localized_message(lang);
    if err.detail.is_empty() || err.detail == err.key {
        base
    } else {
        format!("{base} ({})", err.detail)
    }
}

fn load_appearance(store: &Store) -> Appearance {
    match store.read(APPEARANCE_STORAGE_KEY).ok().flatten() {
        Some(bytes) => match std::str::from_utf8(&bytes).unwrap_or("").trim() {
            "light" => Appearance::Light,
            "dark" => Appearance::Dark,
            _ => Appearance::System,
        },
        None => Appearance::System,
    }
}

fn save_appearance(store: &Store, appearance: &Appearance) {
    let value = match appearance {
        Appearance::System => b"system".as_slice(),
        Appearance::Light => b"light".as_slice(),
        Appearance::Dark => b"dark".as_slice(),
    };
    let _ = store.write(APPEARANCE_STORAGE_KEY, value);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bern::bind::BernValue;
    use bern::{CallContext, Entry, Host, Invocation, Value};
    use evihcra_protocol::evihcra::{Commands, Engine};
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_DIR_SEQ: AtomicU64 = AtomicU64::new(1);

    struct TempTestDir(PathBuf);

    impl TempTestDir {
        fn new(label: &str) -> Self {
            let seq = TEST_DIR_SEQ.fetch_add(1, Ordering::Relaxed);
            let raw = std::env::temp_dir().join(format!(
                "evihcra-core-test-{label}-{}-{seq}",
                std::process::id()
            ));
            fs::create_dir_all(&raw).expect("create temp test dir");
            Self(canonicalize_existing_or_parent(&raw))
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempTestDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn call(host: &Host, command: &str, params: Vec<Value>) -> Result<Value, CommandError> {
        let index = host.resolve(command).expect("registered command");
        host.dispatch_blocking(
            Invocation {
                command: index,
                params,
            },
            CallContext {
                entry: Entry::Test,
                request_id: "test".into(),
            },
        )
        .result
    }

    fn snapshot_field<T: BernValue>(host: &Host, name: &str) -> T {
        let (_, values) = host.snapshot();
        let idx = host
            .descriptor()
            .state_index(name)
            .unwrap_or_else(|| panic!("state field `{name}`"));
        T::from_value(&values[idx]).unwrap_or_else(|e| panic!("decode `{name}`: {e}"))
    }

    fn wait_until(timeout: Duration, mut predicate: impl FnMut() -> bool) {
        let start = Instant::now();
        while start.elapsed() < timeout {
            if predicate() {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("timed out after {timeout:?} waiting for condition");
    }

    #[test]
    fn format_encryption_mtime_and_bloatli_dual_maximize_rules() {
        let dir = TempTestDir::new("rules");
        let mut engine = EvihcraEngine::with_store(Store::directory(dir.path().join("store")));

        // Initial defaults: ZIP, maximize = false, can_encrypt = true, allow_zip_crypto = true.
        assert_eq!(engine.state().format, ArchiveFormat::Zip);
        assert!(!engine.state().maximize);
        assert!(engine.state().can_encrypt);
        assert!(engine.state().allow_zip_crypto);
        assert!(!engine.state().show_codec);
        assert!(!engine.state().show_bloatli_quality);
        assert!(engine.state().can_set_mtime);

        // Select ZipCrypto on ZIP -> switching to 7z must drop ZipCrypto to None and bump clear key.
        engine.set_encryption(EncryptionMode::ZipCrypto).unwrap();
        assert!(engine.state().needs_password);
        let clear_before = engine.state().password_clear_key;
        engine.set_format(ArchiveFormat::SevenZip).unwrap();
        assert_eq!(engine.state().encryption, EncryptionMode::None);
        assert!(!engine.state().allow_zip_crypto);
        assert!(engine.state().show_codec);
        assert_eq!(engine.state().password_clear_key, clear_before + 1);

        // Select AES-256 on 7z -> switching to ZIP preserves AES-256.
        engine.set_encryption(EncryptionMode::Aes256).unwrap();
        engine.set_format(ArchiveFormat::Zip).unwrap();
        assert_eq!(engine.state().encryption, EncryptionMode::Aes256);

        // First switch to Bloatli (.br): maximize flips to true automatically, encryption drops, mtime disabled.
        engine.set_format(ArchiveFormat::Br).unwrap();
        assert!(engine.state().maximize);
        assert!(!engine.state().can_edit_target);
        assert!(engine.state().multiplier_hint.is_empty());
        assert!(engine.state().show_bloatli_quality);
        assert!(!engine.state().can_encrypt);
        assert_eq!(engine.state().encryption, EncryptionMode::None);
        assert!(!engine.state().can_set_mtime);

        // Switch within Bloatli family (.br -> .tar.br): keeps maximize = true, enables mtime.
        engine.set_format(ArchiveFormat::TarBr).unwrap();
        assert!(engine.state().maximize);
        assert!(engine.state().can_set_mtime);

        // Uncheck maximize in Bloatli, switch back to ZIP (still false), check maximize in ZIP,
        // then switch back to Bloatli (remembers false!).
        engine.set_maximize(false).unwrap();
        engine.set_format(ArchiveFormat::Zip).unwrap();
        assert!(!engine.state().maximize);
        engine.set_maximize(true).unwrap();
        engine.set_format(ArchiveFormat::Br).unwrap();
        assert!(!engine.state().maximize);
        engine.set_format(ArchiveFormat::Zip).unwrap();
        assert!(engine.state().maximize);

        // Custom mtime auto-fills local time string when empty.
        assert!(engine.state().custom_mtime.is_empty());
        engine.set_mtime_mode(MtimeMode::Custom).unwrap();
        assert!(!engine.state().custom_mtime.is_empty());
        assert!(engine.state().can_edit_custom_mtime);

        // Multiplier hint formats cleanly without trailing zeros.
        engine.set_maximize(false).unwrap();
        engine.set_target_text("250".into()).unwrap();
        assert!(engine.state().multiplier_hint.contains("250%"));
        assert!(engine.state().multiplier_hint.contains("2.5"));
    }

    #[test]
    fn suffix_stripping_and_default_output_derivation() {
        assert_eq!(
            replace_output_extension("/tmp/report.tar.gz", &ArchiveFormat::SevenZip),
            "/tmp/report.7z"
        );
        assert_eq!(
            replace_output_extension("/tmp/slides.PPTX", &ArchiveFormat::Zip),
            "/tmp/slides.zip"
        );
        assert_eq!(
            replace_output_extension("/tmp/bundle.tar.br", &ArchiveFormat::Gzip),
            "/tmp/bundle.gz"
        );
        assert_eq!(
            replace_output_extension("/tmp/doc.docx", &ArchiveFormat::TarXz),
            "/tmp/doc.tar.xz"
        );
        assert_eq!(readable_size(512), "512 B");
        assert_eq!(readable_size(1536), "1.50 KiB");
        assert_eq!(readable_size(64_410), "62.9 KiB");
        assert_eq!(format_percentage(300.0), "300.000%");

        let dir = TempTestDir::new("derive");
        let sample = dir.path().join("hello.txt");
        fs::write(&sample, b"hello evihcra").unwrap();

        let mut engine = EvihcraEngine::with_store(Store::directory(dir.path().join("store")));
        engine
            .add_files(vec![MediaSource::file(&sample)])
            .expect("add sample file");

        let expected = dir.path().join("hello.txt.zip");
        assert_eq!(PathBuf::from(&engine.state().output_path), expected);

        // Switching format replaces extension cleanly.
        engine.set_format(ArchiveFormat::TarBr).unwrap();
        assert_eq!(
            PathBuf::from(&engine.state().output_path),
            dir.path().join("hello.txt.tar.br")
        );

        // Bloatli decode output path avoids collision with existing file.
        let br_file = dir.path().join("demo.txt.br");
        let existing_out = dir.path().join("demo.txt");
        fs::write(&existing_out, b"existing").unwrap();
        let derived = derive_bloatli_decode_output(&br_file, None);
        assert_eq!(derived, dir.path().join("demo (1).txt"));
    }

    #[test]
    fn estimate_and_create_archive_run_async_via_host() {
        let dir = TempTestDir::new("async-archive");
        let sample = dir.path().join("payload.txt");
        fs::write(&sample, b"Evihcra Bern test payload 0123456789".repeat(40)).unwrap();

        let engine = EvihcraEngine::with_store(Store::directory(dir.path().join("store")));
        let host = Host::start(evihcra::Adapter(engine));

        call(
            &host,
            "evihcra.add_files",
            vec![vec![MediaSource::file(&sample)].to_value()],
        )
        .unwrap();

        // Dry-run estimate must preserve password_clear_key and populate estimate metrics.
        let clear_before: i64 = snapshot_field(&host, "password_clear_key");
        call(&host, "evihcra.estimate", vec![Value::Text(String::new())]).unwrap();
        wait_until(Duration::from_secs(10), || {
            !snapshot_field::<bool>(&host, "busy") && snapshot_field::<bool>(&host, "has_result")
        });
        assert!(!snapshot_field::<bool>(&host, "result_is_written"));
        assert_eq!(
            snapshot_field::<i64>(&host, "password_clear_key"),
            clear_before
        );
        assert!(!snapshot_field::<bool>(&host, "status_is_error"));
        let out_path: String = snapshot_field(&host, "output_path");
        assert!(!Path::new(&out_path).exists());

        // Create archive writes the real file, bumps password_clear_key, and sets last_output_path.
        call(
            &host,
            "evihcra.create_archive",
            vec![Value::Text(String::new())],
        )
        .unwrap();
        wait_until(Duration::from_secs(10), || {
            !snapshot_field::<bool>(&host, "busy")
                && snapshot_field::<bool>(&host, "result_is_written")
        });
        assert_eq!(
            snapshot_field::<i64>(&host, "password_clear_key"),
            clear_before + 1
        );
        let written_path: String = snapshot_field(&host, "last_output_path");
        assert_eq!(written_path, out_path);
        let meta = fs::metadata(&written_path).expect("created archive exists");
        assert!(meta.len() > 2000, "archive should expand beyond source");
        assert!(snapshot_field::<bool>(&host, "can_reveal_output"));
    }

    #[test]
    fn cancel_task_stops_active_archive_job() {
        let dir = TempTestDir::new("cancel");
        let sample = dir.path().join("big.bin");
        // Write 512 KiB of pseudo-random bytes so maximizing to a large ratio takes enough time
        // to observe cancellation cleanly (or finishes without panicking).
        let mut data = vec![0u8; 512 * 1024];
        let mut x = 0x1234_5678u32;
        for byte in &mut data {
            x = x.wrapping_mul(1664525).wrapping_add(1013904223);
            *byte = (x >> 24) as u8;
        }
        fs::write(&sample, &data).unwrap();

        let engine = EvihcraEngine::with_store(Store::directory(dir.path().join("store")));
        let host = Host::start(evihcra::Adapter(engine));

        call(
            &host,
            "evihcra.add_files",
            vec![vec![MediaSource::file(&sample)].to_value()],
        )
        .unwrap();
        call(&host, "evihcra.set_target_percent", vec![Value::Float(5000.0)]).unwrap();
        call(
            &host,
            "evihcra.create_archive",
            vec![Value::Text(String::new())],
        )
        .unwrap();
        call(&host, "evihcra.cancel_task", vec![]).unwrap();

        wait_until(Duration::from_secs(15), || {
            !snapshot_field::<bool>(&host, "busy")
        });
        assert!(!snapshot_field::<bool>(&host, "status_is_error"));
    }

    #[test]
    fn bloatli_create_validate_and_decode_roundtrip() {
        let dir = TempTestDir::new("bloatli");
        let original = dir.path().join("note.txt");
        let payload = b"Bloatli roundtrip verification content\n".repeat(16);
        fs::write(&original, &payload).unwrap();

        let engine = EvihcraEngine::with_store(Store::directory(dir.path().join("store")));
        let host = Host::start(evihcra::Adapter(engine));

        call(
            &host,
            "evihcra.add_files",
            vec![vec![MediaSource::file(&original)].to_value()],
        )
        .unwrap();
        call(
            &host,
            "evihcra.set_format",
            vec![ArchiveFormat::Br.to_value()],
        )
        .unwrap();
        call(&host, "evihcra.set_bloatli_quality", vec![Value::Int(2)]).unwrap();
        call(
            &host,
            "evihcra.create_archive",
            vec![Value::Text(String::new())],
        )
        .unwrap();

        wait_until(Duration::from_secs(10), || {
            !snapshot_field::<bool>(&host, "busy")
                && snapshot_field::<bool>(&host, "result_is_written")
        });
        let br_path: String = snapshot_field(&host, "last_output_path");
        assert!(br_path.ends_with(".br"));

        // 1. Validate stream without writing output (`output = None`).
        call(
            &host,
            "evihcra.decode_bloatli",
            vec![
                MediaSource::file(&br_path).to_value(),
                Option::<MediaSource>::None.to_value(),
            ],
        )
        .unwrap();
        wait_until(Duration::from_secs(10), || {
            !snapshot_field::<bool>(&host, "decode_busy")
                && !snapshot_field::<String>(&host, "decode_status").is_empty()
        });
        assert!(!snapshot_field::<bool>(&host, "decode_is_error"));

        // 2. Decode back to a file and compare byte-for-byte with the original.
        let restored = dir.path().join("restored.txt");
        call(
            &host,
            "evihcra.decode_bloatli",
            vec![
                MediaSource::file(&br_path).to_value(),
                Some(MediaSource::file(&restored)).to_value(),
            ],
        )
        .unwrap();
        wait_until(Duration::from_secs(10), || {
            !snapshot_field::<bool>(&host, "decode_busy")
                && !snapshot_field::<String>(&host, "decode_last_output").is_empty()
        });
        assert!(!snapshot_field::<bool>(&host, "decode_is_error"));
        assert_eq!(fs::read(&restored).unwrap(), payload);
    }

    #[test]
    fn protocol_descriptor_validates_cleanly() {
        evihcra::descriptor().validate().expect("valid descriptor");
    }

    #[test]
    fn opened_bloatli_file_populates_decoder_and_quiet_wake_tracks_changes() {
        let dir = TempTestDir::new("opened-br");
        let br_file = dir.path().join("sample.tar.br");
        fs::write(&br_file, b"placeholder").unwrap();

        let mut engine = EvihcraEngine::with_store(Store::directory(dir.path().join("store")));
        let url = MediaSource::file(&br_file).url;
        engine.handle_opened_url(&url);

        assert_eq!(PathBuf::from(&engine.state().decode_input_path), br_file);
        assert_eq!(
            PathBuf::from(&engine.state().decode_output_path),
            dir.path().join("sample.tar")
        );

        // A wake with no opened files and no completed task reports `quiet() == true`.
        engine.wake();
        assert!(engine.quiet());
    }

    #[test]
    fn target_unit_switching_preserves_inputs_and_plans_byte_size() {
        let dir = TempTestDir::new("target-size");
        let sample = dir.path().join("payload.txt");
        fs::write(&sample, b"Evihcra Bern byte-size target test\n".repeat(128)).unwrap();

        let mut engine = EvihcraEngine::with_store(Store::directory(dir.path().join("store")));
        assert_eq!(engine.state().target_unit, TargetUnit::Percent);
        assert!(!engine.state().using_target_size);
        assert_eq!(engine.state().target_text, "300");

        // Edit ratio, switch to MiB (defaults to "10"), edit to "64" in KiB, switch back to "%".
        engine.set_target_text("450".into()).unwrap();
        engine.set_target_unit(TargetUnit::MiB).unwrap();
        assert!(engine.state().using_target_size);
        assert_eq!(engine.state().target_text, "10");
        engine.set_target_unit(TargetUnit::KiB).unwrap();
        assert_eq!(engine.state().target_text, "10");
        engine.set_target_text("64".into()).unwrap();
        engine.set_target_unit(TargetUnit::Percent).unwrap();
        assert!(!engine.state().using_target_size);
        assert_eq!(engine.state().target_text, "450");
        engine.set_target_unit(TargetUnit::KiB).unwrap();
        assert_eq!(engine.state().target_text, "64");

        // Run async estimate & create through the Bern Host in byte-size mode.
        let host = Host::start(evihcra::Adapter(engine));
        call(
            &host,
            "evihcra.add_files",
            vec![vec![MediaSource::file(&sample)].to_value()],
        )
        .unwrap();
        call(&host, "evihcra.estimate", vec![Value::Text(String::new())]).unwrap();
        wait_until(Duration::from_secs(10), || {
            !snapshot_field::<bool>(&host, "busy") && snapshot_field::<bool>(&host, "has_result")
        });
        assert!(!snapshot_field::<bool>(&host, "status_is_error"));
        assert!(snapshot_field::<bool>(&host, "has_size_difference"));
        let diff_text: String = snapshot_field(&host, "result_size_difference");
        assert!(diff_text.ends_with(" B"), "unexpected diff text: {diff_text}");

        call(
            &host,
            "evihcra.create_archive",
            vec![Value::Text(String::new())],
        )
        .unwrap();
        wait_until(Duration::from_secs(10), || {
            !snapshot_field::<bool>(&host, "busy")
                && snapshot_field::<bool>(&host, "result_is_written")
        });
        assert!(snapshot_field::<bool>(&host, "has_size_difference"));
        let written: String = snapshot_field(&host, "last_output_path");
        let len = fs::metadata(&written).unwrap().len();
        assert!(
            (len as i64 - 65_536).abs() < 4096,
            "expected archive near 64 KiB, got {len}"
        );
    }
}
