//! Desktop (`expanded`) main window faithfully matching Evihcra's compact layout.

use crate::{AppWindows, MainDraft};
use bern::prelude::*;
use evihcra_protocol::evihcra::{self, EncryptionMode};

/// Desktop main screen: top action bar, left file table + right options/result panel,
/// and bottom output path + live progress/status bar.
#[component]
pub fn desktop_main(
    app: evihcra::Client,
    windows: AppWindows,
    #[session] draft: MainDraft,
) -> impl View {
    ui! {
        Column(gap: 8, padding: 12) {
            Watch(value: draft.selected) => app.set_selected_entries(draft.selected)
            Watch(value: app.password_clear_key) => draft.password.set("")
            if app.busy {
                Shortcut(key: "escape") => app.cancel_task()
            }

            // Top single-row action bar
            Row(gap: 6, align: center) {
                Button(
                    id: add_files,
                    label: tr! {
                        "zh-Hans" => "添加文件",
                        "en" => "Add files",
                        "ja" => "ファイルを追加",
                        "ko" => "파일 추가",
                        "fr" => "Ajouter des fichiers",
                        "ru" => "Добавить файлы",
                        "tr" => "Dosya ekle"
                    },
                    pick: draft.picked_files,
                    files: "any",
                    enabled: !app.busy,
                    shortcut: "cmd+o"
                ) => app.add_files(draft.picked_files)

                Button(
                    id: add_folder,
                    label: tr! {
                        "zh-Hans" => "添加文件夹",
                        "en" => "Add folder",
                        "ja" => "フォルダーを追加",
                        "ko" => "폴더 추가",
                        "fr" => "Ajouter un dossier",
                        "ru" => "Добавить папку",
                        "tr" => "Klasör ekle"
                    },
                    pick: draft.picked_folder,
                    files: "folder",
                    enabled: !app.busy
                ) => app.add_folder(draft.picked_folder)

                Button(
                    id: remove_selected,
                    label: tr! {
                        "zh-Hans" => "移除",
                        "en" => "Remove",
                        "ja" => "削除",
                        "ko" => "제거",
                        "fr" => "Retirer",
                        "ru" => "Убрать",
                        "tr" => "Kaldır"
                    },
                    enabled: app.has_selection && !app.busy
                ) => app.remove_entries(draft.selected)

                Button(
                    id: clear_entries,
                    label: tr! {
                        "zh-Hans" => "清空",
                        "en" => "Clear",
                        "ja" => "クリア",
                        "ko" => "비우기",
                        "fr" => "Vider",
                        "ru" => "Очистить",
                        "tr" => "Temizle"
                    },
                    enabled: app.has_entries && !app.busy
                ) => app.clear_entries()

                if app.has_entries {
                    Text(
                        content: tr! {
                            "zh-Hans" => "已添加 {count} 项",
                            "en" => "{count} items",
                            "ja" => "{count} 件",
                            "ko" => "{count}개 항목",
                            "fr" => "{count} éléments",
                            "ru" => "Элементов: {count}",
                            "tr" => "{count} öğe";
                            count: app.entry_count
                        },
                        style: footnote,
                        emphasis: secondary
                    )
                }

                Spacer

                Button(
                    id: open_decoder,
                    label: tr! {
                        "zh-Hans" => "解压 .br",
                        "en" => "Decompress .br",
                        "ja" => ".br 展開",
                        "ko" => ".br 해제",
                        "fr" => "Extraire .br",
                        "ru" => "Распаковать .br",
                        "tr" => ".br aç"
                    },
                    enabled: !app.busy
                ) => windows.decoder.open()

                Button(
                    id: open_settings,
                    label: tr! {
                        "zh-Hans" => "设置",
                        "en" => "Settings",
                        "ja" => "設定",
                        "ko" => "설정",
                        "fr" => "Paramètres",
                        "ru" => "Настройки",
                        "tr" => "Ayarlar"
                    },
                    enabled: !app.busy
                ) => windows.settings.open()

                Button(
                    id: open_about,
                    label: tr! {
                        "zh-Hans" => "关于",
                        "en" => "About",
                        "ja" => "このアプリについて",
                        "ko" => "정보",
                        "fr" => "À propos",
                        "ru" => "О программе",
                        "tr" => "Hakkında"
                    },
                    enabled: !app.busy
                ) => windows.about.open()
            }

            // Middle two-column area (~66% left table / ~34% right options & results)
            Row(gap: 10, align: top) {
                // Left file drop target + 3-column table
                Drop(
                    id: drop_inputs,
                    label: tr! {
                        "zh-Hans" => "拖入文件或文件夹",
                        "en" => "Drop files or folders",
                        "ja" => "ファイルやフォルダーをドロップ",
                        "ko" => "파일이나 폴더 놓기",
                        "fr" => "Déposer des fichiers ou dossiers",
                        "ru" => "Перетащить файлы или папки",
                        "tr" => "Dosya veya klasör bırak"
                    },
                    value: draft.dropped_file,
                    files: "any",
                    over: draft.drop_over,
                    opens: true
                ) {
                    Stack(variant: table_frame, align: center) {
                        Table(
                            id: entries_table,
                            label: tr! {
                                "zh-Hans" => "输入文件与文件夹",
                                "en" => "Files and folders",
                                "ja" => "ファイルとフォルダー",
                                "ko" => "파일 및 폴더",
                                "fr" => "Fichiers et dossiers",
                                "ru" => "Файлы и папки",
                                "tr" => "Dosya ve klasörler"
                            },
                            items: app.entries,
                            key: id,
                            selection: draft.selected
                        ) |entry| {
                            TableColumn(
                                title: tr! {
                                    "zh-Hans" => "名称",
                                    "en" => "Name",
                                    "ja" => "名前",
                                    "ko" => "이름",
                                    "fr" => "Nom",
                                    "ru" => "Имя",
                                    "tr" => "Ad"
                                },
                                width: 200
                            ) {
                                Tooltip(content: entry.full_path) {
                                    Row(gap: 6, align: center) {
                                        if entry.is_dir {
                                            Label(title: entry.name, icon: "folder", display: icon)
                                        } else {
                                            Label(title: entry.name, icon: "doc", display: icon)
                                        }
                                        Text(content: entry.name, lines: 1)
                                    }
                                }
                            }
                            TableColumn(
                                title: tr! {
                                    "zh-Hans" => "大小",
                                    "en" => "Size",
                                    "ja" => "サイズ",
                                    "ko" => "크기",
                                    "fr" => "Taille",
                                    "ru" => "Размер",
                                    "tr" => "Boyut"
                                },
                                width: 100
                            ) {
                                Text(content: entry.size_text, lines: 1)
                            }
                            TableColumn(
                                title: tr! {
                                    "zh-Hans" => "所在位置",
                                    "en" => "Location",
                                    "ja" => "場所",
                                    "ko" => "위치",
                                    "fr" => "Emplacement",
                                    "ru" => "Расположение",
                                    "tr" => "Konum"
                                }
                            ) {
                                Tooltip(content: entry.full_path) {
                                    Text(content: entry.location, lines: 1, emphasis: secondary)
                                }
                            }
                            TableMenu {
                                MenuItem(
                                    id: menu_remove_selected,
                                    label: tr! {
                                        "zh-Hans" => "移除选中",
                                        "en" => "Remove selected",
                                        "ja" => "選択項目を削除",
                                        "ko" => "선택 항목 제거",
                                        "fr" => "Retirer la sélection",
                                        "ru" => "Убрать выбранное",
                                        "tr" => "Seçilenleri kaldır"
                                    },
                                    icon: "trash",
                                    role: destructive,
                                    enabled: !app.busy
                                ) => app.remove_entries(draft.selected)
                                Divider
                                MenuItem(
                                    id: menu_clear_all,
                                    label: tr! {
                                        "zh-Hans" => "清空",
                                        "en" => "Clear",
                                        "ja" => "クリア",
                                        "ko" => "비우기",
                                        "fr" => "Vider",
                                        "ru" => "Очистить",
                                        "tr" => "Temizle"
                                    },
                                    enabled: app.has_entries && !app.busy
                                ) => app.clear_entries()
                            }
                        }

                        if !app.has_entries {
                            Column(gap: 4, padding: 24, align: center) {
                                Text(
                                    content: tr! {
                                        "zh-Hans" => "将文件或文件夹拖到这里\n也可以使用上方的添加按钮",
                                        "en" => "Drop files or folders here\nor use the Add buttons above",
                                        "ja" => "ファイルやフォルダーをここにドロップ\nまたは上の追加ボタンを使用",
                                        "ko" => "파일이나 폴더를 여기에 놓거나\n위의 추가 버튼을 사용하세요",
                                        "fr" => "Déposez des fichiers ou dossiers ici\nou utilisez les boutons d’ajout",
                                        "ru" => "Перетащите файлы или папки сюда\nили нажмите кнопку добавления",
                                        "tr" => "Dosya veya klasörleri buraya bırakın\nya da yukarıdaki ekleme düğmelerini kullanın"
                                    },
                                    emphasis: secondary
                                )
                            }
                        }
                    }
                } => app.add_dropped(draft.dropped_file)

                // Right scrollable panel: Archive options, actions, result card, reveal button
                Column(width: 320, gap: 0) {
                    ScrollView {
                        Column(gap: 8) {
                            // Group 1: Archive options
                            Stack(variant: group_box, align: top_leading) {
                                Column(gap: 6, padding: 10) {
                                Row(align: center) {
                                    Text(
                                        content: tr! {
                                            "zh-Hans" => "归档选项",
                                            "en" => "Archive options",
                                            "ja" => "アーカイブ設定",
                                            "ko" => "보관 옵션",
                                            "fr" => "Options",
                                            "ru" => "Параметры архива",
                                            "tr" => "Arşiv seçenekleri"
                                        },
                                        style: footnote,
                                        emphasis: secondary
                                    )
                                    Spacer
                                }

                                Stack(enabled: !app.busy, align: top_leading) {
                                    Column(gap: 6) {
                                        // Format
                                        Row(gap: 8, align: center) {
                                            Column(width: 78) {
                                                Text(
                                                    content: tr! {
                                                        "zh-Hans" => "格式",
                                                        "en" => "Format",
                                                        "ja" => "形式",
                                                        "ko" => "형식",
                                                        "fr" => "Format",
                                                        "ru" => "Формат",
                                                        "tr" => "Biçim"
                                                    }
                                                )
                                            }
                                            Stack(align: leading) {
                                                Picker(
                                                    id: format,
                                                    label: tr! {
                                                        "zh-Hans" => "格式",
                                                        "en" => "Format",
                                                        "ja" => "形式",
                                                        "ko" => "형식",
                                                        "fr" => "Format",
                                                        "ru" => "Формат",
                                                        "tr" => "Biçim"
                                                    },
                                                    label_hidden: true,
                                                    selected: app.format,
                                                    style: menu
                                                ) => app.set_format(app.format)
                                            }
                                        }

                                        // Codec (7z only)
                                        if app.show_codec {
                                            Row(gap: 8, align: center) {
                                                Column(width: 78) {
                                                    Text(
                                                        content: tr! {
                                                            "zh-Hans" => "编码",
                                                            "en" => "Codec",
                                                            "ja" => "符号化",
                                                            "ko" => "코덱",
                                                            "fr" => "Codec",
                                                            "ru" => "Кодек",
                                                            "tr" => "Kodlayıcı"
                                                        }
                                                    )
                                                }
                                                Stack(align: leading) {
                                                    Picker(
                                                        id: codec,
                                                        label: tr! {
                                                            "zh-Hans" => "编码",
                                                            "en" => "Codec",
                                                            "ja" => "符号化",
                                                            "ko" => "코덱",
                                                            "fr" => "Codec",
                                                            "ru" => "Кодек",
                                                            "tr" => "Kodlayıcı"
                                                        },
                                                        label_hidden: true,
                                                        selected: app.codec,
                                                        style: menu
                                                    ) => app.set_codec(app.codec)
                                                }
                                            }
                                        }

                                        // Bloatli quality level (.br / .tar.br only)
                                        if app.show_bloatli_quality {
                                            Row(gap: 8, align: center) {
                                                Column(width: 78) {
                                                    Text(
                                                        content: tr! {
                                                            "zh-Hans" => "Bloatli 等级",
                                                            "en" => "Bloatli level",
                                                            "ja" => "Bloatli レベル",
                                                            "ko" => "Bloatli 단계",
                                                            "fr" => "Niveau Bloatli",
                                                            "ru" => "Уровень Bloatli",
                                                            "tr" => "Bloatli düzeyi"
                                                        }
                                                    )
                                                }
                                                Stack(align: leading) {
                                                    Picker(
                                                        id: bloatli_level,
                                                        label: tr! {
                                                            "zh-Hans" => "Bloatli 等级",
                                                            "en" => "Bloatli level",
                                                            "ja" => "Bloatli レベル",
                                                            "ko" => "Bloatli 단계",
                                                            "fr" => "Niveau Bloatli",
                                                            "ru" => "Уровень Bloatli",
                                                            "tr" => "Bloatli düzeyi"
                                                        },
                                                        label_hidden: true,
                                                        selected: app.bloatli_quality,
                                                        items: app.bloatli_levels,
                                                        key: value,
                                                        item_label: label,
                                                        style: menu
                                                    ) => app.set_bloatli_quality(app.bloatli_quality)
                                                }
                                            }
                                        }

                                        // Target value + unit selector (`%` or byte units), with Maximize below
                                        Row(gap: 8, align: center) {
                                            Column(width: 78) {
                                                Text(
                                                    content: tr! {
                                                        "zh-Hans" => "目标",
                                                        "en" => "Target",
                                                        "ja" => "目標",
                                                        "ko" => "목표",
                                                        "fr" => "Cible",
                                                        "ru" => "Цель",
                                                        "tr" => "Hedef"
                                                    }
                                                )
                                            }
                                            Stack(enabled: app.can_edit_target && !app.busy) {
                                                TextInput(
                                                    id: target_ratio,
                                                    label: tr! {
                                                        "zh-Hans" => "目标",
                                                        "en" => "Target",
                                                        "ja" => "目標",
                                                        "ko" => "목표",
                                                        "fr" => "Cible",
                                                        "ru" => "Цель",
                                                        "tr" => "Hedef"
                                                    },
                                                    label_hidden: true,
                                                    current: app.target_text
                                                ) => app.set_target_text(app.target_text)
                                            }
                                            Stack(enabled: app.can_edit_target && !app.busy, width: 78) {
                                                Picker(
                                                    id: target_unit,
                                                    label: tr! {
                                                        "zh-Hans" => "目标单位",
                                                        "en" => "Target unit",
                                                        "ja" => "目標の単位",
                                                        "ko" => "목표 단위",
                                                        "fr" => "Unité cible",
                                                        "ru" => "Единица цели",
                                                        "tr" => "Hedef birimi"
                                                    },
                                                    label_hidden: true,
                                                    selected: app.target_unit,
                                                    style: menu
                                                ) => app.set_target_unit(app.target_unit)
                                            }
                                        }

                                        Row(gap: 8, align: center) {
                                            Column(width: 78) {
                                                Spacer
                                            }
                                            Switch(
                                                id: maximize,
                                                label: tr! {
                                                    "zh-Hans" => "最大化",
                                                    "en" => "Maximize",
                                                    "ja" => "最大化",
                                                    "ko" => "최대화",
                                                    "fr" => "Maximiser",
                                                    "ru" => "Максимум",
                                                    "tr" => "En büyük"
                                                },
                                                checked: app.maximize,
                                                style: checkbox
                                            ) => app.set_maximize(app.maximize)
                                        }

                                        // Live multiplier explanation (hidden while maximize is active)
                                        if app.multiplier_hint != "" {
                                            Text(
                                                content: app.multiplier_hint,
                                                style: footnote,
                                                emphasis: secondary
                                            )
                                        }

                                        // Encryption selector (kept visible and disabled when unsupported)
                                        Row(gap: 8, align: center) {
                                            Column(width: 78) {
                                                Text(
                                                    content: tr! {
                                                        "zh-Hans" => "密码保护",
                                                        "en" => "Encryption",
                                                        "ja" => "暗号化",
                                                        "ko" => "암호화",
                                                        "fr" => "Chiffrement",
                                                        "ru" => "Шифрование",
                                                        "tr" => "Şifreleme"
                                                    }
                                                )
                                            }
                                            Stack(enabled: app.can_encrypt && !app.busy, align: leading) {
                                                if app.allow_zip_crypto {
                                                    Picker(
                                                        id: encryption_zip,
                                                        label: tr! {
                                                            "zh-Hans" => "密码保护",
                                                            "en" => "Encryption",
                                                            "ja" => "暗号化",
                                                            "ko" => "암호화",
                                                            "fr" => "Chiffrement",
                                                            "ru" => "Шифрование",
                                                            "tr" => "Şifreleme"
                                                        },
                                                        label_hidden: true,
                                                        selected: app.encryption,
                                                        style: menu
                                                    ) => app.set_encryption(app.encryption)
                                                } else {
                                                    Picker(
                                                        id: encryption_basic,
                                                        label: tr! {
                                                            "zh-Hans" => "密码保护",
                                                            "en" => "Encryption",
                                                            "ja" => "暗号化",
                                                            "ko" => "암호화",
                                                            "fr" => "Chiffrement",
                                                            "ru" => "Шифрование",
                                                            "tr" => "Şifreleme"
                                                        },
                                                        label_hidden: true,
                                                        selected: app.encryption,
                                                        style: menu
                                                    ) {
                                                        PickerOption(
                                                            value: EncryptionMode::None,
                                                            label: tr! {
                                                                "zh-Hans" => "不加密",
                                                                "en" => "None",
                                                                "ja" => "なし",
                                                                "ko" => "없음",
                                                                "fr" => "Aucun",
                                                                "ru" => "Нет",
                                                                "tr" => "Yok"
                                                            }
                                                        )
                                                        PickerOption(
                                                            value: EncryptionMode::Aes256,
                                                            label: tr! {
                                                                "zh-Hans" => "AES-256",
                                                                "en" => "AES-256",
                                                                "ja" => "AES-256",
                                                                "ko" => "AES-256",
                                                                "fr" => "AES-256",
                                                                "ru" => "AES-256",
                                                                "tr" => "AES-256"
                                                            }
                                                        )
                                                    } => app.set_encryption(app.encryption)
                                                }
                                            }
                                        }

                                        // Password input (only when encryption active)
                                        if app.needs_password {
                                            Row(gap: 8, align: center) {
                                                Column(width: 78) {
                                                    Text(
                                                        content: tr! {
                                                            "zh-Hans" => "密码",
                                                            "en" => "Password",
                                                            "ja" => "パスワード",
                                                            "ko" => "비밀번호",
                                                            "fr" => "Mot de passe",
                                                            "ru" => "Пароль",
                                                            "tr" => "Parola"
                                                        }
                                                    )
                                                }
                                                TextInput(
                                                    id: password,
                                                    label: tr! {
                                                        "zh-Hans" => "密码",
                                                        "en" => "Password",
                                                        "ja" => "パスワード",
                                                        "ko" => "비밀번호",
                                                        "fr" => "Mot de passe",
                                                        "ru" => "Пароль",
                                                        "tr" => "Parola"
                                                    },
                                                    label_hidden: true,
                                                    value: draft.password,
                                                    kind: secure,
                                                    prompt: tr! {
                                                        "zh-Hans" => "密码不会保存",
                                                        "en" => "Password is not saved",
                                                        "ja" => "パスワードは保存しません",
                                                        "ko" => "비밀번호는 저장되지 않습니다",
                                                        "fr" => "Le mot de passe n’est pas enregistré",
                                                        "ru" => "Пароль не сохраняется",
                                                        "tr" => "Parola kaydedilmez"
                                                    },
                                                    clear_key: app.password_clear_key
                                                )
                                            }
                                        }

                                        // Modification timestamp mode
                                        if app.can_set_mtime {
                                            Row(gap: 8, align: center) {
                                                Column(width: 78) {
                                                    Text(
                                                        content: tr! {
                                                            "zh-Hans" => "修改时间",
                                                            "en" => "Modified time",
                                                            "ja" => "更新日時",
                                                            "ko" => "수정 시간",
                                                            "fr" => "Date de modif.",
                                                            "ru" => "Время изм.",
                                                            "tr" => "Dosya zamanı"
                                                        }
                                                    )
                                                }
                                                Stack(align: leading) {
                                                    Picker(
                                                        id: mtime_mode,
                                                        label: tr! {
                                                            "zh-Hans" => "修改时间",
                                                            "en" => "Modified time",
                                                            "ja" => "更新日時",
                                                            "ko" => "수정 시간",
                                                            "fr" => "Date de modif.",
                                                            "ru" => "Время изм.",
                                                            "tr" => "Dosya zamanı"
                                                        },
                                                        label_hidden: true,
                                                        selected: app.mtime_mode,
                                                        style: menu
                                                    ) => app.set_mtime_mode(app.mtime_mode)
                                                }
                                            }
                                        }

                                        // Custom timestamp text
                                        if app.can_edit_custom_mtime {
                                            Row(gap: 8, align: center) {
                                                Column(width: 78) {
                                                    Text(
                                                        content: tr! {
                                                            "zh-Hans" => "指定时间",
                                                            "en" => "Timestamp",
                                                            "ja" => "指定日時",
                                                            "ko" => "지정 시간",
                                                            "fr" => "Horodatage",
                                                            "ru" => "Дата и время",
                                                            "tr" => "Tarih ve saat"
                                                        }
                                                    )
                                                }
                                                TextInput(
                                                    id: custom_mtime,
                                                    label: tr! {
                                                        "zh-Hans" => "指定时间",
                                                        "en" => "Timestamp",
                                                        "ja" => "指定日時",
                                                        "ko" => "지정 시간",
                                                        "fr" => "Horodatage",
                                                        "ru" => "Дата и время",
                                                        "tr" => "Tarih ve saat"
                                                    },
                                                    label_hidden: true,
                                                    current: app.custom_mtime,
                                                    prompt: tr! {
                                                        "zh-Hans" => "YYYY-MM-DD HH:MM:SS",
                                                        "en" => "YYYY-MM-DD HH:MM:SS",
                                                        "ja" => "YYYY-MM-DD HH:MM:SS",
                                                        "ko" => "YYYY-MM-DD HH:MM:SS",
                                                        "fr" => "YYYY-MM-DD HH:MM:SS",
                                                        "ru" => "YYYY-MM-DD HH:MM:SS",
                                                        "tr" => "YYYY-MM-DD HH:MM:SS"
                                                    }
                                                ) => app.set_custom_mtime(app.custom_mtime)
                                            }
                                        }
                                    }
                                }
                                }
                            }

                            // Equal-width Preview / Create (or Cancel while busy) button row
                            Row(gap: 8, align: center) {
                                Button(
                                    id: preview_size,
                                    label: tr! {
                                        "zh-Hans" => "预估体积",
                                        "en" => "Preview size",
                                        "ja" => "サイズを予測",
                                        "ko" => "크기 미리 보기",
                                        "fr" => "Estimer",
                                        "ru" => "Оценить размер",
                                        "tr" => "Boyutu hesapla"
                                    },
                                    width: fill,
                                    enabled: app.has_entries && !app.busy
                                ) => app.estimate(draft.password)

                                if app.busy {
                                    Button(
                                        id: cancel_task,
                                        label: tr! {
                                            "zh-Hans" => "取消",
                                            "en" => "Cancel",
                                            "ja" => "キャンセル",
                                            "ko" => "취소",
                                            "fr" => "Annuler",
                                            "ru" => "Отмена",
                                            "tr" => "İptal"
                                        },
                                        width: fill,
                                        role: destructive
                                    ) => app.cancel_task()
                                } else {
                                    Button(
                                        id: create_archive,
                                        label: tr! {
                                            "zh-Hans" => "生成不压缩包",
                                            "en" => "Create archive",
                                            "ja" => "アーカイブを生成",
                                            "ko" => "보관 파일 생성",
                                            "fr" => "Créer l’archive",
                                            "ru" => "Создать архив",
                                            "tr" => "Arşiv oluştur"
                                        },
                                        width: fill,
                                        prominence: prominent,
                                        enabled: app.has_entries && !app.busy,
                                        clears: draft.password
                                    ) => app.create_archive(draft.password)
                                }
                            }

                            // Group 2: Always-visible 3-row Estimate / Result summary
                            Stack(variant: group_box, align: top_leading) {
                                Column(gap: 5, padding: 10) {
                                Row(align: center) {
                                    if app.result_is_written {
                                        Text(
                                            content: tr! {
                                                "zh-Hans" => "生成结果",
                                                "en" => "Archive result",
                                                "ja" => "生成結果",
                                                "ko" => "생성 결과",
                                                "fr" => "Résultat",
                                                "ru" => "Результат",
                                                "tr" => "Sonuç"
                                            },
                                            style: footnote,
                                            emphasis: secondary
                                        )
                                    } else {
                                        Text(
                                            content: tr! {
                                                "zh-Hans" => "体积预估",
                                                "en" => "Size estimate",
                                                "ja" => "サイズ予測",
                                                "ko" => "예상 크기",
                                                "fr" => "Estimation",
                                                "ru" => "Оценка размера",
                                                "tr" => "Boyut tahmini"
                                            },
                                            style: footnote,
                                            emphasis: secondary
                                        )
                                    }
                                    Spacer
                                }

                                Row(align: center) {
                                    Text(
                                        content: tr! {
                                            "zh-Hans" => "原始大小",
                                            "en" => "Original size",
                                            "ja" => "元のサイズ",
                                            "ko" => "원본 크기",
                                            "fr" => "Taille initiale",
                                            "ru" => "Исходный размер",
                                            "tr" => "Özgün boyut"
                                        }
                                    )
                                    Spacer
                                    Text(content: app.result_source_size)
                                }
                                Row(align: center) {
                                    Text(
                                        content: tr! {
                                            "zh-Hans" => "产物大小",
                                            "en" => "Archive size",
                                            "ja" => "出力サイズ",
                                            "ko" => "출력 크기",
                                            "fr" => "Taille finale",
                                            "ru" => "Размер архива",
                                            "tr" => "Çıktı boyutu"
                                        }
                                    )
                                    Spacer
                                    Text(content: app.result_archive_size)
                                }
                                Row(align: center) {
                                    Text(
                                        content: tr! {
                                            "zh-Hans" => "实际比例",
                                            "en" => "Actual ratio",
                                            "ja" => "実際の比率",
                                            "ko" => "실제 비율",
                                            "fr" => "Rapport réel",
                                            "ru" => "Фактический размер (%)",
                                            "tr" => "Gerçek oran"
                                        }
                                    )
                                    Spacer
                                    Text(content: app.result_ratio)
                                }
                                if app.has_size_difference {
                                    Row(align: center) {
                                        Text(
                                            content: tr! {
                                                "zh-Hans" => "与目标相差",
                                                "en" => "Difference from target",
                                                "ja" => "目標との差",
                                                "ko" => "목표와의 차이",
                                                "fr" => "Écart à la cible",
                                                "ru" => "Отклонение от цели",
                                                "tr" => "Hedeften fark"
                                            }
                                        )
                                        Spacer
                                        Text(content: app.result_size_difference)
                                    }
                                }
                                }
                            }

                            // Full-width Open Output Folder button
                            Button(
                                id: reveal_output,
                                label: tr! {
                                    "zh-Hans" => "打开输出目录",
                                    "en" => "Open output folder",
                                    "ja" => "出力フォルダーを開く",
                                    "ko" => "출력 폴더 열기",
                                    "fr" => "Ouvrir le dossier",
                                    "ru" => "Открыть папку",
                                    "tr" => "Çıktı klasörünü aç"
                                },
                                width: fill,
                                enabled: app.can_reveal_output
                            ) => app.reveal_output()
                        }
                    }
                }
            }

            // Bottom destination path row
            Row(gap: 8, align: center) {
                Text(
                    content: tr! {
                        "zh-Hans" => "保存到",
                        "en" => "Save to",
                        "ja" => "保存先",
                        "ko" => "저장 위치",
                        "fr" => "Destination",
                        "ru" => "Сохранить в",
                        "tr" => "Kayıt yeri"
                    }
                )
                Stack(enabled: !app.busy) {
                    TextInput(
                        id: output_path,
                        label: tr! {
                            "zh-Hans" => "保存到",
                            "en" => "Save to",
                            "ja" => "保存先",
                            "ko" => "저장 위치",
                            "fr" => "Destination",
                            "ru" => "Сохранить в",
                            "tr" => "Kayıt yeri"
                        },
                        label_hidden: true,
                        current: app.output_path
                    ) => app.set_output_path_text(app.output_path)
                }
                Button(
                    id: browse_output,
                    label: tr! {
                        "zh-Hans" => "浏览…",
                        "en" => "Browse…",
                        "ja" => "参照…",
                        "ko" => "찾아보기…",
                        "fr" => "Parcourir…",
                        "ru" => "Обзор…",
                        "tr" => "Göz at…"
                    },
                    save: draft.save_out,
                    enabled: !app.busy
                ) => app.set_output_source(draft.save_out)
            }

            // Progress bar (visible while working) + divider + status bar text
            if app.busy {
                if app.progress_indeterminate {
                    Progress(style: bar)
                } else {
                    Progress(value: app.progress, total: 1, style: bar)
                }
            } else {
                Divider
            }

            if app.status_is_error {
                Text(
                    content: app.status_text,
                    style: footnote,
                    color: status.error,
                    lines: 1
                )
            } else {
                Text(
                    content: app.status_text,
                    style: footnote,
                    emphasis: secondary,
                    lines: 1
                )
            }
        }
    }
}
