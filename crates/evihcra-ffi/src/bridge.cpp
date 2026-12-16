#include "evihcra/build_info.hpp"
#include "evihcra/core.hpp"
#include "evihcra/version.hpp"
#include <mbedtls/platform_util.h>

#include <atomic>
#include <cstddef>
#include <cstdint>
#include <cstdlib>
#include <cstring>
#include <exception>
#include <new>
#include <string>

struct EvihcraCancelToken {
    std::atomic_bool cancelled{false};
};

using EvihcraProgressCallback = void (*)(std::uint64_t done, std::uint64_t total, void *user_data);

struct EvihcraOptions {
    const char *const *inputs;
    std::size_t input_count;
    const char *output;
    const char *format;
    const char *codec;
    const char *encryption;
    const char *password;
    double target;
    double tolerance;
    bool maximize;
    bool pure;
    std::uint64_t max_blocks;
    std::uint64_t max_input;
    std::uint64_t max_output;
    std::int32_t bloatli_quality;
    const char *mtime_mode;
    const char *custom_mtime;
    bool has_target_size;
    std::uint64_t target_size;
    std::int64_t size_tolerance;
};

struct EvihcraMember {
    char *path;
    char *name;
    std::uint64_t size;
    bool directory;
    std::int64_t resolved_mtime_unix;
};

struct EvihcraEncodingPlan {
    std::uint32_t width;
    std::uint64_t blocks;
    std::uint64_t packed_size;
    std::uint64_t lower_blocks;
    std::uint64_t fat_blocks;
    std::uint64_t xz_blocks;
    std::uint64_t xz_streams;
    std::uint64_t gzip_members;
    std::uint64_t bloatli_dictionary_blocks;
    bool bloatli_full_trees;
    std::uint32_t bloatli_window;
    bool bloatli_end_marker;
};

struct EvihcraPlanResult {
    bool ok;
    char *error_key;
    char *error_detail;
    std::uint64_t source_size;
    std::uint64_t stream_size;
    std::uint64_t archive_size;
    double ratio;
    double error;
    bool uses_tar;
    bool uses_zip64;
    bool repacked_document;
    std::int64_t archive_mtime_unix;
    std::int64_t size_error;
    EvihcraMember *members;
    std::size_t member_count;
    EvihcraEncodingPlan *streams;
    std::size_t stream_count;
    char *plan_json;
};

struct EvihcraDecodeResult {
    bool ok;
    char *error_key;
    char *error_detail;
    std::uint64_t input_bytes;
    std::uint64_t output_bytes;
};

struct EvihcraParseSizeResult {
    bool ok;
    char *error_key;
    char *error_detail;
    std::uint64_t bytes;
};

namespace {

char *dup_cstr(const char *s, std::size_t len) noexcept {
    if (!s)
        return nullptr;
    auto *buf = static_cast<char *>(std::malloc(len + 1));
    if (!buf)
        return nullptr;
    if (len > 0)
        std::memcpy(buf, s, len);
    buf[len] = '\0';
    return buf;
}

char *dup_cstr(const char *s) noexcept {
    if (!s)
        return nullptr;
    return dup_cstr(s, std::strlen(s));
}

char *dup_string(const std::string &s) noexcept {
    return dup_cstr(s.data(), s.size());
}

std::string safe_string(const char *s) {
    return s ? std::string(s) : std::string();
}

evihcra::fs::path utf8_path(const char *raw) {
    if (!raw || !*raw)
        return {};
    return evihcra::fs::u8path(std::string(raw));
}

struct PasswordScrubber {
    std::string &value;
    ~PasswordScrubber() noexcept {
        if (!value.empty()) {
            mbedtls_platform_zeroize(value.data(), value.size());
        }
        value.clear();
    }
};

evihcra::Control make_control(EvihcraCancelToken *cancel,
                              EvihcraProgressCallback progress_cb,
                              void *progress_user_data) {
    evihcra::Control control{};
    if (cancel)
        control.cancelled = &cancel->cancelled;
    if (progress_cb) {
        control.progress = [progress_cb, progress_user_data](std::uint64_t done,
                                                             std::uint64_t total) {
            progress_cb(done, total, progress_user_data);
        };
    }
    return control;
}

void free_members(EvihcraMember *members, std::size_t count) noexcept {
    if (!members)
        return;
    for (std::size_t i = 0; i < count; ++i) {
        std::free(members[i].path);
        std::free(members[i].name);
    }
    std::free(members);
}

EvihcraPlanResult run_archive_op(const EvihcraOptions *opts,
                                 bool write,
                                 EvihcraCancelToken *cancel,
                                 EvihcraProgressCallback progress_cb,
                                 void *progress_user_data) noexcept {
    EvihcraPlanResult out{};
    if (!opts) {
        out.ok = false;
        out.error_key = dup_cstr("invalid_argument");
        out.error_detail = dup_cstr("options pointer is null");
        return out;
    }

    evihcra::Options core_opts;
    PasswordScrubber scrub{core_opts.password};

    try {
        if (opts->inputs && opts->input_count > 0) {
            core_opts.inputs.reserve(opts->input_count);
            for (std::size_t i = 0; i < opts->input_count; ++i) {
                core_opts.inputs.push_back(utf8_path(opts->inputs[i]));
            }
        }
        core_opts.output = utf8_path(opts->output);
        if (opts->format && *opts->format)
            core_opts.format = opts->format;
        if (opts->codec && *opts->codec)
            core_opts.codec = opts->codec;
        if (opts->encryption && *opts->encryption)
            core_opts.encryption = opts->encryption;
        if (opts->password && *opts->password)
            core_opts.password = opts->password;
        core_opts.target = opts->target;
        core_opts.tolerance = opts->tolerance;
        core_opts.maximize = opts->maximize;
        core_opts.pure = opts->pure;
        core_opts.max_blocks = opts->max_blocks;
        core_opts.max_input = opts->max_input;
        core_opts.max_output = opts->max_output;
        core_opts.bloatli_quality = static_cast<int>(opts->bloatli_quality);
        if (opts->mtime_mode && *opts->mtime_mode)
            core_opts.mtime_mode = opts->mtime_mode;
        if (opts->custom_mtime && *opts->custom_mtime)
            core_opts.custom_mtime = opts->custom_mtime;
        if (opts->has_target_size)
            core_opts.target_size = opts->target_size;
        core_opts.size_tolerance = opts->size_tolerance;

        auto control = make_control(cancel, progress_cb, progress_user_data);
        auto plan = write ? evihcra::create_archive(core_opts, control)
                          : evihcra::plan_archive(core_opts, control);

        out.ok = true;
        out.source_size = plan.source_size;
        out.stream_size = plan.stream_size;
        out.archive_size = plan.archive_size;
        out.ratio = plan.ratio;
        out.error = plan.error;
        out.uses_tar = plan.uses_tar;
        out.uses_zip64 = plan.uses_zip64;
        out.repacked_document = plan.repacked_document;
        out.archive_mtime_unix = plan.archive_mtime_unix;
        out.size_error = plan.size_error;

        if (!plan.members.empty()) {
            auto *members = static_cast<EvihcraMember *>(
                std::calloc(plan.members.size(), sizeof(EvihcraMember)));
            if (!members) {
                out.ok = false;
                out.error_key = dup_cstr("out_of_memory");
                out.error_detail = dup_cstr("failed to allocate members array");
                return out;
            }
            for (std::size_t i = 0; i < plan.members.size(); ++i) {
                const auto &m = plan.members[i];
                members[i].path = dup_string(evihcra::utf8(m.path));
                members[i].name = dup_string(m.name);
                members[i].size = m.size;
                members[i].directory = m.directory;
                members[i].resolved_mtime_unix = m.resolved_mtime_unix;
            }
            out.members = members;
            out.member_count = plan.members.size();
        }

        if (!plan.streams.empty()) {
            auto *streams = static_cast<EvihcraEncodingPlan *>(
                std::calloc(plan.streams.size(), sizeof(EvihcraEncodingPlan)));
            if (!streams) {
                free_members(out.members, out.member_count);
                out.members = nullptr;
                out.member_count = 0;
                out.ok = false;
                out.error_key = dup_cstr("out_of_memory");
                out.error_detail = dup_cstr("failed to allocate streams array");
                return out;
            }
            for (std::size_t i = 0; i < plan.streams.size(); ++i) {
                const auto &s = plan.streams[i];
                streams[i].width = static_cast<std::uint32_t>(s.width);
                streams[i].blocks = s.blocks;
                streams[i].packed_size = s.packed_size;
                streams[i].lower_blocks = s.lower_blocks;
                streams[i].fat_blocks = s.fat_blocks;
                streams[i].xz_blocks = s.xz_blocks;
                streams[i].xz_streams = s.xz_streams;
                streams[i].gzip_members = s.gzip_members;
                streams[i].bloatli_dictionary_blocks = s.bloatli_dictionary_blocks;
                streams[i].bloatli_full_trees = s.bloatli_full_trees;
                streams[i].bloatli_window = static_cast<std::uint32_t>(s.bloatli_window);
                streams[i].bloatli_end_marker = s.bloatli_end_marker;
            }
            out.streams = streams;
            out.stream_count = plan.streams.size();
        }

        out.plan_json = dup_string(evihcra::plan_json(plan, core_opts, write));
    } catch (const evihcra::Error &e) {
        free_members(out.members, out.member_count);
        std::free(out.streams);
        std::free(out.plan_json);
        out = EvihcraPlanResult{};
        out.ok = false;
        out.error_key = dup_string(e.key);
        out.error_detail = dup_cstr(e.what());
    } catch (const std::exception &e) {
        free_members(out.members, out.member_count);
        std::free(out.streams);
        std::free(out.plan_json);
        out = EvihcraPlanResult{};
        out.ok = false;
        out.error_key = dup_cstr("filesystem");
        out.error_detail = dup_cstr(e.what());
    } catch (...) {
        free_members(out.members, out.member_count);
        std::free(out.streams);
        std::free(out.plan_json);
        out = EvihcraPlanResult{};
        out.ok = false;
        out.error_key = dup_cstr("internal");
        out.error_detail = dup_cstr("unknown C++ exception");
    }

    return out;
}

} // namespace

extern "C" {

EvihcraCancelToken *evihcra_cancel_new(void) noexcept {
    return new (std::nothrow) EvihcraCancelToken{};
}

void evihcra_cancel_trigger(EvihcraCancelToken *token) noexcept {
    if (token)
        token->cancelled.store(true, std::memory_order_release);
}

void evihcra_cancel_reset(EvihcraCancelToken *token) noexcept {
    if (token)
        token->cancelled.store(false, std::memory_order_release);
}

bool evihcra_cancel_is_cancelled(const EvihcraCancelToken *token) noexcept {
    return token && token->cancelled.load(std::memory_order_acquire);
}

void evihcra_cancel_free(EvihcraCancelToken *token) noexcept {
    delete token;
}

EvihcraPlanResult evihcra_plan_archive(const EvihcraOptions *opts,
                                       EvihcraCancelToken *cancel,
                                       EvihcraProgressCallback progress_cb,
                                       void *progress_user_data) noexcept {
    return run_archive_op(opts, false, cancel, progress_cb, progress_user_data);
}

EvihcraPlanResult evihcra_create_archive(const EvihcraOptions *opts,
                                         EvihcraCancelToken *cancel,
                                         EvihcraProgressCallback progress_cb,
                                         void *progress_user_data) noexcept {
    return run_archive_op(opts, true, cancel, progress_cb, progress_user_data);
}

void evihcra_plan_result_free(EvihcraPlanResult *result) noexcept {
    if (!result)
        return;
    std::free(result->error_key);
    std::free(result->error_detail);
    free_members(result->members, result->member_count);
    std::free(result->streams);
    std::free(result->plan_json);
    *result = EvihcraPlanResult{};
}

EvihcraDecodeResult evihcra_decode_bloatli(const char *input,
                                           const char *output,
                                           std::uint64_t max_input,
                                           std::uint64_t max_output,
                                           EvihcraCancelToken *cancel,
                                           EvihcraProgressCallback progress_cb,
                                           void *progress_user_data) noexcept {
    EvihcraDecodeResult out{};
    try {
        auto control = make_control(cancel, progress_cb, progress_user_data);
        auto res = evihcra::decode_bloatli(utf8_path(input), utf8_path(output), control,
                                           max_input, max_output);
        out.ok = true;
        out.input_bytes = res.input_bytes;
        out.output_bytes = res.output_bytes;
    } catch (const evihcra::Error &e) {
        out.ok = false;
        out.error_key = dup_string(e.key);
        out.error_detail = dup_cstr(e.what());
    } catch (const std::exception &e) {
        out.ok = false;
        out.error_key = dup_cstr("filesystem");
        out.error_detail = dup_cstr(e.what());
    } catch (...) {
        out.ok = false;
        out.error_key = dup_cstr("internal");
        out.error_detail = dup_cstr("unknown C++ exception");
    }
    return out;
}

void evihcra_decode_result_free(EvihcraDecodeResult *result) noexcept {
    if (!result)
        return;
    std::free(result->error_key);
    std::free(result->error_detail);
    *result = EvihcraDecodeResult{};
}

EvihcraParseSizeResult evihcra_parse_byte_size(const char *text, bool allow_zero) noexcept {
    EvihcraParseSizeResult out{};
    try {
        out.bytes = evihcra::parse_byte_size(safe_string(text), allow_zero);
        out.ok = true;
    } catch (const evihcra::Error &e) {
        out.ok = false;
        out.error_key = dup_string(e.key);
        out.error_detail = dup_cstr(e.what());
    } catch (const std::exception &e) {
        out.ok = false;
        out.error_key = dup_cstr("number");
        out.error_detail = dup_cstr(e.what());
    } catch (...) {
        out.ok = false;
        out.error_key = dup_cstr("internal");
        out.error_detail = dup_cstr("unknown C++ exception");
    }
    return out;
}

void evihcra_parse_size_result_free(EvihcraParseSizeResult *result) noexcept {
    if (!result)
        return;
    std::free(result->error_key);
    std::free(result->error_detail);
    *result = EvihcraParseSizeResult{};
}

void evihcra_string_free(char *s) noexcept {
    std::free(s);
}

char *evihcra_text(const char *key, const char *language) noexcept {
    try {
        std::string lang = (language && *language) ? std::string(language) : std::string("zh");
        return dup_string(evihcra::text(safe_string(key), lang));
    } catch (...) {
        return dup_cstr("");
    }
}

std::size_t evihcra_languages_count(void) noexcept {
    try {
        return evihcra::languages().size();
    } catch (...) {
        return 0;
    }
}

const char *evihcra_language_at(std::size_t index) noexcept {
    try {
        const auto &langs = evihcra::languages();
        if (index >= langs.size())
            return nullptr;
        return langs[index].c_str();
    } catch (...) {
        return nullptr;
    }
}

char *evihcra_language_name(const char *language) noexcept {
    try {
        return dup_string(evihcra::language_name(safe_string(language)));
    } catch (...) {
        return dup_cstr("");
    }
}

char *evihcra_language_from_locale(const char *locale_tag) noexcept {
    try {
        return dup_string(evihcra::language_from_locale(safe_string(locale_tag)));
    } catch (...) {
        return dup_cstr("en");
    }
}

bool evihcra_supported_language(const char *language) noexcept {
    try {
        return evihcra::supported_language(safe_string(language));
    } catch (...) {
        return false;
    }
}

char *evihcra_current_local_time_string(void) noexcept {
    try {
        return dup_string(evihcra::current_local_time_string());
    } catch (...) {
        return dup_cstr("");
    }
}

const char *evihcra_version(void) noexcept {
    return EVIHCRA_VERSION;
}

const char *evihcra_repository(void) noexcept {
    return EVIHCRA_REPOSITORY;
}

const char *evihcra_build_date(void) noexcept {
    return EVIHCRA_BUILD_DATE;
}

const char *evihcra_compiler(void) noexcept {
    return EVIHCRA_COMPILER;
}

} // extern "C"
