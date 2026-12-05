//! Cross-platform native UI declarations for Evihcra.
//!
//! Desktop targets (`expanded` layout) reproduce the classic compact Evihcra
//! layout, while phone targets (`compact` layout) present a clean native
//! single-column workflow for iOS and Android.

use bern::prelude::*;
use evihcra_protocol::evihcra;

mod desktop;
mod dialogs;
mod mobile;

pub use desktop::*;
pub use dialogs::*;
pub use mobile::*;

style! {
    Stack.group_box {
        background: surface.panel,
        border: control.border,
        corner: 8,
    }

    Stack.table_frame {
        background: surface.panel,
        border: control.border,
        corner: 6,
    }

    #[target(ios)]
    Stack.input_field {
        background: fill.subtle,
        border: control.border,
        corner: 8,
    }

    #[target(ios)]
    Row.input_pad {
        padding_x: 10,
        padding_y: 8,
    }
}

/// Session-local drafts for the main Evihcra window.
#[bern::session]
pub struct MainDraft {
    /// Selected files returned by the multi-file open picker.
    pub picked_files: Vec<MediaSource>,
    /// Selected folder returned by the folder picker.
    pub picked_folder: MediaSource,
    /// Single file or folder received via drag-and-drop or system Open With.
    pub dropped_file: MediaSource,
    /// Destination archive returned by the native save dialog.
    pub save_out: MediaSource,
    /// True while a dragged item hovers over the drop surface.
    pub drop_over: bool,
    /// Currently selected row keys in the desktop file table.
    pub selected: Vec<i64>,
    /// Transient encryption password (never persisted; wiped on archive creation).
    pub password: String,
}

/// Session-local drafts for the About dialog.
#[bern::session]
pub struct AboutDraft {
    /// Whether the offline donation QR code modal is presented.
    pub donate_open: bool,
}

/// Session-local drafts for the Bloatli `.br` decoder dialog.
#[bern::session]
pub struct DecoderDraft {
    /// Picked `.br` / `.tar.br` input source.
    pub input_file: MediaSource,
    /// Picked destination path from the save dialog.
    pub output_file: MediaSource,
}

/// Root window set of Evihcra: main window plus Settings, About and Bloatli Decoder.
#[component]
pub fn app(
    app: evihcra::Client,
    windows: AppWindows,
    #[session] _draft: MainDraft,
) -> impl View {
    ui! {
        WindowSet(handle: AppWindows, primary: main, appearance: app.appearance) {
            Window(
                id: main,
                title: tr! {
                    "zh-Hans" => "不压缩包 Evihcra",
                    "en" => "Evihcra",
                    "ja" => "Evihcra",
                    "ko" => "Evihcra",
                    "fr" => "Evihcra",
                    "ru" => "Evihcra",
                    "tr" => "Evihcra"
                },
                initial: open,
                width: 940,
                height: 640,
                min_width: 780,
                min_height: 520
            ) {
                main_shell(app: app, windows: windows)
            }
            Window(
                id: settings,
                title: tr! {
                    "zh-Hans" => "设置",
                    "en" => "Settings",
                    "ja" => "設定",
                    "ko" => "설정",
                    "fr" => "Paramètres",
                    "ru" => "Настройки",
                    "tr" => "Ayarlar"
                },
                role: settings,
                width: 520,
                height: 460
            ) {
                settings_window(app: app)
            }
            Window(
                id: about,
                title: tr! {
                    "zh-Hans" => "关于不压缩包",
                    "en" => "About Evihcra",
                    "ja" => "Evihcra について",
                    "ko" => "Evihcra 정보",
                    "fr" => "À propos d’Evihcra",
                    "ru" => "О программе Evihcra",
                    "tr" => "Evihcra hakkında"
                },
                role: dialog,
                width: 540,
                height: 360
            ) {
                about_window(app: app, windows: windows)
            }
            Window(
                id: decoder,
                title: tr! {
                    "zh-Hans" => "解压 Bloatli (.br)",
                    "en" => "Decompress Bloatli (.br)",
                    "ja" => "Bloatli を展開 (.br)",
                    "ko" => "Bloatli 압축 해제 (.br)",
                    "fr" => "Décompresser Bloatli (.br)",
                    "ru" => "Распаковать Bloatli (.br)",
                    "tr" => "Bloatli aç (.br)"
                },
                role: dialog,
                width: 520,
                height: 310
            ) {
                decoder_window(app: app, windows: windows)
            }
        }
    }
}

/// Adaptive root view: compact phone layout for iOS / Android, expanded desktop layout otherwise.
#[component]
pub fn main_shell(app: evihcra::Client, windows: AppWindows) -> impl View {
    ui! {
        Adaptive(id: main_adaptive) {
            Layout(size: compact) {
                mobile_main(app: app, windows: windows)
            }
            Layout(size: expanded) {
                desktop_main(app: app, windows: windows)
            }
        }
    }
}
