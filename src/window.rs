use gtk4::prelude::*;
use libadwaita as adw;
use adw::prelude::*;
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use crate::i18n::{get_strings, Language};

#[derive(Clone)]
enum SubtitleState {
    Default,
    Opened(String),
    Saved(String),
}

fn apply_subtitle(title: &adw::WindowTitle, state: &SubtitleState, lang: Language, is_dirty: bool) {
    let strings = get_strings(lang);
    let prefix = if is_dirty { "• " } else { "" };
    match state {
        SubtitleState::Default => title.set_subtitle(&format!("{}{}", prefix, strings.subtitle_default)),
        SubtitleState::Opened(name) => {
            title.set_subtitle(&format!("{}{}: {}", prefix, strings.opened_prefix, name))
        }
        SubtitleState::Saved(name) => {
            title.set_subtitle(&format!("{}{}: {}", prefix, strings.saved_prefix, name))
        }
    }
}

fn build_file_filters(lang: Language) -> gtk4::gio::ListStore {
    let strings = get_strings(lang);
    let store = gtk4::gio::ListStore::new::<gtk4::FileFilter>();

    let doc_filter = gtk4::FileFilter::new();
    doc_filter.set_name(Some(strings.file_filter_supported));
    doc_filter.add_pattern("*.docx");
    doc_filter.add_pattern("*.txt");
    doc_filter.add_pattern("*.md");
    store.append(&doc_filter);

    let all_filter = gtk4::FileFilter::new();
    all_filter.set_name(Some(strings.file_filter_all));
    all_filter.add_pattern("*");
    store.append(&all_filter);

    store
}

fn show_error_dialog(parent: Option<&gtk4::Window>, title: &str, detail: &str) {
    let dialog = gtk4::AlertDialog::builder()
        .modal(true)
        .message(title)
        .detail(detail)
        .build();
    dialog.show(parent);
}

fn build_atmosphere_model(lang: Language) -> gtk4::StringList {
    let labels: Vec<String> = crate::atmosphere::Atmosphere::all()
        .iter()
        .map(|a| format!("{} {}", a.icon(), a.label_for(lang)))
        .collect();
    gtk4::StringList::new(&labels.iter().map(|s| s.as_str()).collect::<Vec<_>>())
}

fn status_text(buffer: &gtk4::TextBuffer, lang: Language) -> String {
    let strings = get_strings(lang);
    let (words, chars) = crate::editor::get_stats(buffer);
    let cursor = buffer.iter_at_mark(&buffer.get_insert());
    format!(
        "{}: {} | {}: {} | {}: {} | {}: {}",
        strings.words_label,
        words,
        strings.chars_label,
        chars,
        strings.line_label,
        cursor.line() + 1,
        strings.column_label,
        cursor.line_offset() + 1
    )
}

#[derive(Clone)]
struct DocumentContext {
    buffer: gtk4::TextBuffer,
    allow_unbounded_insert: Rc<Cell<bool>>,
    is_loading_document: Rc<Cell<bool>>,
    is_dirty: Rc<Cell<bool>>,
    title: adw::WindowTitle,
    subtitle_state: Rc<RefCell<SubtitleState>>,
    current_file_path: Rc<RefCell<Option<PathBuf>>>,
    current_lang: Rc<RefCell<Language>>,
}

fn load_path_into_editor(
    ctx: &DocumentContext,
    path: &Path,
    parent: Option<&gtk4::Window>,
) {
    let lang = *ctx.current_lang.borrow();
    let strings = get_strings(lang);
    match crate::document::load_document(path) {
        Ok(content) => {
            ctx.is_loading_document.set(true);
            ctx.allow_unbounded_insert.set(true);
            ctx.buffer.set_text(&content);
            ctx.allow_unbounded_insert.set(false);
            ctx.is_loading_document.set(false);
            ctx.is_dirty.set(false);
            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                let state = SubtitleState::Opened(name.to_string());
                apply_subtitle(&ctx.title, &state, lang, false);
                *ctx.subtitle_state.borrow_mut() = state;
            }
            *ctx.current_file_path.borrow_mut() = Some(path.to_path_buf());
        }
        Err(err) => {
            show_error_dialog(parent, strings.open_error_title, &err);
        }
    }
}

pub fn open_window_with_file(app: &adw::Application, path: &Path) {
    let (window, doc_ctx) = build_window_internal(app);
    window.present();
    load_path_into_editor(&doc_ctx, path, Some(window.upcast_ref()));
}

pub fn build_window(app: &adw::Application) -> adw::ApplicationWindow {
    build_window_internal(app).0
}

fn build_window_internal(app: &adw::Application) -> (adw::ApplicationWindow, DocumentContext) {
    let current_lang = Rc::new(RefCell::new(Language::Turkish));
    let current_file_path: Rc<RefCell<Option<PathBuf>>> = Rc::new(RefCell::new(None));
    let subtitle_state = Rc::new(RefCell::new(SubtitleState::Default));
    let allow_unbounded_insert = Rc::new(Cell::new(false));
    let is_loading_document = Rc::new(Cell::new(false));
    let is_dirty = Rc::new(Cell::new(false));

    let current_paper_format = Rc::new(RefCell::new(crate::paper_format::PaperFormat::A4));
    let current_font_size = Rc::new(Cell::new(11u8));

    let sound_manager = Rc::new(crate::sound_manager::SoundManager::new());

    // Daktilo Animasyon Widget'ı
    let (tw_widget, tw_state) = crate::typewriter_view::create_typewriter_widget();

    let overlay = gtk4::Overlay::new();

    let text_view = crate::editor::create_editor(
        sound_manager.clone(),
        tw_state.clone(),
        current_paper_format.clone(),
        allow_unbounded_insert.clone(),
    );
    let clamp = adw::Clamp::new();
    clamp.set_maximum_size(current_paper_format.borrow().width_pixels());
    clamp.set_tightening_threshold(current_paper_format.borrow().width_pixels());
    clamp.set_child(Some(&text_view));
    clamp.set_vexpand(true);
    clamp.set_margin_top(28);
    clamp.set_margin_bottom(28);
    clamp.set_margin_start(24);
    clamp.set_margin_end(24);
    clamp.add_css_class("typewriter-sheet-container");

    let scrolled = gtk4::ScrolledWindow::new();
    scrolled.add_css_class("typewriter-desk-area");
    scrolled.set_child(Some(&clamp));
    scrolled.set_vexpand(true);

    let glow = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    glow.add_css_class("glow-overlay");
    glow.set_can_target(false);
    glow.set_focusable(false);

    overlay.set_child(Some(&scrolled));
    overlay.add_overlay(&glow);

    let status_bar = gtk4::Label::new(Some("Kelimeler: 0 | Karakterler: 0 | Satır: 1 | Sütun: 1"));
    status_bar.add_css_class("status-bar");
    status_bar.set_halign(gtk4::Align::Center);

    let header = adw::HeaderBar::new();
    header.add_css_class("flat");

    let strings = get_strings(*current_lang.borrow());
    let title = adw::WindowTitle::new(strings.app_title, strings.subtitle_default);
    header.set_title_widget(Some(&title));

    let buffer = text_view.buffer();
    let status_clone = status_bar.clone();
    let lang_for_stats = current_lang.clone();
    let is_loading_for_dirty = is_loading_document.clone();
    let is_dirty_for_buf = is_dirty.clone();
    let title_for_dirty = title.clone();
    let subtitle_for_dirty = subtitle_state.clone();
    buffer.connect_changed(move |buf| {
        let lang = *lang_for_stats.borrow();
        status_clone.set_label(&status_text(buf, lang));
        if !is_loading_for_dirty.get() && !is_dirty_for_buf.get() {
            is_dirty_for_buf.set(true);
            apply_subtitle(&title_for_dirty, &subtitle_for_dirty.borrow(), lang, true);
        }
    });
    let status_cursor = status_bar.clone();
    let lang_for_cursor = current_lang.clone();
    buffer.connect_mark_set(move |buf, _, mark| {
        if mark.name().as_deref() == Some("insert") {
            status_cursor.set_label(&status_text(buf, *lang_for_cursor.borrow()));
        }
    });

    // Ana dikey düzen
    let main_box = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    main_box.append(&overlay);
    main_box.append(&tw_widget); // Alttaki daktilo animasyon mekanizması
    main_box.append(&status_bar);

    // 1. Belge Aç Butonu
    let open_btn = gtk4::Button::from_icon_name("document-open-symbolic");
    open_btn.set_tooltip_text(Some(strings.open_tooltip));
    header.pack_start(&open_btn);

    // 2. Doğrudan Kaydet Butonu (Mevcut dosyaya veya yeni dosyaya kaydeder)
    let save_btn = gtk4::Button::from_icon_name("document-save-symbolic");
    save_btn.set_tooltip_text(Some(strings.save_tooltip));
    header.pack_start(&save_btn);

    // 3. Farklı Kaydet Butonu
    let save_as_btn = gtk4::Button::from_icon_name("document-save-as-symbolic");
    save_as_btn.set_tooltip_text(Some(strings.save_as_tooltip));
    header.pack_start(&save_as_btn);

    // Ortak Dosya Kaydetme Fonksiyonu
    let do_save_as = {
        let text_view = text_view.clone();
        let title = title.clone();
        let subtitle_state = subtitle_state.clone();
        let current_file_path = current_file_path.clone();
        let current_lang = current_lang.clone();
        let is_dirty = is_dirty.clone();

        Rc::new(move |parent_win: Option<&gtk4::Window>| {
            let dialog = gtk4::FileDialog::new();
            let lang = *current_lang.borrow();
            let strings = get_strings(lang);
            dialog.set_title(strings.save_dialog_title);
            let filters = build_file_filters(lang);
            dialog.set_filters(Some(&filters));

            let initial_name = current_file_path
                .borrow()
                .as_ref()
                .and_then(|p| p.file_name())
                .and_then(|n| n.to_str())
                .map(|s| s.to_string())
                .unwrap_or_else(|| "daktilo_yazisi.docx".to_string());

            dialog.set_initial_name(Some(&initial_name));

            let buffer = text_view.buffer();
            let title_clone = title.clone();
            let subtitle_state_clone = subtitle_state.clone();
            let current_file_path = current_file_path.clone();
            let current_lang = current_lang.clone();
            let is_dirty_clone = is_dirty.clone();
            let parent_owned = parent_win.cloned();

            dialog.save(parent_win, None::<&gtk4::gio::Cancellable>, move |res| {
                if let Ok(file) = res {
                    if let Some(path) = file.path() {
                        let text = buffer.text(&buffer.start_iter(), &buffer.end_iter(), false);
                        let lang = *current_lang.borrow();
                        let strings = get_strings(lang);
                        match crate::document::save_document(&path, text.as_str()) {
                            Ok(()) => {
                                is_dirty_clone.set(false);
                                if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                                    let state = SubtitleState::Saved(name.to_string());
                                    apply_subtitle(&title_clone, &state, lang, false);
                                    *subtitle_state_clone.borrow_mut() = state;
                                }
                                *current_file_path.borrow_mut() = Some(path);
                            }
                            Err(err) => {
                                show_error_dialog(
                                    parent_owned.as_ref(),
                                    strings.save_error_title,
                                    &err,
                                );
                            }
                        }
                    }
                }
            });
        })
    };

    let do_direct_save = {
        let text_view = text_view.clone();
        let title = title.clone();
        let subtitle_state = subtitle_state.clone();
        let current_file_path = current_file_path.clone();
        let current_lang = current_lang.clone();
        let do_save_as_clone = do_save_as.clone();
        let is_dirty = is_dirty.clone();

        Rc::new(move |parent_win: Option<&gtk4::Window>| {
            let path_opt = current_file_path.borrow().clone();
            if let Some(path) = path_opt {
                // Mevcut açılmış dosyaya doğrudan kaydet!
                let buffer = text_view.buffer();
                let text = buffer.text(&buffer.start_iter(), &buffer.end_iter(), false);
                let lang = *current_lang.borrow();
                let strings = get_strings(lang);
                match crate::document::save_document(&path, text.as_str()) {
                    Ok(()) => {
                        is_dirty.set(false);
                        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                            let state = SubtitleState::Saved(name.to_string());
                            apply_subtitle(&title, &state, lang, false);
                            *subtitle_state.borrow_mut() = state;
                        }
                    }
                    Err(err) => {
                        show_error_dialog(parent_win, strings.save_error_title, &err);
                    }
                }
            } else {
                // Dosya henüz belirlenmemişse Farklı Kaydet aç
                do_save_as_clone(parent_win);
            }
        })
    };

    let doc_ctx = DocumentContext {
        buffer: text_view.buffer(),
        allow_unbounded_insert: allow_unbounded_insert.clone(),
        is_loading_document: is_loading_document.clone(),
        is_dirty: is_dirty.clone(),
        title: title.clone(),
        subtitle_state: subtitle_state.clone(),
        current_file_path: current_file_path.clone(),
        current_lang: current_lang.clone(),
    };

    // Aç Olayı
    let doc_ctx_open = doc_ctx.clone();
    open_btn.connect_clicked(move |btn| {
        let dialog = gtk4::FileDialog::new();
        let lang = *doc_ctx_open.current_lang.borrow();
        let strings = get_strings(lang);
        dialog.set_title(strings.open_dialog_title);
        let filters = build_file_filters(lang);
        dialog.set_filters(Some(&filters));
        let parent = btn.root().and_downcast::<gtk4::Window>();
        let doc_ctx_cb = doc_ctx_open.clone();
        let parent_owned = parent.clone();

        dialog.open(parent.as_ref(), None::<&gtk4::gio::Cancellable>, move |res| {
            if let Ok(file) = res {
                if let Some(path) = file.path() {
                    load_path_into_editor(&doc_ctx_cb, &path, parent_owned.as_ref());
                }
            }
        });
    });

    // Kaydet Olayı
    let do_save_click = do_direct_save.clone();
    save_btn.connect_clicked(move |btn| {
        let parent = btn.root().and_downcast::<gtk4::Window>();
        do_save_click(parent.as_ref());
    });

    // Farklı Kaydet Olayı
    let do_save_as_click = do_save_as.clone();
    save_as_btn.connect_clicked(move |btn| {
        let parent = btn.root().and_downcast::<gtk4::Window>();
        do_save_as_click(parent.as_ref());
    });

    // Atmosfer Seçici
    let string_list = build_atmosphere_model(*current_lang.borrow());
    let dropdown = gtk4::DropDown::new(Some(string_list), gtk4::Expression::NONE);
    dropdown.set_selected(0);
    dropdown.add_css_class("atmosphere-selector");
    let is_updating_dropdown = Rc::new(Cell::new(false));

    let sm_clone = sound_manager.clone();
    let is_updating_dd_notify = is_updating_dropdown.clone();
    dropdown.connect_selected_notify(move |dd| {
        if is_updating_dd_notify.get() {
            return;
        }
        let idx = dd.selected() as usize;
        if let Some(&atm) = crate::atmosphere::Atmosphere::all().get(idx) {
            sm_clone.set_atmosphere(atm);
            if let Some(win) = dd.root().and_downcast::<adw::ApplicationWindow>() {
                for a in crate::atmosphere::Atmosphere::all() {
                    win.remove_css_class(a.css_class());
                }
                win.add_css_class(atm.css_class());
            }
        }
    });
    header.pack_end(&dropdown);

    // Tam Ekran Butonu
    let fullscreen_btn = gtk4::Button::from_icon_name("view-fullscreen-symbolic");
    fullscreen_btn.set_tooltip_text(Some(strings.fullscreen_tooltip));
    header.pack_end(&fullscreen_btn);

    // --- AYARLAR BUTONU (AdwPreferencesWindow) ---
    let settings_btn = gtk4::Button::from_icon_name("open-menu-symbolic");
    settings_btn.set_tooltip_text(Some(strings.settings_tooltip));
    header.pack_end(&settings_btn);

    let tw_widget_ref = tw_widget.clone();
    let tw_state_ref = tw_state.clone();
    let sm_ref = sound_manager.clone();
    let pf_ref = current_paper_format.clone();
    let font_size_ref = current_font_size.clone();
    let lang_ref = current_lang.clone();
    let clamp_ref = clamp.clone();
    let tv_ref = text_view.clone();
    let title_ref = title.clone();
    let subtitle_ref = subtitle_state.clone();
    let open_btn_ref = open_btn.clone();
    let save_btn_ref = save_btn.clone();
    let save_as_ref = save_as_btn.clone();
    let fs_ref = fullscreen_btn.clone();
    let settings_btn_ref = settings_btn.clone();
    let status_lbl_ref = status_bar.clone();
    let dropdown_ref = dropdown.clone();
    let is_updating_dd_ref = is_updating_dropdown.clone();
    let is_dirty_for_settings = is_dirty.clone();

    settings_btn.connect_clicked(move |btn| {
        let parent_win = btn.root().and_downcast::<adw::ApplicationWindow>();
        let current_language = *lang_ref.borrow();
        let s = get_strings(current_language);

        let prefs = adw::PreferencesWindow::builder()
            .modal(true)
            .title(s.settings_tooltip)
            .default_width(520)
            .default_height(500)
            .build();

        if let Some(win) = &parent_win {
            prefs.set_transient_for(Some(win));
        }

        let page = adw::PreferencesPage::new();
        let group = adw::PreferencesGroup::new();
        group.set_title(if current_language == Language::Turkish {
            "Görünüm ve Tercihler"
        } else {
            "Appearance & Preferences"
        });

        // 1. Daktilo Animasyonu
        let anim_row = adw::SwitchRow::new();
        anim_row.set_title(s.animation_switch);
        anim_row.set_subtitle(if current_language == Language::Turkish {
            "Alttaki mekanik daktilo çekiç animasyonu"
        } else {
            "Mechanical typewriter animation at the bottom"
        });
        anim_row.set_active(tw_widget_ref.is_visible());
        let tw_for_sw = tw_widget_ref.clone();
        anim_row.connect_active_notify(move |sw| {
            tw_for_sw.set_visible(sw.is_active());
        });
        group.add(&anim_row);

        // 2. Daktilo Sesleri
        let sound_row = adw::SwitchRow::new();
        sound_row.set_title(s.sound_switch);
        sound_row.set_subtitle(if current_language == Language::Turkish {
            "Mekanik tuş vuruşu ve satır sonu zili"
        } else {
            "Mechanical keystrokes and end-of-line bell"
        });
        sound_row.set_active(sm_ref.is_typing_enabled());
        let sm_for_sw = sm_ref.clone();
        sound_row.connect_active_notify(move |sw| {
            sm_for_sw.set_typing_enabled(sw.is_active());
        });
        group.add(&sound_row);

        // 2b. Atmosfer Ses Seviyesi
        let vol_row = adw::ActionRow::new();
        vol_row.set_title(s.ambient_volume_label);
        vol_row.set_subtitle(s.ambient_volume_subtitle);
        let vol_scale = gtk4::Scale::with_range(gtk4::Orientation::Horizontal, 0.0, 1.0, 0.05);
        vol_scale.set_value(sm_ref.ambient_volume() as f64);
        vol_scale.set_draw_value(false);
        vol_scale.set_width_request(150);
        vol_scale.set_valign(gtk4::Align::Center);
        let sm_for_vol = sm_ref.clone();
        vol_scale.connect_value_changed(move |sc| {
            sm_for_vol.set_ambient_volume(sc.value() as f32);
        });
        vol_row.add_suffix(&vol_scale);
        group.add(&vol_row);

        // 3. Kağıt Formatı (A4 / Roman)
        let format_row = adw::ComboRow::new();
        format_row.set_title(s.paper_format_label);
        format_row.set_subtitle(if current_language == Language::Turkish {
            "Sayfa kenar boşlukları ve satır uzunluğu"
        } else {
            "Page margins and line length"
        });
        let format_items = [s.format_a4, s.format_a5, s.format_novel];
        let format_model = gtk4::StringList::new(format_items.as_slice());
        format_row.set_model(Some(&format_model));
        let cur_fmt = *pf_ref.borrow();
        format_row.set_selected(match cur_fmt {
            crate::paper_format::PaperFormat::A4 => 0,
            crate::paper_format::PaperFormat::A5 => 1,
            crate::paper_format::PaperFormat::Novel => 2,
        });
        let is_updating_format_model = Rc::new(Cell::new(false));

        let pf_inner = pf_ref.clone();
        let tw_state_inner = tw_state_ref.clone();
        let tw_widget_inner = tw_widget_ref.clone();
        let clamp_inner = clamp_ref.clone();
        let tv_inner = tv_ref.clone();
        let is_updating_fmt_notify = is_updating_format_model.clone();
        format_row.connect_selected_notify(move |cr| {
            if is_updating_fmt_notify.get() {
                return;
            }
            let new_fmt = match cr.selected() {
                1 => crate::paper_format::PaperFormat::A5,
                2 => crate::paper_format::PaperFormat::Novel,
                _ => crate::paper_format::PaperFormat::A4,
            };
            *pf_inner.borrow_mut() = new_fmt;
            tw_state_inner.borrow_mut().paper_format = new_fmt;
            tw_widget_inner.queue_draw();
            clamp_inner.set_maximum_size(new_fmt.width_pixels());
            clamp_inner.set_tightening_threshold(new_fmt.width_pixels());
            tv_inner.set_width_request(new_fmt.width_pixels());
            let side_margin = if new_fmt == crate::paper_format::PaperFormat::A5 {
                42
            } else {
                55
            };
            tv_inner.set_left_margin(side_margin);
            tv_inner.set_right_margin(side_margin);
        });
        group.add(&format_row);

        let font_row = adw::ComboRow::new();
        font_row.set_title(s.font_size_label);
        let font_sizes = ["10 pt", "11 pt", "12 pt", "14 pt", "16 pt"];
        let font_model = gtk4::StringList::new(font_sizes.as_slice());
        font_row.set_model(Some(&font_model));
        font_row.set_selected(
            [10u8, 11, 12, 14, 16]
                .iter()
                .position(|size| *size == font_size_ref.get())
                .unwrap_or(1) as u32,
        );
        let tv_for_font = tv_ref.clone();
        let current_font_size_for_row = font_size_ref.clone();
        font_row.connect_selected_notify(move |row| {
            let size = [10, 11, 12, 14, 16]
                .get(row.selected() as usize)
                .copied()
                .unwrap_or(11);
            current_font_size_for_row.set(size);
            for old_size in [10, 11, 12, 14, 16] {
                tv_for_font.remove_css_class(&format!("font-size-{old_size}"));
            }
            tv_for_font.add_css_class(&format!("font-size-{size}"));
        });
        group.add(&font_row);

        // 4. Dil (Türkçe / English)
        let lang_row = adw::ComboRow::new();
        lang_row.set_title(s.language_label);
        let lang_items = ["Türkçe", "English"];
        let lang_model = gtk4::StringList::new(lang_items.as_slice());
        lang_row.set_model(Some(&lang_model));
        lang_row.set_selected(if current_language == Language::English { 1 } else { 0 });

        let lang_inner = lang_ref.clone();
        let title_inner = title_ref.clone();
        let subtitle_inner = subtitle_ref.clone();
        let open_inner = open_btn_ref.clone();
        let save_inner = save_btn_ref.clone();
        let save_as_inner = save_as_ref.clone();
        let fs_inner = fs_ref.clone();
        let settings_inner = settings_btn_ref.clone();
        let status_inner = status_lbl_ref.clone();
        let tv_for_stats = tv_ref.clone();
        let dd_inner = dropdown_ref.clone();
        let is_updating_dd_lang = is_updating_dd_ref.clone();
        let prefs_inner = prefs.clone();
        let group_inner = group.clone();
        let anim_row_inner = anim_row.clone();
        let sound_row_inner = sound_row.clone();
        let format_row_inner = format_row.clone();
        let font_row_inner = font_row.clone();
        let vol_row_inner = vol_row.clone();
        let is_updating_fmt_lang = is_updating_format_model.clone();
        let is_dirty_lang = is_dirty_for_settings.clone();

        lang_row.connect_selected_notify(move |cr| {
            let new_l = if cr.selected() == 1 {
                Language::English
            } else {
                Language::Turkish
            };
            *lang_inner.borrow_mut() = new_l;
            let ns = get_strings(new_l);

            title_inner.set_title(ns.app_title);
            apply_subtitle(&title_inner, &subtitle_inner.borrow(), new_l, is_dirty_lang.get());
            open_inner.set_tooltip_text(Some(ns.open_tooltip));
            save_inner.set_tooltip_text(Some(ns.save_tooltip));
            save_as_inner.set_tooltip_text(Some(ns.save_as_tooltip));
            fs_inner.set_tooltip_text(Some(ns.fullscreen_tooltip));
            settings_inner.set_tooltip_text(Some(ns.settings_tooltip));
            prefs_inner.set_title(Some(ns.settings_tooltip));
            vol_row_inner.set_title(ns.ambient_volume_label);
            vol_row_inner.set_subtitle(ns.ambient_volume_subtitle);

            group_inner.set_title(if new_l == Language::Turkish {
                "Görünüm ve Tercihler"
            } else {
                "Appearance & Preferences"
            });
            anim_row_inner.set_title(ns.animation_switch);
            anim_row_inner.set_subtitle(if new_l == Language::Turkish {
                "Alttaki mekanik daktilo çekiç animasyonu"
            } else {
                "Mechanical typewriter animation at the bottom"
            });
            sound_row_inner.set_title(ns.sound_switch);
            sound_row_inner.set_subtitle(if new_l == Language::Turkish {
                "Mekanik tuş vuruşu ve satır sonu zili"
            } else {
                "Mechanical keystrokes and end-of-line bell"
            });
            format_row_inner.set_title(ns.paper_format_label);
            format_row_inner.set_subtitle(if new_l == Language::Turkish {
                "Sayfa kenar boşlukları ve satır uzunluğu"
            } else {
                "Page margins and line length"
            });
            font_row_inner.set_title(ns.font_size_label);
            let selected_fmt = format_row_inner.selected();
            let new_fmt_items = [ns.format_a4, ns.format_a5, ns.format_novel];
            let new_fmt_model = gtk4::StringList::new(new_fmt_items.as_slice());
            is_updating_fmt_lang.set(true);
            format_row_inner.set_model(Some(&new_fmt_model));
            format_row_inner.set_selected(selected_fmt);
            is_updating_fmt_lang.set(false);
            cr.set_title(ns.language_label);

            let selected_atm = dd_inner.selected();
            let new_atm_model = build_atmosphere_model(new_l);
            is_updating_dd_lang.set(true);
            dd_inner.set_model(Some(&new_atm_model));
            dd_inner.set_selected(selected_atm);
            is_updating_dd_lang.set(false);

            let buf = tv_for_stats.buffer();
            status_inner.set_label(&status_text(&buf, new_l));
        });
        group.add(&lang_row);

        page.add(&group);
        prefs.add(&page);
        prefs.present();
    });

    // ToolbarView
    let toolbar_view = adw::ToolbarView::new();
    toolbar_view.add_top_bar(&header);
    toolbar_view.set_content(Some(&main_box));

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Typwriter")
        .default_width(920)
        .default_height(740)
        .content(&toolbar_view)
        .build();

    window.add_css_class("typewriter-window");
    window.add_css_class("atmosphere-silent");

    // Tam ekran toggle
    fullscreen_btn.connect_clicked(move |btn| {
        if let Some(win) = btn.root().and_downcast::<adw::ApplicationWindow>() {
            win.set_fullscreened(!win.is_fullscreen());
        }
    });

    // Klavye kısayolları (F11: Tam Ekran, Ctrl+S: Kaydet, Ctrl+Shift+S: Farklı Kaydet, Ctrl+O: Aç)
    let key_controller = gtk4::EventControllerKey::new();
    key_controller.set_propagation_phase(gtk4::PropagationPhase::Capture);
    let do_save_shortcut = do_direct_save.clone();
    let do_save_as_shortcut = do_save_as.clone();
    let open_btn_shortcut = open_btn.clone();

    key_controller.connect_key_pressed(move |ctrl, keyval, _, state| {
        let parent_win = ctrl.widget().and_downcast::<adw::ApplicationWindow>();
        let win_ref = parent_win.as_ref().map(|w| w.upcast_ref::<gtk4::Window>());
        let has_other_mods = state.intersects(
            gtk4::gdk::ModifierType::ALT_MASK
                | gtk4::gdk::ModifierType::SUPER_MASK
                | gtk4::gdk::ModifierType::META_MASK,
        );

        if keyval == gtk4::gdk::Key::F11 && !has_other_mods && !state.contains(gtk4::gdk::ModifierType::CONTROL_MASK) {
            if let Some(win) = &parent_win {
                win.set_fullscreened(!win.is_fullscreen());
            }
            return gtk4::glib::Propagation::Stop;
        }

        let is_ctrl = state.contains(gtk4::gdk::ModifierType::CONTROL_MASK);
        let is_shift = state.contains(gtk4::gdk::ModifierType::SHIFT_MASK);

        if is_ctrl && !has_other_mods {
            if keyval == gtk4::gdk::Key::s || keyval == gtk4::gdk::Key::S {
                if is_shift {
                    do_save_as_shortcut(win_ref);
                } else {
                    do_save_shortcut(win_ref);
                }
                return gtk4::glib::Propagation::Stop;
            } else if keyval == gtk4::gdk::Key::o || keyval == gtk4::gdk::Key::O {
                open_btn_shortcut.emit_clicked();
                return gtk4::glib::Propagation::Stop;
            }
        }

        gtk4::glib::Propagation::Proceed
    });
    window.add_controller(key_controller);

    // Kapatmadan önce kaydedilmemiş değişiklik uyarısı
    let is_dirty_close = is_dirty.clone();
    let lang_close = current_lang.clone();
    let do_save_close = do_direct_save.clone();
    let current_file_close = current_file_path.clone();
    window.connect_close_request(move |win| {
        if !is_dirty_close.get() {
            return gtk4::glib::Propagation::Proceed;
        }
        let s = get_strings(*lang_close.borrow());
        let dialog = gtk4::AlertDialog::builder()
            .modal(true)
            .message(s.unsaved_title)
            .detail(s.unsaved_detail)
            .buttons([s.btn_cancel, s.btn_discard, s.btn_save])
            .cancel_button(0)
            .default_button(2)
            .build();

        let win_clone = win.clone();
        let is_dirty_cb = is_dirty_close.clone();
        let do_save_cb = do_save_close.clone();
        let has_path = current_file_close.borrow().is_some();

        dialog.choose(
            Some(win),
            None::<&gtk4::gio::Cancellable>,
            move |res| match res {
                Ok(1) => {
                    is_dirty_cb.set(false);
                    win_clone.close();
                }
                Ok(2) => {
                    do_save_cb(Some(win_clone.upcast_ref()));
                    if has_path && !is_dirty_cb.get() {
                        win_clone.close();
                    }
                }
                _ => {}
            },
        );
        gtk4::glib::Propagation::Stop
    });

    text_view.grab_focus();

    (window, doc_ctx)
}
