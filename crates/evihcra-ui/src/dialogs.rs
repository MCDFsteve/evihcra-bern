//! Secondary windows: Settings, About (with offline donation QR modal) and Bloatli Decoder.

use crate::{AboutDraft, AppWindows, DecoderDraft};
use bern::prelude::*;
use evihcra_protocol::evihcra;

/// Settings window: appearance mode, 8-language selector, and usage reference.
#[component]
pub fn settings_window(app: evihcra::Client) -> impl View {
    ui! {
        Form {
            Section(
                title: tr! {
                    "zh-Hans" => "外观与语言",
                    "en" => "Appearance & Language",
                    "ja" => "外観と言語",
                    "ko" => "테마 및 언어",
                    "fr" => "Apparence et langue",
                    "ru" => "Оформление и язык",
                    "tr" => "Görünüm ve dil"
                }
            ) {
                Picker(
                    id: appearance_picker,
                    label: tr! {
                        "zh-Hans" => "外观",
                        "en" => "Theme",
                        "ja" => "外観",
                        "ko" => "테마",
                        "fr" => "Apparence",
                        "ru" => "Оформление",
                        "tr" => "Görünüm"
                    },
                    selected: app.appearance,
                    style: menu
                ) => app.set_appearance(app.appearance)

                LanguagePicker(
                    id: language_picker,
                    label: tr! {
                        "zh-Hans" => "语言",
                        "en" => "Language",
                        "ja" => "言語",
                        "ko" => "언어",
                        "fr" => "Langue",
                        "ru" => "Язык",
                        "tr" => "Dil"
                    }
                )
            }

            Section(
                title: tr! {
                    "zh-Hans" => "使用说明",
                    "en" => "Help",
                    "ja" => "使い方",
                    "ko" => "도움말",
                    "fr" => "Aide",
                    "ru" => "Справка",
                    "tr" => "Yardım"
                }
            ) {
                Text(
                    content: tr! {
                        "zh-Hans" => "可按目标比例（%）或目标体积（B / KiB–GiB / KB–GB）规划归档。比例 = 产物字节 ÷ 原始字节 × 100%，每个编码块均包含真实数据，预估功能显示精确结果。",
                        "en" => "Target either an expansion ratio (%) or an archive byte size (B / KiB–GiB / KB–GB). Ratio = archive bytes / original bytes × 100%; every block carries real data and preview shows the exact attainable result.",
                        "ja" => "目標比率（%）または目標サイズ（B / KiB–GiB / KB–GB）で計画できます。比率 = 出力バイト / 元バイト × 100% で、各ブロックは実データを含みます。",
                        "ko" => "목표 비율(%) 또는 목표 크기(B / KiB–GiB / KB–GB)로 계획할 수 있습니다. 비율 = 출력 바이트 / 원본 바이트 × 100%이며 각 블록에는 실제 데이터가 포함됩니다.",
                        "fr" => "Définissez un rapport cible (%) ou une taille cible (B / KiB–GiB / KB–GB). Rapport = octets de sortie / octets d’origine × 100 % ; chaque bloc porte des données réelles.",
                        "ru" => "Можно задать целевое отношение (%) или размер архива (B / KiB–GiB / KB–GB). Отношение = байты выхода / исходные байты × 100%; каждый блок содержит реальные данные.",
                        "tr" => "Hedef oran (%) veya hedef arşiv boyutu (B / KiB–GiB / KB–GB) seçilebilir. Oran = çıktı baytı / özgün bayt × 100; her blok gerçek veri taşır."
                    },
                    style: footnote
                )
                Text(
                    content: tr! {
                        "zh-Hans" => "ZIP 密码仅支持可打印 ASCII 字符；如需中文或 Unicode 密码，请使用 7z AES-256。Office 格式重打包现有单个文档。",
                        "en" => "ZIP passwords require printable ASCII; use 7z AES-256 for Unicode passwords. Office formats re-encode a single existing document.",
                        "ja" => "ZIP パスワードは印字可能 ASCII のみです。Unicode には 7z AES-256 を使用してください。Office 形式は既存文書 1 つの内部 ZIP を再符号化します。",
                        "ko" => "ZIP 비밀번호는 출력 가능한 ASCII만 지원합니다. 유니코드는 7z AES-256을 사용하세요. Office 형식은 기존 문서 하나의 내부 ZIP을 다시 인코딩합니다.",
                        "fr" => "Les mots de passe ZIP exigent de l’ASCII imprimable ; utilisez 7z AES-256 pour Unicode. Les formats Office réencodent un document existant unique.",
                        "ru" => "Пароль ZIP должен состоять из печатного ASCII; для Unicode выберите 7z AES-256. Форматы Office перекодируют один существующий документ.",
                        "tr" => "ZIP parolası yazdırılabilir ASCII olmalıdır; Unicode için 7z AES-256 kullanın. Office biçimleri tek bir mevcut belgeyi yeniden kodlar."
                    },
                    style: footnote,
                    emphasis: secondary
                )
                Text(
                    content: tr! {
                        "zh-Hans" => "流式处理，无固定大小上限；大 ZIP 自动启用 ZIP64。目标文件已存在时不会覆盖。",
                        "en" => "Streaming with no fixed size cap; large ZIP archives use ZIP64 automatically. Existing output files are never overwritten.",
                        "ja" => "ストリーミング処理で固定上限はありません。大規模 ZIP は自動で ZIP64 を使用し、既存ファイルは上書きしません。",
                        "ko" => "고정 크기 제한 없이 스트리밍 처리하며 대용량 ZIP은 자동으로 ZIP64를 사용합니다. 기존 출력 파일은 덮어쓰지 않습니다.",
                        "fr" => "Traitement en flux sans plafond fixe ; ZIP64 est activé automatiquement pour les grandes archives et les fichiers existants ne sont pas écrasés.",
                        "ru" => "Потоковая обработка без фиксированного лимита; для больших ZIP автоматически используется ZIP64, существующие файлы не перезаписываются.",
                        "tr" => "Sabit boyut sınırı olmadan akış işleme; büyük ZIP arşivleri otomatik ZIP64 kullanır ve mevcut dosyaların üzerine yazılmaz."
                    },
                    style: footnote,
                    emphasis: secondary
                )
            }
        }
    }
}

/// About dialog replicating the native Evihcra About window with offline donation QR modal.
#[component]
pub fn about_window(
    app: evihcra::Client,
    windows: AppWindows,
    #[session] draft: AboutDraft,
) -> impl View {
    ui! {
        Stack {
            ScrollView {
            Column(gap: 10, padding: 16) {
                Row(gap: 14, align: center) {
                    Image(
                        source: "images/icon.png",
                        label: tr! {
                            "zh-Hans" => "不压缩包 Evihcra",
                            "en" => "Evihcra",
                            "ja" => "Evihcra",
                            "ko" => "Evihcra",
                            "fr" => "Evihcra",
                            "ru" => "Evihcra",
                            "tr" => "Evihcra"
                        },
                        width: 56,
                        height: 56,
                        corner: 10
                    )
                    Column(gap: 4) {
                        Text(
                            content: tr! {
                                "zh-Hans" => "不压缩包 Evihcra",
                                "en" => "Evihcra",
                                "ja" => "Evihcra",
                                "ko" => "Evihcra",
                                "fr" => "Evihcra",
                                "ru" => "Evihcra",
                                "tr" => "Evihcra"
                            },
                            style: title2
                        )
                        Text(
                            content: tr! {
                                "zh-Hans" => "版本 {version} · {arch}",
                                "en" => "Version {version} · {arch}",
                                "ja" => "バージョン {version} · {arch}",
                                "ko" => "버전 {version} · {arch}",
                                "fr" => "Version {version} · {arch}",
                                "ru" => "Версия {version} · {arch}",
                                "tr" => "Sürüm {version} · {arch}";
                                version: app.core_version,
                                arch: app.arch_info
                            },
                            style: subheadline,
                            emphasis: secondary
                        )
                    }
                }

                Column(gap: 6) {
                    Text(
                        content: tr! {
                            "zh-Hans" => "作者：恒烈 / Henglie / EternalBlaze",
                            "en" => "Author: Henglie / EternalBlaze",
                            "ja" => "作者：Henglie / EternalBlaze",
                            "ko" => "제작: Henglie / EternalBlaze",
                            "fr" => "Auteur : Henglie / EternalBlaze",
                            "ru" => "Автор: Henglie / EternalBlaze",
                            "tr" => "Geliştiren: Henglie / EternalBlaze"
                        }
                    )
                    Text(
                        content: tr! {
                            "zh-Hans" => "跨平台原生界面基于 Bern 构建",
                            "en" => "Cross-platform native interface built with Bern",
                            "ja" => "Bern によるクロスプラットフォームネイティブ UI",
                            "ko" => "Bern 기반 크로스 플랫폼 네이티브 UI",
                            "fr" => "Interface native multiplateforme conçue avec Bern",
                            "ru" => "Кроссплатформенный нативный интерфейс на Bern",
                            "tr" => "Bern ile oluşturulmuş çok platformlu yerel arayüz"
                        },
                        style: footnote,
                        emphasis: secondary
                    )

                    Row(gap: 8, align: center) {
                        Text(
                            content: tr! {
                                "zh-Hans" => "公开仓库：Henglie/Evihcra",
                                "en" => "Public repository: Henglie/Evihcra",
                                "ja" => "公開リポジトリ：Henglie/Evihcra",
                                "ko" => "공개 저장소: Henglie/Evihcra",
                                "fr" => "Dépôt public : Henglie/Evihcra",
                                "ru" => "Открытый репозиторий: Henglie/Evihcra",
                                "tr" => "Açık depo: Henglie/Evihcra"
                            }
                        )
                        Spacer
                        Button(
                            id: open_repository,
                            label: tr! {
                                "zh-Hans" => "打开仓库",
                                "en" => "Open",
                                "ja" => "開く",
                                "ko" => "열기",
                                "fr" => "Ouvrir",
                                "ru" => "Открыть",
                                "tr" => "Aç"
                            },
                            icon: "arrow.up.right.square",
                            prominence: plain
                        ) => app.open_repository()
                    }

                    Text(
                        content: app.repository_url,
                        style: code,
                        selectable: true
                    )

                    Text(
                        content: tr! {
                            "zh-Hans" => "构建日期（UTC）：{date}",
                            "en" => "Build date (UTC): {date}",
                            "ja" => "ビルド日 (UTC): {date}",
                            "ko" => "빌드 날짜 (UTC): {date}",
                            "fr" => "Compilation (UTC) : {date}",
                            "ru" => "Дата сборки (UTC): {date}",
                            "tr" => "Derleme tarihi (UTC): {date}";
                            date: app.build_date
                        },
                        style: footnote,
                        emphasis: secondary
                    )

                    Text(
                        content: app.license_summary,
                        style: caption,
                        emphasis: secondary,
                        selectable: true
                    )
                }

                if app.about_feedback != "" {
                    Text(
                        content: app.about_feedback,
                        style: footnote,
                        color: status.success
                    )
                }

                Divider

                if window.compact {
                    Column(gap: 8) {
                        Row(gap: 8, align: center) {
                            Button(
                                id: open_donate_compact,
                                label: tr! {
                                    "zh-Hans" => "投喂…",
                                    "en" => "Support…",
                                    "ja" => "作者を支援…",
                                    "ko" => "후원…",
                                    "fr" => "Soutenir…",
                                    "ru" => "Поддержать…",
                                    "tr" => "Destekle…"
                                },
                                icon: "heart",
                                width: fill
                            ) => draft.donate_open.set(true)

                            Button(
                                id: copy_about_info_compact,
                                label: tr! {
                                    "zh-Hans" => "复制信息",
                                    "en" => "Copy info",
                                    "ja" => "情報をコピー",
                                    "ko" => "정보 복사",
                                    "fr" => "Copier les infos",
                                    "ru" => "Копировать сведения",
                                    "tr" => "Bilgileri kopyala"
                                },
                                width: fill
                            ) => app.copy_about_info()
                        }

                        Button(
                            id: copy_repo_url_compact,
                            label: tr! {
                                "zh-Hans" => "复制仓库地址",
                                "en" => "Copy repository",
                                "ja" => "リポジトリをコピー",
                                "ko" => "저장소 주소 복사",
                                "fr" => "Copier le dépôt",
                                "ru" => "Копировать адрес",
                                "tr" => "Depo adresini kopyala"
                            },
                            width: fill
                        ) => app.copy_repo_url()
                    }
                } else {
                    Row(gap: 8, align: center) {
                        Button(
                            id: open_donate,
                            label: tr! {
                                "zh-Hans" => "投喂…",
                                "en" => "Support…",
                                "ja" => "作者を支援…",
                                "ko" => "후원…",
                                "fr" => "Soutenir…",
                                "ru" => "Поддержать…",
                                "tr" => "Destekle…"
                            },
                            icon: "heart"
                        ) => draft.donate_open.set(true)

                        Button(
                            id: copy_repo_url,
                            label: tr! {
                                "zh-Hans" => "复制仓库地址",
                                "en" => "Copy repository",
                                "ja" => "リポジトリをコピー",
                                "ko" => "저장소 주소 복사",
                                "fr" => "Copier le dépôt",
                                "ru" => "Копировать адрес",
                                "tr" => "Depo adresini kopyala"
                            }
                        ) => app.copy_repo_url()

                        Spacer

                        Button(
                            id: copy_about_info,
                            label: tr! {
                                "zh-Hans" => "复制信息",
                                "en" => "Copy info",
                                "ja" => "情報をコピー",
                                "ko" => "정보 복사",
                                "fr" => "Copier les infos",
                                "ru" => "Копировать сведения",
                                "tr" => "Bilgileri kopyala"
                            }
                        ) => app.copy_about_info()

                        Button(
                            id: close_about,
                            label: tr! {
                                "zh-Hans" => "关闭",
                                "en" => "Close",
                                "ja" => "閉じる",
                                "ko" => "닫기",
                                "fr" => "Fermer",
                                "ru" => "Закрыть",
                                "tr" => "Kapat"
                            },
                            prominence: prominent,
                            default_focus: true
                        ) => windows.about.close()
                    }
                }
            }
            }

            if draft.donate_open {
                Modal(width: 360) {
                    Column(gap: 10, padding: 18, align: center) {
                        Text(
                            content: tr! {
                                "zh-Hans" => "投喂作者",
                                "en" => "Support the author",
                                "ja" => "作者を支援",
                                "ko" => "제작자 후원",
                                "fr" => "Soutenir l’auteur",
                                "ru" => "Поддержать автора",
                                "tr" => "Geliştiriciyi destekle"
                            },
                            style: headline
                        )
                        Image(
                            source: "images/contribution.jpg",
                            label: tr! {
                                "zh-Hans" => "投喂作者",
                                "en" => "Support the author",
                                "ja" => "作者を支援",
                                "ko" => "제작자 후원",
                                "fr" => "Soutenir l’auteur",
                                "ru" => "Поддержать автора",
                                "tr" => "Geliştiriciyi destekle"
                            },
                            width: 240,
                            height: 240,
                            fit: contain,
                            corner: 8
                        )
                        Text(
                            content: tr! {
                                "zh-Hans" => "微信 / 支付宝扫码投喂。完全自愿，不影响任何功能。",
                                "en" => "Scan with WeChat / Alipay. Entirely voluntary; all features remain available.",
                                "ja" => "WeChat / Alipay で読み取れます。支援は任意で、機能制限はありません。",
                                "ko" => "WeChat / Alipay로 스캔하세요. 후원은 자율이며 모든 기능을 사용할 수 있습니다.",
                                "fr" => "Scannez avec WeChat / Alipay. Soutien facultatif, toutes les fonctions restent disponibles.",
                                "ru" => "Сканируйте через WeChat / Alipay. Поддержка добровольная, все функции доступны.",
                                "tr" => "WeChat / Alipay ile tarayın. Destek isteğe bağlıdır; tüm özellikler açıktır."
                            },
                            style: footnote,
                            emphasis: secondary
                        )
                        Text(
                            content: tr! {
                                "zh-Hans" => "二维码内置于程序，打开此页无需联网。",
                                "en" => "The image is embedded; opening this page needs no network.",
                                "ja" => "画像は内蔵されており、通信は不要です。",
                                "ko" => "이미지가 내장되어 있어 인터넷이 필요 없습니다.",
                                "fr" => "Image intégrée, aucune connexion nécessaire.",
                                "ru" => "Изображение встроено, подключение не требуется.",
                                "tr" => "Görsel gömülüdür; bağlantı gerekmez."
                            },
                            style: caption,
                            emphasis: secondary
                        )
                        Button(
                            id: close_donate,
                            label: tr! {
                                "zh-Hans" => "关闭",
                                "en" => "Close",
                                "ja" => "閉じる",
                                "ko" => "닫기",
                                "fr" => "Fermer",
                                "ru" => "Закрыть",
                                "tr" => "Kapat"
                            },
                            prominence: prominent,
                            default_focus: true
                        ) => draft.donate_open.set(false)
                    }
                } => draft.donate_open.set(false)
            }
        }
    }
}

/// Bloatli `.br` / `.tar.br` decompression and stream verification dialog.
#[component]
pub fn decoder_window(
    app: evihcra::Client,
    windows: AppWindows,
    #[session] draft: DecoderDraft,
) -> impl View {
    ui! {
        Column(gap: 12, padding: 18) {
            if app.decode_busy {
                Shortcut(key: "escape") => app.cancel_task()
            }

            Column(gap: 6) {
                Text(
                    content: tr! {
                        "zh-Hans" => "源文件 (.br / .tar.br)",
                        "en" => "Source file (.br / .tar.br)",
                        "ja" => "ソースファイル (.br / .tar.br)",
                        "ko" => "원본 파일 (.br / .tar.br)",
                        "fr" => "Fichier source (.br / .tar.br)",
                        "ru" => "Исходный файл (.br / .tar.br)",
                        "tr" => "Kaynak dosya (.br / .tar.br)"
                    },
                    style: footnote,
                    emphasis: secondary
                )
                Row(gap: 8, align: center) {
                    if app.decode_input_path != "" {
                        Text(content: app.decode_input_path, style: code, lines: 1)
                    } else {
                        Text(
                            content: tr! {
                                "zh-Hans" => "未选择文件",
                                "en" => "No file selected",
                                "ja" => "ファイル未選択",
                                "ko" => "선택된 파일 없음",
                                "fr" => "Aucun fichier sélectionné",
                                "ru" => "Файл не выбран",
                                "tr" => "Dosya seçilmedi"
                            },
                            emphasis: secondary
                        )
                    }
                    Spacer
                    Button(
                        id: pick_decode_input,
                        label: tr! {
                            "zh-Hans" => "选择文件…",
                            "en" => "Choose file…",
                            "ja" => "ファイルを選択…",
                            "ko" => "파일 선택…",
                            "fr" => "Choisir…",
                            "ru" => "Выбрать…",
                            "tr" => "Dosya seç…"
                        },
                        pick: draft.input_file,
                        files: ".br",
                        enabled: !app.decode_busy
                    ) => app.set_decode_input(draft.input_file)
                }
            }

            Column(gap: 6) {
                Text(
                    content: tr! {
                        "zh-Hans" => "解压到",
                        "en" => "Save decoded file as",
                        "ja" => "展開先",
                        "ko" => "압축 해제 위치",
                        "fr" => "Enregistrer le fichier sous",
                        "ru" => "Сохранить файл как",
                        "tr" => "Çıktıyı farklı kaydet"
                    },
                    style: footnote,
                    emphasis: secondary
                )
                Row(gap: 8, align: center) {
                    Stack(variant: input_field, enabled: !app.decode_busy, align: leading) {
                        Row(variant: input_pad, align: center) {
                            TextInput(
                                id: decode_output_path,
                                label: tr! {
                                    "zh-Hans" => "解压到",
                                    "en" => "Save decoded file as",
                                    "ja" => "展開先",
                                    "ko" => "압축 해제 위치",
                                    "fr" => "Enregistrer le fichier sous",
                                    "ru" => "Сохранить файл как",
                                    "tr" => "Çıktıyı farklı kaydet"
                                },
                                label_hidden: true,
                                current: app.decode_output_path,
                                prompt: tr! {
                                    "zh-Hans" => "留空仅校验数据流",
                                    "en" => "Leave blank to verify stream only",
                                    "ja" => "空欄でストリーム検証のみ",
                                    "ko" => "비워 두면 스트림만 검증",
                                    "fr" => "Laisser vide pour vérifier le flux",
                                    "ru" => "Пусто — только проверка потока",
                                    "tr" => "Yalnızca akışı doğrulamak için boş bırakın"
                                }
                            ) => app.set_decode_output_text(app.decode_output_path)
                        }
                    }
                    Button(
                        id: browse_decode_output,
                        label: tr! {
                            "zh-Hans" => "浏览…",
                            "en" => "Browse…",
                            "ja" => "参照…",
                            "ko" => "찾아보기…",
                            "fr" => "Parcourir…",
                            "ru" => "Обзор…",
                            "tr" => "Göz at…"
                        },
                        save: draft.output_file,
                        enabled: !app.decode_busy
                    ) => app.set_decode_output(draft.output_file)
                }
            }

            if app.decode_busy {
                Progress(style: bar)
            }

            if app.decode_status != "" {
                if app.decode_is_error {
                    Text(
                        content: app.decode_status,
                        style: footnote,
                        color: status.error
                    )
                } else {
                    Text(
                        content: app.decode_status,
                        style: footnote,
                        emphasis: secondary
                    )
                }
            }

            if !window.compact {
                Spacer
            }
            Divider

            Row(gap: 8, align: center) {
                if app.decode_can_open_output {
                    Button(
                        id: open_decoded_output,
                        label: tr! {
                            "zh-Hans" => "打开产物",
                            "en" => "Open output",
                            "ja" => "出力を開く",
                            "ko" => "출력 열기",
                            "fr" => "Ouvrir la sortie",
                            "ru" => "Открыть файл",
                            "tr" => "Çıktıyı aç"
                        },
                        icon: "arrow.up.right.square"
                    ) => app.open_decoded_output()
                }
                Spacer
                if app.decode_busy {
                    Button(
                        id: cancel_decode,
                        label: tr! {
                            "zh-Hans" => "取消",
                            "en" => "Cancel",
                            "ja" => "キャンセル",
                            "ko" => "취소",
                            "fr" => "Annuler",
                            "ru" => "Отмена",
                            "tr" => "İptal"
                        },
                        role: destructive
                    ) => app.cancel_task()
                } else {
                    Button(
                        id: start_decode,
                        label: tr! {
                            "zh-Hans" => "开始解压",
                            "en" => "Decompress",
                            "ja" => "展開",
                            "ko" => "압축 해제",
                            "fr" => "Décompresser",
                            "ru" => "Распаковать",
                            "tr" => "Sıkıştırmayı aç"
                        },
                        prominence: prominent,
                        enabled: app.decode_input_path != ""
                    ) => app.run_decode_bloatli()
                }
                if !window.compact {
                    Button(
                        id: close_decoder,
                        label: tr! {
                            "zh-Hans" => "关闭",
                            "en" => "Close",
                            "ja" => "閉じる",
                            "ko" => "닫기",
                            "fr" => "Fermer",
                            "ru" => "Закрыть",
                            "tr" => "Kapat"
                        }
                    ) => windows.decoder.close()
                }
            }
        }
    }
}
