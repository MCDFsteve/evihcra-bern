use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const EVIHCRA_REPOSITORY: &str = "https://github.com/Henglie/Evihcra";

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR"));
    let vendor_dir = manifest_dir.join("vendor").join("Evihcra");
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let generated_root = out_dir.join("generated");
    let generated_evihcra = generated_root.join("evihcra");
    fs::create_dir_all(&generated_evihcra).expect("create generated/evihcra directory");

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    let target_triple = env::var("TARGET").unwrap_or_default();

    let is_windows = target_os == "windows";
    let is_msvc = is_windows && target_env == "msvc";
    let is_mingw = is_windows && target_env == "gnu";
    let is_android = target_os == "android";

    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/bridge.cpp");

    let version_path = vendor_dir.join("VERSION");
    let version_in_path = vendor_dir.join("cmake/version.hpp.in");
    let build_info_in_path = vendor_dir.join("cmake/build_info.hpp.in");
    emit_rerun(&version_path);
    emit_rerun(&version_in_path);
    emit_rerun(&build_info_in_path);
    emit_rerun(&vendor_dir.join("include/evihcra/core.hpp"));

    for core_header in [
        "src/core/codec_io.hpp",
        "src/core/crypto_config.h",
        "src/core/internal.hpp",
        "src/core/stream.hpp",
        "src/core/translations.inc",
    ] {
        emit_rerun(&vendor_dir.join(core_header));
    }

    let version = read_first_line(&version_path);
    let build_date = utc_date_string();

    // Probe C++ compiler id for build_info.hpp
    let cxx_probe = cc::Build::new().cpp(true).get_compiler();
    let compiler_id = if cxx_probe.is_like_msvc() {
        "MSVC"
    } else if cxx_probe.is_like_clang() {
        "Clang"
    } else if cxx_probe.is_like_gnu() {
        "GNU"
    } else {
        "C++"
    };

    let version_hpp = fs::read_to_string(&version_in_path)
        .expect("read cmake/version.hpp.in")
        .replace("@PROJECT_VERSION@", &version)
        .replace("@EVIHCRA_VERSION@", &version);
    write_if_changed(&generated_evihcra.join("version.hpp"), &version_hpp);

    let build_info_hpp = fs::read_to_string(&build_info_in_path)
        .expect("read cmake/build_info.hpp.in")
        .replace("@EVIHCRA_REPOSITORY@", EVIHCRA_REPOSITORY)
        .replace("@EVIHCRA_BUILD_DATE@", &build_date)
        .replace("@CMAKE_CXX_COMPILER_ID@", compiler_id)
        .replace("@CMAKE_CXX_COMPILER_VERSION@", &target_triple);
    write_if_changed(&generated_evihcra.join("build_info.hpp"), &build_info_hpp);

    let crypto_sources = [
        "third_party/mbedtls/library/aes.c",
        "third_party/mbedtls/library/sha1.c",
        "third_party/mbedtls/library/sha256.c",
        "third_party/mbedtls/library/md.c",
        "third_party/mbedtls/library/pkcs5.c",
        "third_party/mbedtls/library/platform_util.c",
        "third_party/mbedtls/library/constant_time.c",
    ];

    let brotli_sources = [
        "third_party/brotli/c/common/constants.c",
        "third_party/brotli/c/common/context.c",
        "third_party/brotli/c/common/dictionary.c",
        "third_party/brotli/c/common/platform.c",
        "third_party/brotli/c/common/shared_dictionary.c",
        "third_party/brotli/c/common/transform.c",
        "third_party/brotli/c/dec/bit_reader.c",
        "third_party/brotli/c/dec/decode.c",
        "third_party/brotli/c/dec/huffman.c",
        "third_party/brotli/c/dec/prefix.c",
        "third_party/brotli/c/dec/state.c",
        "third_party/brotli/c/dec/static_init.c",
    ];

    let core_sources = [
        "src/core/codec.cpp",
        "src/core/bloatli.cpp",
        "src/core/bloatli_decode.cpp",
        "src/core/archive.cpp",
        "src/core/crypto.cpp",
        "src/core/stream.cpp",
        "src/core/zip_input.cpp",
        "src/core/i18n.cpp",
    ];

    // 1) evihcra_core + bridge.cpp (compiled/emitted first so static link order places
    //    evihcra_core before its C dependencies evihcra_crypto and evihcra_brotli_decoder)
    let mut core_build = cc::Build::new();
    core_build
        .cpp(true)
        .pic(true)
        .include(vendor_dir.join("include"))
        .include(&generated_root)
        .include(vendor_dir.join("src/core"))
        .include(vendor_dir.join("third_party/brotli/c"))
        .include(vendor_dir.join("third_party/mbedtls/include"))
        .include(vendor_dir.join("third_party/brotli/c/include"))
        .define("MBEDTLS_CONFIG_FILE", "\"crypto_config.h\"");

    if is_mingw {
        core_build.define("MBEDTLS_PLATFORM_C", None);
    }

    if is_windows {
        core_build
            .define("UNICODE", None)
            .define("_UNICODE", None)
            .define("NOMINMAX", None)
            .define("WIN32_LEAN_AND_MEAN", None)
            .define("_WIN32_WINNT", "0x0A00");
    } else {
        core_build.define("_FILE_OFFSET_BITS", "64");
    }

    if is_msvc {
        // Match Bern WinUI 3 /MT runtime even in debug profile.
        core_build
            .static_crt(true)
            .flag("/std:c++17")
            .flag("/utf-8")
            .flag("/EHsc");
    } else {
        core_build.flag("-std=c++17");
    }

    if is_android {
        // Match Bern's `android.cxx_runtime = true`, which packages `libc++_shared.so`.
        core_build.cpp_link_stdlib("c++_shared");
    }

    for rel in &core_sources {
        let path = vendor_dir.join(rel);
        emit_rerun(&path);
        core_build.file(path);
    }
    core_build.file(manifest_dir.join("src/bridge.cpp"));
    core_build.compile("evihcra_core");

    // 2) evihcra_crypto (mbedTLS subset)
    let mut crypto_build = cc::Build::new();
    crypto_build
        .pic(true)
        .warnings(false)
        .include(vendor_dir.join("third_party/mbedtls/include"))
        .include(vendor_dir.join("src/core"))
        .define("MBEDTLS_CONFIG_FILE", "\"crypto_config.h\"");

    if is_mingw {
        crypto_build.define("MBEDTLS_PLATFORM_C", None);
    }
    if is_msvc {
        crypto_build.static_crt(true).flag("/utf-8");
    }

    for rel in &crypto_sources {
        let path = vendor_dir.join(rel);
        emit_rerun(&path);
        crypto_build.file(path);
    }
    crypto_build.compile("evihcra_crypto");

    // 3) evihcra_brotli_decoder (pinned Google decoder subset)
    let mut brotli_build = cc::Build::new();
    brotli_build
        .pic(true)
        .warnings(false)
        .include(vendor_dir.join("third_party/brotli/c/include"));

    if is_msvc {
        brotli_build.static_crt(true).flag("/utf-8");
    }

    for rel in &brotli_sources {
        let path = vendor_dir.join(rel);
        emit_rerun(&path);
        brotli_build.file(path);
    }
    brotli_build.compile("evihcra_brotli_decoder");

    if is_windows {
        println!("cargo:rustc-link-lib=bcrypt");
    }
}

fn emit_rerun(path: &Path) {
    println!("cargo:rerun-if-changed={}", path.display());
}

fn read_first_line(path: &Path) -> String {
    let raw = fs::read_to_string(path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    raw.lines().next().unwrap_or("0.0.0").trim().to_string()
}

fn write_if_changed(path: &Path, content: &str) {
    if let Ok(existing) = fs::read_to_string(path) {
        if existing == content {
            return;
        }
    }
    fs::write(path, content).unwrap_or_else(|e| panic!("write {}: {e}", path.display()));
}

/// Pure-Rust UTC `YYYY-MM-DD` using Howard Hinnant's civil-from-days algorithm.
fn utc_date_string() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let z = (secs / 86_400) as i64 + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    format!("{year:04}-{m:02}-{d:02}")
}
