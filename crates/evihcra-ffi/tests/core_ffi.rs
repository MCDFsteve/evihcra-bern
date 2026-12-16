use evihcra_ffi::{
    create_archive, current_local_time_string, decode_bloatli, language_from_locale,
    language_name, languages, parse_byte_size, plan_archive, repository, supported_language, text,
    version, CancelToken, DecodeOptions, Options,
};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(name: &str) -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let id = COUNTER.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let base = fs::canonicalize(std::env::temp_dir()).expect("canonicalize temp_dir");
        let path = base.join(format!("evihcra-ffi-test-{pid}-{id}-{name}"));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("create temp test dir");
        Self { path }
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn sample_payload(len: usize) -> Vec<u8> {
    let mut data = Vec::with_capacity(len);
    let mut state: u32 = 0x1234_5678;
    for _ in 0..len {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        data.push((state >> 24) as u8);
    }
    data
}

#[test]
fn plan_and_create_zip_300_percent() {
    let dir = TempDir::new("zip300");
    let input = dir.path.join("样本数据.bin");
    let output = dir.path.join("输出包.zip");

    let payload = sample_payload(64 * 1024);
    fs::write(&input, &payload).expect("write sample input");

    let opts = Options {
        inputs: vec![input.clone()],
        output: output.clone(),
        format: "zip".to_string(),
        codec: "deflate".to_string(),
        target: 300.0,
        ..Options::default()
    };

    let plan = plan_archive(&opts, None, None).expect("plan_archive should succeed");
    assert_eq!(plan.source_size, payload.len() as u64);
    assert_eq!(plan.members.len(), 1);
    assert!(!output.exists(), "plan_archive must not write output file");
    assert!(
        (plan.ratio - 300.0).abs() < 5.0,
        "planned ratio should be near 300%, got {}",
        plan.ratio
    );
    assert!(plan.plan_json.contains("\"ok\":true"));

    let mut progress_events = 0usize;
    let mut last_done = 0u64;
    let mut cb = |done: u64, total: u64| {
        progress_events += 1;
        assert!(done <= total);
        last_done = done;
    };
    let created = create_archive(&opts, None, Some(&mut cb)).expect("create_archive should succeed");

    assert!(output.exists(), "archive file must be created");
    let actual_size = fs::metadata(&output).expect("stat archive").len();
    assert_eq!(actual_size, created.archive_size);
    let actual_ratio = (actual_size as f64) * 100.0 / (payload.len() as f64);
    assert!(
        (actual_ratio - 300.0).abs() < 5.0,
        "actual ratio should be near 300%, got {actual_ratio}"
    );
    assert!(progress_events > 0, "progress callback should fire during archive creation");
    assert_eq!(last_done, payload.len() as u64);
}

#[test]
fn bloatli_encode_and_decode_roundtrip() {
    let dir = TempDir::new("bloatli");
    let input = dir.path.join("hello_世界.txt");
    let encoded = dir.path.join("hello_世界.br");
    let decoded = dir.path.join("restored.txt");

    let original = b"Evihcra Bloatli roundtrip payload!\n".repeat(512);
    fs::write(&input, &original).expect("write bloatli input");

    let opts = Options {
        inputs: vec![input],
        output: encoded.clone(),
        format: "br".to_string(),
        codec: "bloatli".to_string(),
        target: 250.0,
        bloatli_quality: 11,
        ..Options::default()
    };

    let plan = create_archive(&opts, None, None).expect("create bloatli archive");
    assert!(encoded.exists());
    assert!(plan.archive_size > original.len() as u64);

    // 1) Validate without writing output
    let validated =
        decode_bloatli(&DecodeOptions::validate(&encoded), None, None).expect("validate bloatli");
    assert_eq!(validated.input_bytes, plan.archive_size);
    assert_eq!(validated.output_bytes, original.len() as u64);

    // 2) Decode to file with progress callback and verify byte-for-byte equality
    let mut decode_calls = 0usize;
    let mut decode_cb = |done: u64, total: u64| {
        decode_calls += 1;
        assert!(done <= total);
    };
    let result = decode_bloatli(
        &DecodeOptions::to_file(&encoded, &decoded),
        None,
        Some(&mut decode_cb),
    )
    .expect("decode bloatli to file");

    assert_eq!(result.output_bytes, original.len() as u64);
    assert!(decode_calls > 0);
    let restored = fs::read(&decoded).expect("read decoded file");
    assert_eq!(restored, original, "decoded bytes must match original byte-for-byte");
}

#[test]
fn cancel_token_aborts_archive_creation() {
    let dir = TempDir::new("cancel");
    let input = dir.path.join("large.bin");
    let output = dir.path.join("cancelled.zip");

    let payload = sample_payload(256 * 1024);
    fs::write(&input, &payload).expect("write input");

    let opts = Options {
        inputs: vec![input],
        output: output.clone(),
        format: "zip".to_string(),
        codec: "deflate".to_string(),
        target: 300.0,
        ..Options::default()
    };

    // Case 1: Pre-cancelled token immediately stops plan_archive.
    let token = CancelToken::new();
    token.cancel();
    assert!(token.is_cancelled());
    let err = plan_archive(&opts, Some(&token), None).expect_err("pre-cancelled should fail");
    assert!(err.is_cancelled(), "expected cancelled error, got {err:?}");

    // Case 2: Cancel triggered mid-stream from the progress callback stops create_archive cleanly.
    token.reset();
    assert!(!token.is_cancelled());
    let trigger_handle = token.clone();
    let mut fired = 0usize;
    let mut cb = |_done: u64, _total: u64| {
        fired += 1;
        trigger_handle.cancel();
    };
    let err = create_archive(&opts, Some(&token), Some(&mut cb))
        .expect_err("mid-stream cancellation should fail");
    assert!(err.is_cancelled(), "expected cancelled error, got {err:?}");
    assert!(fired > 0, "progress callback should have triggered cancellation");
    assert!(
        !output.exists(),
        "cancelled archive creation must not leave final destination file"
    );
}

#[test]
fn invalid_inputs_return_core_error_without_crashing() {
    let dir = TempDir::new("errors");

    // 1) Missing input file
    let missing_opts = Options {
        inputs: vec![dir.path.join("does-not-exist.bin")],
        output: dir.path.join("out.zip"),
        ..Options::default()
    };
    let err = plan_archive(&missing_opts, None, None).expect_err("missing input must fail");
    assert!(!err.key.is_empty());

    // 2) Unsupported format
    let real_input = dir.path.join("real.txt");
    fs::write(&real_input, b"hello").expect("write real.txt");
    let bad_format_opts = Options {
        inputs: vec![real_input.clone()],
        output: dir.path.join("out.weird"),
        format: "definitely-not-a-format".to_string(),
        ..Options::default()
    };
    let err = plan_archive(&bad_format_opts, None, None).expect_err("bad format must fail");
    assert!(!err.key.is_empty());

    // 3) Invalid Brotli stream passed to decode_bloatli
    let corrupt_br = dir.path.join("corrupt.br");
    fs::write(&corrupt_br, b"not a valid brotli stream at all!!!").expect("write corrupt.br");
    let err = decode_bloatli(&DecodeOptions::validate(&corrupt_br), None, None)
        .expect_err("corrupt brotli must fail");
    assert_eq!(err.key, "bloatli_invalid");
}

#[test]
fn target_byte_size_parsing_and_planning() {
    assert_eq!(parse_byte_size("1024", false).unwrap(), 1024);
    assert_eq!(parse_byte_size("10 KiB", false).unwrap(), 10 * 1024);
    assert_eq!(parse_byte_size("1.5 MiB", false).unwrap(), 1_572_864);
    assert_eq!(parse_byte_size("2 MB", false).unwrap(), 2_000_000);
    assert_eq!(parse_byte_size("0", true).unwrap(), 0);
    assert_eq!(parse_byte_size("0", false).unwrap_err().key, "number");
    assert_eq!(parse_byte_size("abc", false).unwrap_err().key, "number");
    assert_eq!(
        parse_byte_size("999999999999999999999 GiB", false)
            .unwrap_err()
            .key,
        "size_overflow"
    );

    let dir = TempDir::new("target-size");
    let input = dir.path.join("payload.bin");
    let output = dir.path.join("sized.zip");
    let payload = sample_payload(8 * 1024);
    fs::write(&input, &payload).expect("write sample input");

    let target_bytes = 64 * 1024u64;
    let opts = Options {
        inputs: vec![input],
        output: output.clone(),
        format: "zip".to_string(),
        codec: "deflate".to_string(),
        target_size: Some(target_bytes),
        size_tolerance: -1,
        ..Options::default()
    };

    let plan = plan_archive(&opts, None, None).expect("plan_archive with target_size");
    assert_eq!(
        plan.size_error,
        (plan.archive_size as i64) - (target_bytes as i64)
    );
    assert!(
        plan.size_error.abs() < 4096,
        "expected archive close to 64 KiB, got archive_size={} size_error={}",
        plan.archive_size,
        plan.size_error
    );
    assert!(plan.plan_json.contains("\"target_bytes\":65536"));
    assert!(plan.plan_json.contains("\"error_bytes\":"));

    let created = create_archive(&opts, None, None).expect("create_archive with target_size");
    assert_eq!(fs::metadata(&output).unwrap().len(), created.archive_size);
    assert_eq!(created.archive_size, plan.archive_size);
}

#[test]
fn i18n_and_metadata_apis_work() {
    assert_eq!(version(), "0.1.4");
    assert!(repository().starts_with("https://github.com/"));

    let langs = languages();
    assert!(langs.contains(&"zh".to_string()));
    assert!(langs.contains(&"en".to_string()));
    assert!(langs.contains(&"ja".to_string()));

    assert!(supported_language("zh"));
    assert!(supported_language("en"));
    assert!(!supported_language("xx-invalid"));

    assert_eq!(language_name("zh"), "简体中文");
    assert_eq!(language_name("en"), "English");
    assert_eq!(language_from_locale("zh-CN"), "zh");
    assert_eq!(language_from_locale("ja_JP.UTF-8"), "ja");
    assert_eq!(language_from_locale("unknown_LOCALE"), "en");

    assert_eq!(text("app", "en"), "Evihcra");
    assert!(text("app", "zh").contains("Evihcra"));
    assert!(!text("cancelled", "zh").is_empty());

    let now = current_local_time_string();
    assert_eq!(now.len(), 19, "expected YYYY-MM-DD HH:MM:SS, got {now}");
    assert_eq!(&now[4..5], "-");
    assert_eq!(&now[7..8], "-");
    assert_eq!(&now[10..11], " ");
}
