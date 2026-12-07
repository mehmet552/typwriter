use gtk4::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

fn current_line_and_col(buffer: &gtk4::TextBuffer) -> (String, usize) {
    let Some(mark) = buffer.mark("insert") else {
        return (String::new(), 0);
    };
    let iter = buffer.iter_at_mark(&mark);
    let col = iter.line_offset().max(0) as usize;
    let mut line_start = iter;
    line_start.set_line_offset(0);
    let mut line_end = iter;
    if !line_end.ends_line() {
        line_end.forward_to_line_end();
    }
    let line_text = buffer.text(&line_start, &line_end, false).to_string();
    (line_text, col)
}

fn line_len_after_selection(buffer: &gtk4::TextBuffer, current_line_len: usize) -> (usize, usize, usize) {
    if let Some((start, end)) = buffer.selection_bounds() {
        let selected_chars = (end.offset() - start.offset()).max(0) as usize;
        let resulting_line_len = if start.line() == end.line() {
            current_line_len.saturating_sub(selected_chars)
        } else {
            let prefix_len = start.line_offset().max(0) as usize;
            let mut end_line_end = end;
            if !end_line_end.ends_line() {
                end_line_end.forward_to_line_end();
            }
            let suffix_len = (end_line_end.line_offset() - end.line_offset()).max(0) as usize;
            prefix_len + suffix_len
        };
        let new_col = start.line_offset().max(0) as usize + 1;
        (selected_chars, resulting_line_len, new_col)
    } else {
        let (_, col) = current_line_and_col(buffer);
        (0, current_line_len, col + 1)
    }
}

fn sync_typewriter_state_from_buffer(
    buffer: &gtk4::TextBuffer,
    tw: &Rc<RefCell<crate::typewriter_view::TypewriterState>>,
    capacity: usize,
) {
    let (line_text, col) = current_line_and_col(buffer);
    let line_chars = line_text.chars().count();
    let mut st = tw.borrow_mut();
    st.current_line = line_text;
    if !st.is_returning {
        st.carriage_steps = col;
    }
    if line_chars < capacity {
        st.bell_played_on_line = false;
    }
    st.needs_redraw = true;
}

pub fn create_editor(
    sound_manager: Rc<crate::sound_manager::SoundManager>,
    typewriter_state: Rc<RefCell<crate::typewriter_view::TypewriterState>>,
    paper_format: Rc<RefCell<crate::paper_format::PaperFormat>>,
) -> gtk4::TextView {
    let text_view = gtk4::TextView::new();
    text_view.set_wrap_mode(gtk4::WrapMode::Char);
    text_view.set_left_margin(55);
    text_view.set_right_margin(55);
    text_view.set_top_margin(45);
    text_view.set_bottom_margin(45);
    text_view.add_css_class("typewriter-paper");
    text_view.add_css_class("typewriter-sheet");
    text_view.set_monospace(true);
    text_view.set_cursor_visible(true);
    text_view.set_vexpand(true);
    text_view.set_halign(gtk4::Align::Center);
    text_view.set_width_request(paper_format.borrow().width_pixels());

    let buffer = text_view.buffer();
    {
        let tw = typewriter_state.clone();
        let pf = paper_format.clone();
        buffer.connect_changed(move |buf| {
            let capacity = pf.borrow().line_capacity();
            sync_typewriter_state_from_buffer(buf, &tw, capacity);
        });
    }
    {
        let tw = typewriter_state.clone();
        let pf = paper_format.clone();
        buffer.connect_mark_set(move |buf, _, mark| {
            if mark.name().as_deref() == Some("insert") {
                let capacity = pf.borrow().line_capacity();
                sync_typewriter_state_from_buffer(buf, &tw, capacity);
            }
        });
    }

    // Tuş basma olay denetleyicisi
    let key_controller = gtk4::EventControllerKey::new();
    let sm = sound_manager.clone();
    let tw = typewriter_state.clone();
    let tv_clone = text_view.clone();
    let pf_clone = paper_format.clone();

    key_controller.connect_key_pressed(move |_, keyval, _, state| {
        let is_shortcut_mod = state.intersects(
            gtk4::gdk::ModifierType::CONTROL_MASK
                | gtk4::gdk::ModifierType::ALT_MASK
                | gtk4::gdk::ModifierType::SUPER_MASK
                | gtk4::gdk::ModifierType::META_MASK,
        );

        // Kısayollara (Ctrl+S, Ctrl+O, Ctrl+Shift+S vb.) doğrudan izin ver
        if is_shortcut_mod {
            return gtk4::glib::Propagation::Proceed;
        }

        let capacity = pf_clone.borrow().line_capacity();
        let page_capacity = pf_clone.borrow().page_capacity();
        let page_line_capacity = pf_clone.borrow().page_line_capacity();

        let buf = tv_clone.buffer();
        let (line_text, cur_line_col) = current_line_and_col(&buf);
        let current_line_len = line_text.chars().count();
        let (selected_chars, resulting_line_len, new_col) =
            line_len_after_selection(&buf, current_line_len);
        let chars_after_selection = (buf.char_count().max(0) as usize).saturating_sub(selected_chars);

        match keyval {
            gtk4::gdk::Key::Return | gtk4::gdk::Key::KP_Enter => {
                if buf.line_count() as usize >= page_line_capacity
                    || chars_after_selection >= page_capacity
                {
                    return gtk4::glib::Propagation::Stop;
                }

                sm.play_enter();
                let mut st = tw.borrow_mut();
                st.is_returning = true;
                st.return_progress = 1.0;
                st.strike_progress = 0.0;
                st.last_char = None;
                st.active_key_index = None;
                st.return_steps = st.carriage_steps.max(cur_line_col);
                st.carriage_steps = 0;
                st.bell_played_on_line = false;
                st.current_line.clear();
                st.needs_redraw = true;
                // Enter basıldığında alt satıra geçilir ve yazma kilidi açılır
                gtk4::glib::Propagation::Proceed
            }
            gtk4::gdk::Key::BackSpace | gtk4::gdk::Key::Delete | gtk4::gdk::Key::KP_Delete => {
                sm.play_backspace();
                let mut st = tw.borrow_mut();
                st.last_char = None;
                st.active_key_index = None;
                st.needs_redraw = true;
                gtk4::glib::Propagation::Proceed
            }
            gtk4::gdk::Key::space => {
                // Tik sesinden sonra (satır kapasitesine ulaşıldığında):
                // KİLİTLE! Otomatik alt satıra geçmeden yazmayı durdur. Enter şart!
                if resulting_line_len >= capacity || chars_after_selection >= page_capacity {
                    return gtk4::glib::Propagation::Stop;
                }

                sm.play_space();

                // Eğer bu boşluk satırın son izin verilen karakteriyse tik sesi (daktilo zili) çalar
                let mut play_bell = false;
                {
                    let mut st = tw.borrow_mut();
                    if resulting_line_len + 1 >= capacity && !st.bell_played_on_line {
                        st.bell_played_on_line = true;
                        play_bell = true;
                    }
                    st.strike_progress = 0.4;
                    st.last_char = Some(' ');
                    st.carriage_steps = new_col;
                    st.active_key_index = Some(9);
                    st.current_line.push(' ');
                    st.needs_redraw = true;
                }
                if play_bell {
                    sm.play_bell();
                }

                gtk4::glib::Propagation::Proceed
            }
            _ => {
                if let Some(ch) = keyval.to_unicode() {
                    if ch.is_control() {
                        return gtk4::glib::Propagation::Proceed;
                    }

                    // Tik sesinden sonra (satır kapasitesine ulaşıldığında):
                    // KİLİTLE! Enter basıp alt satıra inmeden kesinlikle daha fazla yazılamaz!
                    if resulting_line_len >= capacity || chars_after_selection >= page_capacity {
                        return gtk4::glib::Propagation::Stop;
                    }

                    sm.play_key_click();

                    let bar_idx = match ch.to_ascii_uppercase() {
                        'Q' | 'A' | 'Z' => 1,
                        'W' | 'S' | 'X' => 3,
                        'E' | 'D' | 'C' => 5,
                        'R' | 'F' | 'V' => 7,
                        'T' | 'G' | 'B' => 9,
                        'Y' | 'H' | 'N' => 10,
                        'U' | 'J' | 'M' => 12,
                        'I' | 'K' => 14,
                        'O' | 'L' => 16,
                        'P' => 17,
                        _ => ch as usize % 18,
                    };

                    // Eğer bu harf satırın son karakteriyse, daktilo uyarı zili (tik sesi) çalar!
                    let mut play_bell = false;
                    {
                        let mut st = tw.borrow_mut();
                        if resulting_line_len + 1 >= capacity && !st.bell_played_on_line {
                            st.bell_played_on_line = true;
                            play_bell = true;
                        }
                        st.carriage_steps = new_col;
                        st.strike_progress = 1.0;
                        st.active_key_index = Some(bar_idx);
                        st.last_char = Some(ch);
                        st.current_line.push(ch);
                        st.needs_redraw = true;
                    }
                    if play_bell {
                        sm.play_bell();
                    }

                    gtk4::glib::Propagation::Proceed
                } else {
                    // Yön tuşları, Page Up/Down, Home, End gibi gezinme tuşlarına her zaman izin ver
                    gtk4::glib::Propagation::Proceed
                }
            }
        }
    });
    text_view.add_controller(key_controller);

    text_view
}

pub fn get_stats(buffer: &gtk4::TextBuffer) -> (usize, usize) {
    let text = buffer.text(&buffer.start_iter(), &buffer.end_iter(), false);
    let text_str = text.as_str();
    let chars = text_str.chars().count();
    let words = text_str.split_whitespace().count();
    (words, chars)
}
