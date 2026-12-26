use adw::prelude::*;
use gtk4::glib;
use gtk4::prelude::*;
use libadwaita as adw;
use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

static RECOVERY_SEQUENCE: AtomicU64 = AtomicU64::new(1);

use crate::atmosphere::Atmosphere;
use crate::config::{clear_recovery_file, load_recovery_file, write_recovery_file, AppConfig};
use crate::i18n::{get_strings, Language};
use crate::paper_format::PaperFormat;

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
        SubtitleState::Default => {
            title.set_subtitle(&format!("{}{}", prefix, strings.subtitle_default))
        }
        SubtitleState::Opened(name) => {
            title.set_subtitle(&format!("{}{}: {}", prefix, strings.opened_prefix, name))
        }
        SubtitleState::Saved(name) => {
            title.set_subtitle(&format!("{}{}: {}", prefix, strings.saved_prefix, name))
        }
    }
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
    let labels: Vec<String> = Atmosphere::all()
        .iter()
        .map(|a| format!("{} {}", a.icon(), a.label_for(lang)))
        .collect();
    gtk4::StringList::new(&labels.iter().map(|s| s.as_str()).collect::<Vec<_>>())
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

fn status_text(buffer: &gtk4::TextBuffer, lang: Language, format: PaperFormat) -> String {
    let strings = get_strings(lang);
    let (words, chars) = crate::editor::get_stats(buffer);
    let cursor = buffer.iter_at_mark(&buffer.get_insert());
    let lines_per_page = format.page_line_capacity().max(1);
    let cur_line = cursor.line().max(0) as usize;
    let total_lines = buffer.line_count().max(1) as usize;
    let cur_page = cur_line / lines_per_page + 1;
    let total_pages = (total_lines - 1) / lines_per_page + 1;
    let line_in_page = (cur_line % lines_per_page) + 1;

    format!(
        "{}: {}/{} | {}: {}/{} | {}: {} | {}: {} | {}: {}",
        strings.page_label,
        cur_page,
        total_pages,
        strings.line_label,
        line_in_page,
        lines_per_page,
        strings.column_label,
        cursor.line_offset() + 1,
        strings.words_label,
        words,
        strings.chars_label,
        chars
    )
}

fn apply_paper_format_to_widgets(
    fmt: PaperFormat,
    clamp: &adw::Clamp,
    text_view: &gtk4::TextView,
    tw_state: &Rc<RefCell<crate::typewriter_view::TypewriterState>>,
    tw_widget: &gtk4::DrawingArea,
) {
    tw_state.borrow_mut().paper_format = fmt;
    tw_widget.queue_draw();
    clamp.set_maximum_size(fmt.width_pixels());
    clamp.set_tightening_threshold(fmt.width_pixels());
    text_view.set_size_request(fmt.width_pixels(), fmt.min_height_pixels());
    let side_margin = fmt.side_margin_pixels();
    text_view.set_left_margin(side_margin);
    text_view.set_right_margin(side_margin);
}

fn apply_font_size_css(text_view: &gtk4::TextView, size: u8) {
    for old_size in [10u8, 11, 12, 14, 16] {
        text_view.remove_css_class(&format!("font-size-{old_size}"));
    }
    text_view.add_css_class(&format!("font-size-{size}"));
}

fn find_in_buffer(text_view: &gtk4::TextView, query: &str, forward: bool) {
    if query.is_empty() {
        return;
    }
    let buf = text_view.buffer();
    let flags = gtk4::TextSearchFlags::CASE_INSENSITIVE;
    let insert_iter = buf.iter_at_mark(&buf.get_insert());

    let found = if forward {
        let mut start_from = insert_iter;
        if let Some((_, sel_end)) = buf.selection_bounds() {
            start_from = sel_end;
        }
        start_from
            .forward_search(query, flags, None)
            .or_else(|| buf.start_iter().forward_search(query, flags, None))
    } else {
        let mut start_from = insert_iter;
        if let Some((sel_start, _)) = buf.selection_bounds() {
            start_from = sel_start;
        }
        start_from
            .backward_search(query, flags, None)
            .or_else(|| buf.end_iter().backward_search(query, flags, None))
    };

    if let Some((match_start, match_end)) = found {
        buf.select_range(&match_start, &match_end);
        let mut scroll_iter = match_start;
        text_view.scroll_to_iter(&mut scroll_iter, 0.2, false, 0.0, 0.0);
    }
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
    recovery_id: Rc<String>,
}

fn load_path_into_editor(ctx: &DocumentContext, path: &Path, parent: Option<&gtk4::Window>) {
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
            clear_recovery_file(&ctx.recovery_id);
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

fn clear_editor_document(ctx: &DocumentContext) {
    let lang = *ctx.current_lang.borrow();
    ctx.is_loading_document.set(true);
    ctx.allow_unbounded_insert.set(true);
    ctx.buffer.set_text("");
    ctx.allow_unbounded_insert.set(false);
    ctx.is_loading_document.set(false);
    ctx.is_dirty.set(false);
    clear_recovery_file(&ctx.recovery_id);
    let state = SubtitleState::Default;
    apply_subtitle(&ctx.title, &state, lang, false);
    *ctx.subtitle_state.borrow_mut() = state;
    *ctx.current_file_path.borrow_mut() = None;
}

type SaveCallback = Rc<dyn Fn(Option<&gtk4::Window>, Option<Rc<dyn Fn()>>)>;

fn confirm_unsaved_then(
    parent_win: Option<&gtk4::Window>,
    ctx: &DocumentContext,
    save_fn: SaveCallback,
    on_proceed: Rc<dyn Fn()>,
) {
    if !ctx.is_dirty.get() {
        on_proceed();
        return;
    }
    let s = get_strings(*ctx.current_lang.borrow());
    let dialog = gtk4::AlertDialog::builder()
        .modal(true)
        .message(s.unsaved_title)
        .detail(s.unsaved_detail)
        .buttons([s.btn_cancel, s.btn_discard, s.btn_save])
        .cancel_button(0)
        .default_button(2)
        .build();

    let is_dirty_cb = ctx.is_dirty.clone();
    let recovery_id = ctx.recovery_id.clone();
    let parent_owned = parent_win.cloned();
    dialog.choose(
        parent_win,
        None::<&gtk4::gio::Cancellable>,
        move |res| match res {
            Ok(1) => {
                is_dirty_cb.set(false);
                clear_recovery_file(&recovery_id);
                on_proceed();
            }
            Ok(2) => {
                save_fn(parent_owned.as_ref(), Some(on_proceed.clone()));
            }
            _ => {}
        },
    );
}

#[derive(Clone)]
struct UiLangRefs {
    current_lang: Rc<RefCell<Language>>,
    config: Rc<RefCell<AppConfig>>,
    paper_format: Rc<RefCell<PaperFormat>>,
    title: adw::WindowTitle,
    subtitle_state: Rc<RefCell<SubtitleState>>,
    is_dirty: Rc<Cell<bool>>,
    new_btn: gtk4::Button,
    open_btn: gtk4::Button,
    save_btn: gtk4::Button,
    save_as_btn: gtk4::Button,
    search_btn: gtk4::Button,
    search_entry: gtk4::SearchEntry,
    fullscreen_btn: gtk4::Button,
    settings_btn: gtk4::Button,
    lang_btn: gtk4::Button,
    focus_toggle_btn: gtk4::Button,
    is_focus_mode: Rc<Cell<bool>>,
    status_bar: gtk4::Label,
    buffer: gtk4::TextBuffer,
    dropdown: gtk4::DropDown,
    is_updating_dropdown: Rc<Cell<bool>>,
}

fn apply_language_everywhere(refs: &UiLangRefs, new_l: Language) {
    *refs.current_lang.borrow_mut() = new_l;
    {
        let mut cfg = refs.config.borrow_mut();
        cfg.language = new_l;
        cfg.save();
    }
    let ns = get_strings(new_l);

    refs.title.set_title(ns.app_title);
    apply_subtitle(
        &refs.title,
        &refs.subtitle_state.borrow(),
        new_l,
        refs.is_dirty.get(),
    );
    refs.new_btn.set_tooltip_text(Some(ns.new_tooltip));
    refs.open_btn.set_tooltip_text(Some(ns.open_tooltip));
    refs.save_btn.set_tooltip_text(Some(ns.save_tooltip));
    refs.save_as_btn.set_tooltip_text(Some(ns.save_as_tooltip));
    refs.search_btn.set_tooltip_text(Some(ns.search_tooltip));
    refs.search_entry
        .set_placeholder_text(Some(ns.search_placeholder));
    refs.fullscreen_btn
        .set_tooltip_text(Some(ns.fullscreen_tooltip));
    refs.settings_btn
        .set_tooltip_text(Some(ns.settings_tooltip));
    refs.lang_btn.set_label(if new_l == Language::Turkish {
        "TR"
    } else {
        "EN"
    });
    refs.lang_btn.set_tooltip_text(Some(ns.lang_toggle_tooltip));
    refs.focus_toggle_btn
        .set_label(if refs.is_focus_mode.get() {
            ns.pause_focus
        } else {
            ns.resume_focus
        });
    refs.focus_toggle_btn
        .set_tooltip_text(Some(ns.focus_toggle_tooltip));

    let selected_atm = refs.dropdown.selected();
    let new_atm_model = build_atmosphere_model(new_l);
    refs.is_updating_dropdown.set(true);
    refs.dropdown.set_model(Some(&new_atm_model));
    refs.dropdown.set_selected(selected_atm);
    refs.is_updating_dropdown.set(false);

    refs.status_bar.set_label(&status_text(
        &refs.buffer,
        new_l,
        *refs.paper_format.borrow(),
    ));
}

pub fn open_window_with_file(app: &adw::Application, path: &Path) {
    let (window, doc_ctx, _) = build_window_internal(app, false);
    window.present();
    load_path_into_editor(&doc_ctx, path, Some(window.upcast_ref()));
}

pub fn build_window(app: &adw::Application) -> adw::ApplicationWindow {
    build_window_internal(app, true).0
}

fn build_window_internal(
    app: &adw::Application,
    offer_recovery: bool,
) -> (
    adw::ApplicationWindow,
    DocumentContext,
    Rc<RefCell<AppConfig>>,
) {
    let loaded_cfg = AppConfig::load();
    let config = Rc::new(RefCell::new(loaded_cfg.clone()));

    let current_lang = Rc::new(RefCell::new(loaded_cfg.language));
    let current_file_path: Rc<RefCell<Option<PathBuf>>> = Rc::new(RefCell::new(None));
    let subtitle_state = Rc::new(RefCell::new(SubtitleState::Default));
    let allow_unbounded_insert = Rc::new(Cell::new(false));
    let is_loading_document = Rc::new(Cell::new(false));
    let is_dirty = Rc::new(Cell::new(false));
    let recovery_id = Rc::new(format!(
        "{}-{}",
        std::process::id(),
        RECOVERY_SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ));

    let current_paper_format = Rc::new(RefCell::new(loaded_cfg.paper_format));
    let current_font_size = Rc::new(Cell::new(loaded_cfg.font_size));
    let is_focus_mode = Rc::new(Cell::new(loaded_cfg.focus_mode));

    let sound_manager = Rc::new(crate::sound_manager::SoundManager::new());
    sound_manager.set_typing_enabled(loaded_cfg.typing_sounds_enabled);
    sound_manager.set_ambient_volume(loaded_cfg.ambient_volume);
    sound_manager.set_atmosphere(loaded_cfg.atmosphere);

    // Daktilo Animasyon Widget'ı
    let (tw_widget, tw_state) = crate::typewriter_view::create_typewriter_widget();
    tw_widget.set_visible(loaded_cfg.animation_enabled);

    let overlay = gtk4::Overlay::new();

    let text_view = crate::editor::create_editor(
        sound_manager.clone(),
        tw_state.clone(),
        current_paper_format.clone(),
        allow_unbounded_insert.clone(),
    );
    apply_font_size_css(&text_view, loaded_cfg.font_size);

    let clamp = adw::Clamp::new();
    clamp.set_child(Some(&text_view));
    clamp.set_vexpand(true);
    clamp.set_margin_top(28);
    clamp.set_margin_bottom(28);
    clamp.set_margin_start(24);
    clamp.set_margin_end(24);
    clamp.add_css_class("typewriter-sheet-container");

    apply_paper_format_to_widgets(
        loaded_cfg.paper_format,
        &clamp,
        &text_view,
        &tw_state,
        &tw_widget,
    );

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

    let strings = get_strings(*current_lang.borrow());
    let focus_toggle_btn = gtk4::Button::with_label(if is_focus_mode.get() {
        strings.pause_focus
    } else {
        strings.resume_focus
    });
    focus_toggle_btn.set_tooltip_text(Some(strings.focus_toggle_tooltip));
    focus_toggle_btn.add_css_class("focus-toggle-btn");
    focus_toggle_btn.set_halign(gtk4::Align::End);
    focus_toggle_btn.set_valign(gtk4::Align::Start);
    focus_toggle_btn.set_margin_top(12);
    focus_toggle_btn.set_margin_end(16);
    focus_toggle_btn.set_focusable(false);
    overlay.add_overlay(&focus_toggle_btn);

    let buffer = text_view.buffer();

    let status_bar = gtk4::Label::new(Some(&status_text(
        &buffer,
        *current_lang.borrow(),
        *current_paper_format.borrow(),
    )));
    status_bar.add_css_class("status-bar");
    status_bar.set_halign(gtk4::Align::Center);

    // Arama Çubuğu (Ctrl+F)
    let search_bar = gtk4::SearchBar::new();
    let search_box = gtk4::Box::new(gtk4::Orientation::Horizontal, 6);
    let search_entry = gtk4::SearchEntry::new();
    search_entry.set_placeholder_text(Some(strings.search_placeholder));
    search_entry.set_width_chars(28);
    let search_prev_btn = gtk4::Button::from_icon_name("go-up-symbolic");
    let search_next_btn = gtk4::Button::from_icon_name("go-down-symbolic");
    search_box.append(&search_entry);
    search_box.append(&search_prev_btn);
    search_box.append(&search_next_btn);
    search_bar.set_child(Some(&search_box));
    search_bar.connect_entry(&search_entry);
    search_bar.set_show_close_button(true);

    {
        let tv = text_view.clone();
        search_entry.connect_search_changed(move |entry| {
            find_in_buffer(&tv, &entry.text(), true);
        });
    }
    {
        let tv = text_view.clone();
        let entry = search_entry.clone();
        search_entry.connect_activate(move |_| {
            find_in_buffer(&tv, &entry.text(), true);
        });
    }
    {
        let tv = text_view.clone();
        let entry = search_entry.clone();
        search_next_btn.connect_clicked(move |_| {
            find_in_buffer(&tv, &entry.text(), true);
        });
    }
    {
        let tv = text_view.clone();
        let entry = search_entry.clone();
        search_prev_btn.connect_clicked(move |_| {
            find_in_buffer(&tv, &entry.text(), false);
        });
    }

    let header = adw::HeaderBar::new();
    header.add_css_class("flat");

    let title = adw::WindowTitle::new(strings.app_title, strings.subtitle_default);
    header.set_title_widget(Some(&title));

    let status_clone = status_bar.clone();
    let lang_for_stats = current_lang.clone();
    let pf_for_stats = current_paper_format.clone();
    let is_loading_for_dirty = is_loading_document.clone();
    let is_dirty_for_buf = is_dirty.clone();
    let title_for_dirty = title.clone();
    let subtitle_for_dirty = subtitle_state.clone();
    buffer.connect_changed(move |buf| {
        let lang = *lang_for_stats.borrow();
        status_clone.set_label(&status_text(buf, lang, *pf_for_stats.borrow()));
        if !is_loading_for_dirty.get() && !is_dirty_for_buf.get() {
            is_dirty_for_buf.set(true);
            apply_subtitle(&title_for_dirty, &subtitle_for_dirty.borrow(), lang, true);
        }
    });

    let status_cursor = status_bar.clone();
    let lang_for_cursor = current_lang.clone();
    let pf_for_cursor = current_paper_format.clone();
    buffer.connect_mark_set(move |buf, _, mark| {
        if mark.name().as_deref() == Some("insert") {
            status_cursor.set_label(&status_text(
                buf,
                *lang_for_cursor.borrow(),
                *pf_for_cursor.borrow(),
            ));
        }
    });

    // Ana dikey düzen
    let main_box = gtk4::Box::new(gtk4::Orientation::Vertical, 0);
    main_box.append(&search_bar);
    main_box.append(&overlay);
    main_box.append(&tw_widget); // Alttaki daktilo animasyon mekanizması
    main_box.append(&status_bar);

    // 0. Yeni Belge Butonu (Ctrl+N)
    let new_btn = gtk4::Button::from_icon_name("document-new-symbolic");
    new_btn.set_tooltip_text(Some(strings.new_tooltip));
    header.pack_start(&new_btn);

    // 1. Belge Aç Butonu (Ctrl+O)
    let open_btn = gtk4::Button::from_icon_name("document-open-symbolic");
    open_btn.set_tooltip_text(Some(strings.open_tooltip));
    header.pack_start(&open_btn);

    // 2. Doğrudan Kaydet Butonu (Ctrl+S)
    let save_btn = gtk4::Button::from_icon_name("document-save-symbolic");
    save_btn.set_tooltip_text(Some(strings.save_tooltip));
    header.pack_start(&save_btn);

    // 3. Farklı Kaydet Butonu (Ctrl+Shift+S)
    let save_as_btn = gtk4::Button::from_icon_name("document-save-as-symbolic");
    save_as_btn.set_tooltip_text(Some(strings.save_as_tooltip));
    header.pack_start(&save_as_btn);

    // 4. Arama Butonu (Ctrl+F)
    let search_btn = gtk4::Button::from_icon_name("system-search-symbolic");
    search_btn.set_tooltip_text(Some(strings.search_tooltip));
    header.pack_start(&search_btn);

    {
        let sb = search_bar.clone();
        let se = search_entry.clone();
        search_btn.connect_clicked(move |_| {
            let active = !sb.is_search_mode();
            sb.set_search_mode(active);
            if active {
                se.grab_focus();
            }
        });
    }

    // Ortak Dosya Kaydetme Fonksiyonu
    let do_save_as: SaveCallback = {
        let text_view = text_view.clone();
        let title = title.clone();
        let subtitle_state = subtitle_state.clone();
        let current_file_path = current_file_path.clone();
        let current_lang = current_lang.clone();
        let is_dirty = is_dirty.clone();
        let recovery_id = recovery_id.clone();

        Rc::new(
            move |parent_win: Option<&gtk4::Window>, after_save: Option<Rc<dyn Fn()>>| {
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
                let recovery_id_save = recovery_id.clone();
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
                                    clear_recovery_file(&recovery_id_save);
                                    if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                                        let state = SubtitleState::Saved(name.to_string());
                                        apply_subtitle(&title_clone, &state, lang, false);
                                        *subtitle_state_clone.borrow_mut() = state;
                                    }
                                    *current_file_path.borrow_mut() = Some(path);
                                    if let Some(cb) = &after_save {
                                        cb();
                                    }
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
            },
        )
    };

    let do_direct_save: SaveCallback = {
        let text_view = text_view.clone();
        let title = title.clone();
        let subtitle_state = subtitle_state.clone();
        let current_file_path = current_file_path.clone();
        let current_lang = current_lang.clone();
        let do_save_as_clone = do_save_as.clone();
        let is_dirty = is_dirty.clone();
        let recovery_id = recovery_id.clone();

        Rc::new(
            move |parent_win: Option<&gtk4::Window>, after_save: Option<Rc<dyn Fn()>>| {
                let path_opt = current_file_path.borrow().clone();
                if let Some(path) = path_opt {
                    let buffer = text_view.buffer();
                    let text = buffer.text(&buffer.start_iter(), &buffer.end_iter(), false);
                    let lang = *current_lang.borrow();
                    let strings = get_strings(lang);
                    match crate::document::save_document(&path, text.as_str()) {
                        Ok(()) => {
                            is_dirty.set(false);
                            clear_recovery_file(&recovery_id);
                            if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                                let state = SubtitleState::Saved(name.to_string());
                                apply_subtitle(&title, &state, lang, false);
                                *subtitle_state.borrow_mut() = state;
                            }
                            *current_file_path.borrow_mut() = Some(path);
                            if let Some(cb) = &after_save {
                                cb();
                            }
                        }
                        Err(err) => {
                            show_error_dialog(parent_win, strings.save_error_title, &err);
                        }
                    }
                } else {
                    do_save_as_clone(parent_win, after_save);
                }
            },
        )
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
        recovery_id: recovery_id.clone(),
    };

    // Yeni Belge Olayı
    {
        let ctx_new = doc_ctx.clone();
        let save_new = do_direct_save.clone();
        new_btn.connect_clicked(move |btn| {
            let parent = btn.root().and_downcast::<gtk4::Window>();
            let ctx_cb = ctx_new.clone();
            confirm_unsaved_then(
                parent.as_ref(),
                &ctx_new,
                save_new.clone(),
                Rc::new(move || clear_editor_document(&ctx_cb)),
            );
        });
    }

    // Aç Olayı (Kaydedilmemiş değişiklik korumalı)
    {
        let doc_ctx_open = doc_ctx.clone();
        let save_open = do_direct_save.clone();
        open_btn.connect_clicked(move |btn| {
            let parent = btn.root().and_downcast::<gtk4::Window>();
            let ctx_for_dialog = doc_ctx_open.clone();
            let parent_for_dialog = parent.clone();

            confirm_unsaved_then(
                parent.as_ref(),
                &doc_ctx_open,
                save_open.clone(),
                Rc::new(move || {
                    let dialog = gtk4::FileDialog::new();
                    let lang = *ctx_for_dialog.current_lang.borrow();
                    let strings = get_strings(lang);
                    dialog.set_title(strings.open_dialog_title);
                    let filters = build_file_filters(lang);
                    dialog.set_filters(Some(&filters));
                    let ctx_cb = ctx_for_dialog.clone();
                    let parent_owned = parent_for_dialog.clone();

                    dialog.open(
                        parent_for_dialog.as_ref(),
                        None::<&gtk4::gio::Cancellable>,
                        move |res| {
                            if let Ok(file) = res {
                                if let Some(path) = file.path() {
                                    load_path_into_editor(&ctx_cb, &path, parent_owned.as_ref());
                                }
                            }
                        },
                    );
                }),
            );
        });
    }

    // Kaydet Olayı
    {
        let do_save_click = do_direct_save.clone();
        save_btn.connect_clicked(move |btn| {
            let parent = btn.root().and_downcast::<gtk4::Window>();
            do_save_click(parent.as_ref(), None);
        });
    }

    // Farklı Kaydet Olayı
    {
        let do_save_as_click = do_save_as.clone();
        save_as_btn.connect_clicked(move |btn| {
            let parent = btn.root().and_downcast::<gtk4::Window>();
            do_save_as_click(parent.as_ref(), None);
        });
    }

    // Atmosfer Seçici
    let string_list = build_atmosphere_model(*current_lang.borrow());
    let dropdown = gtk4::DropDown::new(Some(string_list), gtk4::Expression::NONE);
    let init_atm_idx = Atmosphere::all()
        .iter()
        .position(|a| *a == loaded_cfg.atmosphere)
        .unwrap_or(0) as u32;
    dropdown.set_selected(init_atm_idx);
    dropdown.add_css_class("atmosphere-selector");
    let is_updating_dropdown = Rc::new(Cell::new(false));

    let sm_clone = sound_manager.clone();
    let is_updating_dd_notify = is_updating_dropdown.clone();
    let cfg_for_atm = config.clone();
    dropdown.connect_selected_notify(move |dd| {
        if is_updating_dd_notify.get() {
            return;
        }
        let idx = dd.selected() as usize;
        if let Some(&atm) = Atmosphere::all().get(idx) {
            sm_clone.set_atmosphere(atm);
            {
                let mut cfg = cfg_for_atm.borrow_mut();
                cfg.atmosphere = atm;
                cfg.save();
            }
            if let Some(win) = dd.root().and_downcast::<adw::ApplicationWindow>() {
                for a in Atmosphere::all() {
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

    // Ayarlar Butonu
    let settings_btn = gtk4::Button::from_icon_name("open-menu-symbolic");
    settings_btn.set_tooltip_text(Some(strings.settings_tooltip));
    header.pack_end(&settings_btn);

    // Hızlı Dil Değiştirme Tuşu (TR / EN)
    let lang_btn = gtk4::Button::with_label(if *current_lang.borrow() == Language::Turkish {
        "TR"
    } else {
        "EN"
    });
    lang_btn.set_tooltip_text(Some(strings.lang_toggle_tooltip));
    lang_btn.add_css_class("flat");
    header.pack_end(&lang_btn);

    let ui_lang_refs = UiLangRefs {
        current_lang: current_lang.clone(),
        config: config.clone(),
        paper_format: current_paper_format.clone(),
        title: title.clone(),
        subtitle_state: subtitle_state.clone(),
        is_dirty: is_dirty.clone(),
        new_btn: new_btn.clone(),
        open_btn: open_btn.clone(),
        save_btn: save_btn.clone(),
        save_as_btn: save_as_btn.clone(),
        search_btn: search_btn.clone(),
        search_entry: search_entry.clone(),
        fullscreen_btn: fullscreen_btn.clone(),
        settings_btn: settings_btn.clone(),
        lang_btn: lang_btn.clone(),
        focus_toggle_btn: focus_toggle_btn.clone(),
        is_focus_mode: is_focus_mode.clone(),
        status_bar: status_bar.clone(),
        buffer: text_view.buffer(),
        dropdown: dropdown.clone(),
        is_updating_dropdown: is_updating_dropdown.clone(),
    };

    {
        let refs_toggle = ui_lang_refs.clone();
        lang_btn.connect_clicked(move |_| {
            let next_lang = if *refs_toggle.current_lang.borrow() == Language::Turkish {
                Language::English
            } else {
                Language::Turkish
            };
            apply_language_everywhere(&refs_toggle, next_lang);
        });
    }

    let tw_widget_ref = tw_widget.clone();
    let tw_state_ref = tw_state.clone();
    let sm_ref = sound_manager.clone();
    let pf_ref = current_paper_format.clone();
    let font_size_ref = current_font_size.clone();
    let clamp_ref = clamp.clone();
    let tv_ref = text_view.clone();
    let cfg_ref = config.clone();
    let status_for_fmt = status_bar.clone();
    let ui_refs_settings = ui_lang_refs.clone();

    settings_btn.connect_clicked(move |btn| {
        let parent_win = btn.root().and_downcast::<adw::ApplicationWindow>();
        let current_language = *ui_refs_settings.current_lang.borrow();
        let s = get_strings(current_language);

        let prefs = adw::PreferencesWindow::builder()
            .modal(true)
            .title(s.settings_tooltip)
            .default_width(540)
            .default_height(520)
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
        {
            let tw_for_sw = tw_widget_ref.clone();
            let cfg_sw = cfg_ref.clone();
            anim_row.connect_active_notify(move |sw| {
                let active = sw.is_active();
                tw_for_sw.set_visible(active);
                let mut cfg = cfg_sw.borrow_mut();
                cfg.animation_enabled = active;
                cfg.save();
            });
        }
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
        {
            let sm_for_sw = sm_ref.clone();
            let cfg_sw = cfg_ref.clone();
            sound_row.connect_active_notify(move |sw| {
                let active = sw.is_active();
                sm_for_sw.set_typing_enabled(active);
                let mut cfg = cfg_sw.borrow_mut();
                cfg.typing_sounds_enabled = active;
                cfg.save();
            });
        }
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
        {
            let sm_for_vol = sm_ref.clone();
            let cfg_vol = cfg_ref.clone();
            vol_scale.connect_value_changed(move |sc| {
                let vol = sc.value() as f32;
                sm_for_vol.set_ambient_volume(vol);
                let mut cfg = cfg_vol.borrow_mut();
                cfg.ambient_volume = vol;
                cfg.save();
            });
        }
        vol_row.add_suffix(&vol_scale);
        group.add(&vol_row);

        // 3. Kağıt Formatı (A4 / A5 / Roman)
        let format_row = adw::ComboRow::new();
        format_row.set_title(s.paper_format_label);
        format_row.set_subtitle(if current_language == Language::Turkish {
            "Gerçek A4, A5 ve standart roman sayfa boyutları"
        } else {
            "Real A4, A5, and standard novel page dimensions"
        });
        let format_items = [s.format_a4, s.format_a5, s.format_novel];
        let format_model = gtk4::StringList::new(format_items.as_slice());
        format_row.set_model(Some(&format_model));
        let cur_fmt = *pf_ref.borrow();
        format_row.set_selected(match cur_fmt {
            PaperFormat::A4 => 0,
            PaperFormat::A5 => 1,
            PaperFormat::Novel => 2,
        });
        let is_updating_format_model = Rc::new(Cell::new(false));

        {
            let pf_inner = pf_ref.clone();
            let tw_state_inner = tw_state_ref.clone();
            let tw_widget_inner = tw_widget_ref.clone();
            let clamp_inner = clamp_ref.clone();
            let tv_inner = tv_ref.clone();
            let is_updating_fmt_notify = is_updating_format_model.clone();
            let cfg_fmt = cfg_ref.clone();
            let status_fmt = status_for_fmt.clone();
            let lang_fmt = ui_refs_settings.current_lang.clone();
            format_row.connect_selected_notify(move |cr| {
                if is_updating_fmt_notify.get() {
                    return;
                }
                let new_fmt = match cr.selected() {
                    1 => PaperFormat::A5,
                    2 => PaperFormat::Novel,
                    _ => PaperFormat::A4,
                };
                *pf_inner.borrow_mut() = new_fmt;
                {
                    let mut cfg = cfg_fmt.borrow_mut();
                    cfg.paper_format = new_fmt;
                    cfg.save();
                }
                apply_paper_format_to_widgets(
                    new_fmt,
                    &clamp_inner,
                    &tv_inner,
                    &tw_state_inner,
                    &tw_widget_inner,
                );
                status_fmt.set_label(&status_text(
                    &tv_inner.buffer(),
                    *lang_fmt.borrow(),
                    new_fmt,
                ));
            });
        }
        group.add(&format_row);

        // 4. Yazı Puntosu (11 pt varsayılan)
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
        {
            let tv_for_font = tv_ref.clone();
            let current_font_size_for_row = font_size_ref.clone();
            let cfg_font = cfg_ref.clone();
            font_row.connect_selected_notify(move |row| {
                let size = [10, 11, 12, 14, 16]
                    .get(row.selected() as usize)
                    .copied()
                    .unwrap_or(11);
                current_font_size_for_row.set(size);
                {
                    let mut cfg = cfg_font.borrow_mut();
                    cfg.font_size = size;
                    cfg.save();
                }
                apply_font_size_css(&tv_for_font, size);
            });
        }
        group.add(&font_row);

        // 5. Dil (Türkçe / English)
        let lang_row = adw::ComboRow::new();
        lang_row.set_title(s.language_label);
        let lang_items = ["Türkçe", "English"];
        let lang_model = gtk4::StringList::new(lang_items.as_slice());
        lang_row.set_model(Some(&lang_model));
        lang_row.set_selected(if current_language == Language::English {
            1
        } else {
            0
        });

        let refs_lang = ui_refs_settings.clone();
        let prefs_inner = prefs.clone();
        let group_inner = group.clone();
        let anim_row_inner = anim_row.clone();
        let sound_row_inner = sound_row.clone();
        let vol_row_inner = vol_row.clone();
        let format_row_inner = format_row.clone();
        let font_row_inner = font_row.clone();
        let is_updating_fmt_lang = is_updating_format_model.clone();

        lang_row.connect_selected_notify(move |cr| {
            let new_l = if cr.selected() == 1 {
                Language::English
            } else {
                Language::Turkish
            };
            apply_language_everywhere(&refs_lang, new_l);
            let ns = get_strings(new_l);

            prefs_inner.set_title(Some(ns.settings_tooltip));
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
            vol_row_inner.set_title(ns.ambient_volume_label);
            vol_row_inner.set_subtitle(ns.ambient_volume_subtitle);
            format_row_inner.set_title(ns.paper_format_label);
            format_row_inner.set_subtitle(if new_l == Language::Turkish {
                "Gerçek A4, A5 ve standart roman sayfa boyutları"
            } else {
                "Real A4, A5, and standard novel page dimensions"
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

    let apply_focus_ui = {
        let tv_bar = toolbar_view.clone();
        let sb = status_bar.clone();
        let search_b = search_bar.clone();
        let btn = focus_toggle_btn.clone();
        let lang_r = current_lang.clone();
        let tv = text_view.clone();
        Rc::new(move |focused: bool| {
            let s = get_strings(*lang_r.borrow());
            tv_bar.set_reveal_top_bars(!focused);
            sb.set_visible(!focused);
            if focused {
                search_b.set_search_mode(false);
                btn.set_label(s.pause_focus);
                tv.grab_focus();
            } else {
                btn.set_label(s.resume_focus);
            }
        })
    };
    apply_focus_ui(is_focus_mode.get());

    {
        let focus_flag = is_focus_mode.clone();
        let cfg_focus = config.clone();
        let apply_fn = apply_focus_ui.clone();
        focus_toggle_btn.connect_clicked(move |_| {
            let next = !focus_flag.get();
            focus_flag.set(next);
            {
                let mut cfg = cfg_focus.borrow_mut();
                cfg.focus_mode = next;
                cfg.save();
            }
            apply_fn(next);
        });
    }

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Typwriter")
        .default_width(920)
        .default_height(740)
        .content(&toolbar_view)
        .build();

    window.add_css_class("typewriter-window");
    window.add_css_class(loaded_cfg.atmosphere.css_class());

    // Tam ekran toggle (odaklanma modu için üst çubuğu gizler/açar)
    {
        let tv_bar = toolbar_view.clone();
        let focus_flag = is_focus_mode.clone();
        fullscreen_btn.connect_clicked(move |btn| {
            if let Some(win) = btn.root().and_downcast::<adw::ApplicationWindow>() {
                let next_fs = !win.is_fullscreen();
                win.set_fullscreened(next_fs);
                tv_bar.set_reveal_top_bars(!next_fs && !focus_flag.get());
            }
        });
    }

    // Klavye kısayolları (F9: Odak Modu, F11: Tam Ekran, Ctrl+N, Ctrl+O, Ctrl+S, Ctrl+Shift+S, Ctrl+F)
    let key_controller = gtk4::EventControllerKey::new();
    key_controller.set_propagation_phase(gtk4::PropagationPhase::Capture);
    let do_save_shortcut = do_direct_save.clone();
    let do_save_as_shortcut = do_save_as.clone();
    let new_btn_shortcut = new_btn.clone();
    let open_btn_shortcut = open_btn.clone();
    let search_btn_shortcut = search_btn.clone();
    let focus_btn_shortcut = focus_toggle_btn.clone();
    let tv_bar_shortcut = toolbar_view.clone();
    let focus_flag_shortcut = is_focus_mode.clone();

    key_controller.connect_key_pressed(move |ctrl, keyval, _, state| {
        let parent_win = ctrl.widget().and_downcast::<adw::ApplicationWindow>();
        let win_ref = parent_win.as_ref().map(|w| w.upcast_ref::<gtk4::Window>());
        let has_other_mods = state.intersects(
            gtk4::gdk::ModifierType::ALT_MASK
                | gtk4::gdk::ModifierType::SUPER_MASK
                | gtk4::gdk::ModifierType::META_MASK,
        );

        if keyval == gtk4::gdk::Key::F9
            && !has_other_mods
            && !state.contains(gtk4::gdk::ModifierType::CONTROL_MASK)
        {
            focus_btn_shortcut.emit_clicked();
            return gtk4::glib::Propagation::Stop;
        }

        if keyval == gtk4::gdk::Key::F11
            && !has_other_mods
            && !state.contains(gtk4::gdk::ModifierType::CONTROL_MASK)
        {
            if let Some(win) = &parent_win {
                let next_fs = !win.is_fullscreen();
                win.set_fullscreened(next_fs);
                tv_bar_shortcut.set_reveal_top_bars(!next_fs && !focus_flag_shortcut.get());
            }
            return gtk4::glib::Propagation::Stop;
        }

        let is_ctrl = state.contains(gtk4::gdk::ModifierType::CONTROL_MASK);
        let is_shift = state.contains(gtk4::gdk::ModifierType::SHIFT_MASK);

        if is_ctrl && !has_other_mods {
            if keyval == gtk4::gdk::Key::s || keyval == gtk4::gdk::Key::S {
                if is_shift {
                    do_save_as_shortcut(win_ref, None);
                } else {
                    do_save_shortcut(win_ref, None);
                }
                return gtk4::glib::Propagation::Stop;
            } else if keyval == gtk4::gdk::Key::o || keyval == gtk4::gdk::Key::O {
                open_btn_shortcut.emit_clicked();
                return gtk4::glib::Propagation::Stop;
            } else if keyval == gtk4::gdk::Key::n || keyval == gtk4::gdk::Key::N {
                new_btn_shortcut.emit_clicked();
                return gtk4::glib::Propagation::Stop;
            } else if keyval == gtk4::gdk::Key::f || keyval == gtk4::gdk::Key::F {
                search_btn_shortcut.emit_clicked();
                return gtk4::glib::Propagation::Stop;
            }
        }

        gtk4::glib::Propagation::Proceed
    });
    window.add_controller(key_controller);

    // Periyodik otomatik yedekleme (30 saniyede bir kirli taslağı kurtarma dosyasına yazar)
    {
        let buf_auto = text_view.buffer();
        let dirty_auto = is_dirty.clone();
        let recovery_id_auto = recovery_id.clone();
        let win_weak = window.downgrade();
        glib::timeout_add_seconds_local(30, move || {
            if win_weak.upgrade().is_none() {
                return glib::ControlFlow::Break;
            }
            if dirty_auto.get() {
                let text = buf_auto.text(&buf_auto.start_iter(), &buf_auto.end_iter(), false);
                if !text.is_empty() {
                    write_recovery_file(&recovery_id_auto, text.as_str());
                }
            }
            glib::ControlFlow::Continue
        });
    }

    // Başlangıçta önceki oturumdan kalan kurtarma taslağı varsa sor
    if offer_recovery {
        if let Some((recovery_path, draft)) = load_recovery_file() {
            let s = get_strings(*current_lang.borrow());
            let dialog = gtk4::AlertDialog::builder()
                .modal(true)
                .message(s.recovery_title)
                .detail(s.recovery_detail)
                .buttons([s.btn_discard, s.btn_restore])
                .cancel_button(0)
                .default_button(1)
                .build();

            let ctx_rec = doc_ctx.clone();
            let lang_rec = *current_lang.borrow();
            dialog.choose(Some(&window), None::<&gtk4::gio::Cancellable>, move |res| {
                if matches!(res, Ok(1)) {
                    ctx_rec.is_loading_document.set(true);
                    ctx_rec.allow_unbounded_insert.set(true);
                    ctx_rec.buffer.set_text(&draft);
                    ctx_rec.allow_unbounded_insert.set(false);
                    ctx_rec.is_loading_document.set(false);
                    ctx_rec.is_dirty.set(true);
                    apply_subtitle(
                        &ctx_rec.title,
                        &ctx_rec.subtitle_state.borrow(),
                        lang_rec,
                        true,
                    );
                }
                let _ = std::fs::remove_file(recovery_path);
            });
        }
    }

    // Kapatmadan önce kaydedilmemiş değişiklik uyarısı (Save As tamamlanınca otomatik kapatır)
    {
        let ctx_close = doc_ctx.clone();
        let do_save_close = do_direct_save.clone();
        window.connect_close_request(move |win| {
            if !ctx_close.is_dirty.get() {
                return gtk4::glib::Propagation::Proceed;
            }
            let win_clone = win.clone();
            confirm_unsaved_then(
                Some(win.upcast_ref()),
                &ctx_close,
                do_save_close.clone(),
                Rc::new(move || win_clone.close()),
            );
            gtk4::glib::Propagation::Stop
        });
    }

    text_view.grab_focus();

    (window, doc_ctx, config)
}
