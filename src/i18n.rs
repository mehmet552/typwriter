#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Turkish,
    English,
}

#[allow(dead_code)]
impl Language {
    pub fn all() -> Vec<Language> {
        vec![Language::Turkish, Language::English]
    }

    pub fn name(&self) -> &'static str {
        match self {
            Language::Turkish => "Türkçe",
            Language::English => "English",
        }
    }
}

#[allow(dead_code)]
pub struct Strings {
    pub app_title: &'static str,
    pub subtitle_default: &'static str,
    pub open_tooltip: &'static str,
    pub save_tooltip: &'static str,
    pub save_as_tooltip: &'static str,
    pub fullscreen_tooltip: &'static str,
    pub settings_tooltip: &'static str,
    pub words_label: &'static str,
    pub chars_label: &'static str,
    pub line_label: &'static str,
    pub column_label: &'static str,
    pub saved_prefix: &'static str,
    pub opened_prefix: &'static str,
    pub save_dialog_title: &'static str,
    pub open_dialog_title: &'static str,
    pub animation_switch: &'static str,
    pub sound_switch: &'static str,
    pub language_label: &'static str,
    pub atmosphere_label: &'static str,
    pub atm_silent: &'static str,
    pub atm_fireplace: &'static str,
    pub atm_rain: &'static str,
    pub atm_night: &'static str,
    pub atm_jazz: &'static str,
    pub paper_format_label: &'static str,
    pub format_a4: &'static str,
    pub format_a5: &'static str,
    pub format_novel: &'static str,
    pub font_size_label: &'static str,
    pub open_error_title: &'static str,
    pub save_error_title: &'static str,
    pub ambient_volume_label: &'static str,
    pub ambient_volume_subtitle: &'static str,
    pub file_filter_supported: &'static str,
    pub file_filter_all: &'static str,
    pub unsaved_title: &'static str,
    pub unsaved_detail: &'static str,
    pub btn_cancel: &'static str,
    pub btn_discard: &'static str,
    pub btn_save: &'static str,
    pub new_tooltip: &'static str,
    pub search_tooltip: &'static str,
    pub search_placeholder: &'static str,
    pub page_label: &'static str,
    pub lang_toggle_tooltip: &'static str,
    pub recovery_title: &'static str,
    pub recovery_detail: &'static str,
    pub btn_restore: &'static str,
    pub pause_focus: &'static str,
    pub resume_focus: &'static str,
    pub focus_toggle_tooltip: &'static str,
}

pub fn get_strings(lang: Language) -> Strings {
    match lang {
        Language::Turkish => Strings {
            app_title: "Typwriter",
            subtitle_default: "Daktilo Odaklanma Alanı",
            open_tooltip: "Belge Aç (Ctrl+O)",
            save_tooltip: "Kaydet (Ctrl+S)",
            save_as_tooltip: "Farklı Kaydet (Ctrl+Shift+S)",
            fullscreen_tooltip: "Tam Ekran (F11)",
            settings_tooltip: "Ayarlar",
            words_label: "Kelimeler",
            chars_label: "Karakterler",
            line_label: "Satır",
            column_label: "Sütun",
            saved_prefix: "Kaydedildi",
            opened_prefix: "Dosya",
            save_dialog_title: "Belge Kaydet",
            open_dialog_title: "Belge Aç (.docx, .txt, .md)",
            animation_switch: "Daktilo Animasyonu",
            sound_switch: "Daktilo Sesleri",
            language_label: "Dil / Language",
            atmosphere_label: "Atmosfer",
            atm_silent: "Sessiz",
            atm_fireplace: "Şömine",
            atm_rain: "Yağmur",
            atm_night: "Gece",
            atm_jazz: "Jazz",
            paper_format_label: "Kağıt Formatı",
            format_a4: "A4 Sayfa (210×297mm, ~76 karakter/satır, 60 satır)",
            format_a5: "A5 Sayfa (148×210mm, ~54 karakter/satır, 42 satır)",
            format_novel: "Roman / Kitap (5.5×8.5 inç, ~44 karakter/satır, 36 satır)",
            font_size_label: "Yazı puntosu",
            open_error_title: "Belge Açılamadı",
            save_error_title: "Belge Kaydedilemedi",
            ambient_volume_label: "Atmosfer Ses Seviyesi",
            ambient_volume_subtitle: "Ortam seslerinin ses düzeyi",
            file_filter_supported: "Desteklenen Belgeler (.docx, .txt, .md)",
            file_filter_all: "Tüm Dosyalar",
            unsaved_title: "Kaydedilmemiş Değişiklikler",
            unsaved_detail: "Kapatmadan önce değişikliklerinizi kaydetmek ister misiniz?",
            btn_cancel: "İptal",
            btn_discard: "Kaydetme",
            btn_save: "Kaydet",
            new_tooltip: "Yeni Belge (Ctrl+N)",
            search_tooltip: "Metinde Ara (Ctrl+F)",
            search_placeholder: "Ara...",
            page_label: "Sayfa",
            lang_toggle_tooltip: "Dili Değiştir (Türkçe / English)",
            recovery_title: "Kurtarılacak Taslak Bulundu",
            recovery_detail: "Önceki oturumdan kaydedilmemiş bir taslak bulundu. Geri yüklemek ister misiniz?",
            btn_restore: "Geri Yükle",
            pause_focus: "Fokusa Ara Ver",
            resume_focus: "Fokusa Dön",
            focus_toggle_tooltip: "Odak modunu aç/kapat (F9)",
        },
        Language::English => Strings {
            app_title: "Typwriter",
            subtitle_default: "Typewriter Focus Space",
            open_tooltip: "Open Document (Ctrl+O)",
            save_tooltip: "Save (Ctrl+S)",
            save_as_tooltip: "Save As (Ctrl+Shift+S)",
            fullscreen_tooltip: "Fullscreen (F11)",
            settings_tooltip: "Settings",
            words_label: "Words",
            chars_label: "Characters",
            line_label: "Line",
            column_label: "Column",
            saved_prefix: "Saved",
            opened_prefix: "File",
            save_dialog_title: "Save Document",
            open_dialog_title: "Open Document (.docx, .txt, .md)",
            animation_switch: "Typewriter Animation",
            sound_switch: "Typewriter Sounds",
            language_label: "Language / Dil",
            atmosphere_label: "Atmosphere",
            atm_silent: "Silent",
            atm_fireplace: "Fireplace",
            atm_rain: "Rain",
            atm_night: "Night",
            atm_jazz: "Jazz",
            paper_format_label: "Paper Format",
            format_a4: "A4 Page (210×297mm, ~76 chars/line, 60 lines)",
            format_a5: "A5 Page (148×210mm, ~54 chars/line, 42 lines)",
            format_novel: "Novel / Book (5.5×8.5 in, ~44 chars/line, 36 lines)",
            font_size_label: "Font size",
            open_error_title: "Could Not Open Document",
            save_error_title: "Could Not Save Document",
            ambient_volume_label: "Ambient Volume",
            ambient_volume_subtitle: "Volume level for background atmosphere sounds",
            file_filter_supported: "Supported Documents (.docx, .txt, .md)",
            file_filter_all: "All Files",
            unsaved_title: "Unsaved Changes",
            unsaved_detail: "Do you want to save your changes before closing?",
            btn_cancel: "Cancel",
            btn_discard: "Discard",
            btn_save: "Save",
            new_tooltip: "New Document (Ctrl+N)",
            search_tooltip: "Find in Text (Ctrl+F)",
            search_placeholder: "Search...",
            page_label: "Page",
            lang_toggle_tooltip: "Switch Language (Turkish / English)",
            recovery_title: "Unsaved Draft Found",
            recovery_detail: "An unsaved draft from a previous session was found. Would you like to restore it?",
            btn_restore: "Restore",
            pause_focus: "Pause Focus",
            resume_focus: "Resume Focus",
            focus_toggle_tooltip: "Toggle focus mode (F9)",
        },
    }
}

#[cfg(test)]
mod tests {
    use super::{get_strings, Language};

    #[test]
    fn bilingual_strings_are_populated() {
        let tr = get_strings(Language::Turkish);
        let en = get_strings(Language::English);
        assert_ne!(tr.pause_focus, en.pause_focus);
        assert_ne!(tr.resume_focus, en.resume_focus);
        assert!(!tr.format_a4.is_empty());
        assert!(!en.format_novel.is_empty());
    }
}
