//! Mobile (`compact`) layout tailored for iOS and Android phones.

use crate::{AppWindows, MainDraft};
use bern::prelude::*;
use evihcra_protocol::evihcra::{self, EncryptionMode};

/// Mobile main screen: compact header bar plus single-column scrolling workflow.
#[component]
pub fn mobile_main(
    app: evihcra::Client,
    windows: AppWindows,
    #[session] draft: MainDraft,
) -> impl View {
    ui! {
        Column(gap: 0) {
            Watch(value: app.password_clear_key) => draft.password.set("")

            // Compact top action bar (system navigation bar already renders the app title)
            Row(gap: 6, padding_x: 12, padding_y: 4, align: center) {
                Button(
                    id: mobile_open_decoder,
                    icon: "archivebox",
                    label: tr! {
                        "zh-Hans" => "解压 .br",
                        "en" => "Decompress .br",
                        "ja" => ".br 展開",
                        "ko" => ".br 해제",
                        "fr" => "Extraire .br",
                        "ru" => "Распаковать .br",
                        "tr" => ".br aç"
                    },
                    prominence: plain,
                    enabled: !app.busy
                ) => windows.decoder.open()
                Spacer
                IconButton(
                    id: mobile_open_settings,
                    icon: "gearshape",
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
                IconButton(
                    id: mobile_open_about,
                    icon: "info.circle",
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
            Divider

            // Single-column scrollable workflow
            ScrollView {
                Column(gap: 12, padding: 14) {
                    // Files section
                    Stack(variant: group_box) {
                        Column(gap: 8, padding: 12) {
                        Row(gap: 8, align: center) {
                            Text(
                                content: tr! {
                                    "zh-Hans" => "输入文件与文件夹",
                                    "en" => "Files and folders",
                                    "ja" => "ファイルとフォルダー",
                                    "ko" => "파일 및 폴더",
                                    "fr" => "Fichiers et dossiers",
                                    "ru" => "Файлы и папки",
                                    "tr" => "Dosya ve klasörler"
                                },
                                style: footnote,
                                emphasis: secondary
                            )
                            Spacer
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
                                    style: caption,
                                    emphasis: secondary
                                )
                            }
                        }

                        Row(gap: 8, align: center) {
                            Button(
                                id: mobile_add_files,
                                label: tr! {
                                    "zh-Hans" => "添加文件",
                                    "en" => "Add files",
                                    "ja" => "ファイルを追加",
                                    "ko" => "파일 추가",
                                    "fr" => "Ajouter des fichiers",
                                    "ru" => "Добавить файлы",
                                    "tr" => "Dosya ekle"
                                },
                                icon: "plus",
                                width: fill,
                                prominence: prominent,
                                pick: draft.picked_files,
                                files: "any",
                                enabled: !app.busy
                            ) => app.add_files(draft.picked_files)

                            Button(
                                id: mobile_add_folder,
                                label: tr! {
                                    "zh-Hans" => "添加文件夹",
                                    "en" => "Add folder",
                                    "ja" => "フォルダーを追加",
                                    "ko" => "폴더 추가",
                                    "fr" => "Ajouter un dossier",
                                    "ru" => "Добавить папку",
                                    "tr" => "Klasör ekle"
                                },
                                icon: "folder",
                                width: fill,
                                pick: draft.picked_folder,
                                files: "folder",
                                enabled: !app.busy
                            ) => app.add_folder(draft.picked_folder)
                        }

                        if app.has_entries {
                            Divider
                            Column(gap: 0) {
                                ForEach(items: app.entries, key: id) |entry| {
                                    Row(gap: 8, align: center) {
                                        if entry.is_dir {
                                            Label(title: entry.name, icon: "folder", display: icon)
                                        } else {
                                            Label(title: entry.name, icon: "images/file-doc.svg", display: icon)
                                        }
                                        Column(gap: 2) {
                                            Text(content: entry.name, lines: 1)
                                            Text(
                                                content: entry.size_text,
                                                style: caption,
                                                emphasis: secondary,
                                                lines: 1
                                            )
                                        }
                                        Spacer
                                        IconButton(
                                            id: mobile_remove_entry,
                                            icon: "xmark",
                                            label: tr! {
                                                "zh-Hans" => "移除",
                                                "en" => "Remove",
                                                "ja" => "削除",
                                                "ko" => "제거",
                                                "fr" => "Retirer",
                                                "ru" => "Убрать",
                                                "tr" => "Kaldır"
                                            },
                                            prominence: plain,
                                            enabled: !app.busy
                                        ) => app.remove_entry(entry.id)
                                    }
                                }
                                Row(align: center) {
                                    Spacer
                                    Button(
                                        id: mobile_clear_entries,
                                        label: tr! {
                                            "zh-Hans" => "清空",
                                            "en" => "Clear",
                                            "ja" => "クリア",
                                            "ko" => "비우기",
                                            "fr" => "Vider",
                                            "ru" => "Очистить",
                                            "tr" => "Temizle"
                                        },
                                        prominence: plain,
                                        role: destructive,
                                        enabled: !app.busy
                                    ) => app.clear_entries()
                                }
                            }
                        }
                        }
                    }

                    // Archive options section
                    Stack(variant: group_box) {
                        Column(gap: 10, padding: 14) {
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

                        Stack(enabled: !app.busy) {
                            Column(gap: 10) {
                                Picker(
                                    id: mobile_format,
                                    label: tr! {
                                        "zh-Hans" => "格式",
                                        "en" => "Format",
                                        "ja" => "形式",
                                        "ko" => "형식",
                                        "fr" => "Format",
                                        "ru" => "Формат",
                                        "tr" => "Biçim"
                                    },
                                    selected: app.format,
                                    style: menu
                                ) => app.set_format(app.format)

                                if app.show_codec {
                                    Picker(
                                        id: mobile_codec,
                                        label: tr! {
                                            "zh-Hans" => "编码",
                                            "en" => "Codec",
                                            "ja" => "符号化",
                                            "ko" => "코덱",
                                            "fr" => "Codec",
                                            "ru" => "Кодек",
                                            "tr" => "Kodlayıcı"
                                        },
                                        selected: app.codec,
                                        style: menu
                                    ) => app.set_codec(app.codec)
                                }

                                if app.show_bloatli_quality {
                                    Picker(
                                        id: mobile_bloatli_level,
                                        label: tr! {
                                            "zh-Hans" => "Bloatli 等级",
                                            "en" => "Bloatli level",
                                            "ja" => "Bloatli レベル",
                                            "ko" => "Bloatli 단계",
                                            "fr" => "Niveau Bloatli",
                                            "ru" => "Уровень Bloatli",
                                            "tr" => "Bloatli düzeyi"
                                        },
                                        selected: app.bloatli_quality,
                                        items: app.bloatli_levels,
                                        key: value,
                                        item_label: label,
                                        style: menu
                                    ) => app.set_bloatli_quality(app.bloatli_quality)
                                }

                                Column(gap: 4) {
                                    if app.using_target_size {
                                        Text(
                                            content: tr! {
                                                "zh-Hans" => "目标体积",
                                                "en" => "Target size",
                                                "ja" => "目標サイズ",
                                                "ko" => "목표 크기",
                                                "fr" => "Taille cible",
                                                "ru" => "Целевой размер",
                                                "tr" => "Hedef boyut"
                                            },
                                            style: footnote,
                                            emphasis: secondary
                                        )
                                    } else {
                                        Text(
                                            content: tr! {
                                                "zh-Hans" => "目标比例 (%)",
                                                "en" => "Target ratio (%)",
                                                "ja" => "目標比率 (%)",
                                                "ko" => "목표 비율 (%)",
                                                "fr" => "Rapport cible (%)",
                                                "ru" => "Целевой размер (%)",
                                                "tr" => "Hedef oran (%)"
                                            },
                                            style: footnote,
                                            emphasis: secondary
                                        )
                                    }
                                    Row(gap: 8, align: center) {
                                        Stack(
                                            variant: input_field,
                                            enabled: app.can_edit_target && !app.busy,
                                            align: leading
                                        ) {
                                            Row(variant: input_pad, align: center) {
                                                TextInput(
                                                    id: mobile_target_ratio,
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
                                        }
                                        Stack(enabled: app.can_edit_target && !app.busy, width: 88) {
                                            Picker(
                                                id: mobile_target_unit,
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
                                }

                                Switch(
                                    id: mobile_maximize,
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
                                    style: switch
                                ) => app.set_maximize(app.maximize)

                                if app.multiplier_hint != "" {
                                    Text(
                                        content: app.multiplier_hint,
                                        style: footnote,
                                        emphasis: secondary
                                    )
                                }

                                Stack(enabled: app.can_encrypt && !app.busy) {
                                    if app.allow_zip_crypto {
                                        Picker(
                                            id: mobile_encryption_zip,
                                            label: tr! {
                                                "zh-Hans" => "密码保护",
                                                "en" => "Encryption",
                                                "ja" => "暗号化",
                                                "ko" => "암호화",
                                                "fr" => "Chiffrement",
                                                "ru" => "Шифрование",
                                                "tr" => "Şifreleme"
                                            },
                                            selected: app.encryption,
                                            style: menu
                                        ) => app.set_encryption(app.encryption)
                                    } else {
                                        Picker(
                                            id: mobile_encryption_basic,
                                            label: tr! {
                                                "zh-Hans" => "密码保护",
                                                "en" => "Encryption",
                                                "ja" => "暗号化",
                                                "ko" => "암호화",
                                                "fr" => "Chiffrement",
                                                "ru" => "Шифрование",
                                                "tr" => "Şifreleme"
                                            },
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

                                if app.needs_password {
                                    Column(gap: 4) {
                                        Text(
                                            content: tr! {
                                                "zh-Hans" => "密码",
                                                "en" => "Password",
                                                "ja" => "パスワード",
                                                "ko" => "비밀번호",
                                                "fr" => "Mot de passe",
                                                "ru" => "Пароль",
                                                "tr" => "Parola"
                                            },
                                            style: footnote,
                                            emphasis: secondary
                                        )
                                        Stack(variant: input_field, align: leading) {
                                            Row(variant: input_pad, align: center) {
                                                TextInput(
                                                    id: mobile_password,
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
                                    }
                                }

                                if app.can_set_mtime {
                                    Picker(
                                        id: mobile_mtime_mode,
                                        label: tr! {
                                            "zh-Hans" => "修改时间",
                                            "en" => "Modified time",
                                            "ja" => "更新日時",
                                            "ko" => "수정 시간",
                                            "fr" => "Date de modif.",
                                            "ru" => "Время изм.",
                                            "tr" => "Dosya zamanı"
                                        },
                                        selected: app.mtime_mode,
                                        style: menu
                                    ) => app.set_mtime_mode(app.mtime_mode)
                                }

                                if app.can_edit_custom_mtime {
                                    Column(gap: 4) {
                                        Text(
                                            content: tr! {
                                                "zh-Hans" => "指定时间",
                                                "en" => "Timestamp",
                                                "ja" => "指定日時",
                                                "ko" => "지정 시간",
                                                "fr" => "Horodatage",
                                                "ru" => "Дата и время",
                                                "tr" => "Tarih ve saat"
                                            },
                                            style: footnote,
                                            emphasis: secondary
                                        )
                                        Stack(variant: input_field, align: leading) {
                                            Row(variant: input_pad, align: center) {
                                                TextInput(
                                                    id: mobile_custom_mtime,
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
                        }
                    }

                    // Primary actions & progress
                    Row(gap: 10, align: center) {
                        Button(
                            id: mobile_preview_size,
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
                                id: mobile_cancel_task,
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
                                id: mobile_create_archive,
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

                    if app.busy {
                        if app.progress_indeterminate {
                            Progress(style: bar)
                        } else {
                            Progress(value: app.progress, total: 1, style: bar)
                        }
                    }

                    // Result card (shown when a preview or written archive result is ready)
                    if app.has_result {
                        Stack(variant: group_box) {
                            Column(gap: 8, padding: 14) {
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

                            if app.can_share_output {
                                Button(
                                    id: mobile_share_output,
                                    label: tr! {
                                        "zh-Hans" => "分享 / 打开产物",
                                        "en" => "Share / Open archive",
                                        "ja" => "共有 / 開く",
                                        "ko" => "공유 / 열기",
                                        "fr" => "Partager / Ouvrir",
                                        "ru" => "Поделиться / Открыть",
                                        "tr" => "Paylaş / Aç"
                                    },
                                    icon: "square.and.arrow.up",
                                    width: fill,
                                    prominence: prominent
                                ) => app.open_or_share_output()
                            }
                            }
                        }
                    }

                    // Status feedback
                    if app.status_is_error {
                        Text(
                            content: app.status_text,
                            style: footnote,
                            color: status.error
                        )
                    } else {
                        Text(
                            content: app.status_text,
                            style: footnote,
                            emphasis: secondary
                        )
                    }
                }
            }
        }
    }
}
