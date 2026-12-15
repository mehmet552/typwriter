use gtk4::prelude::*;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

struct FlagGuard<'a>(&'a Cell<bool>);

impl Drop for FlagGuard<'_> {
    fn drop(&mut self) {
        self.0.set(false);
    }
}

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

fn line_len_after_selection(
    buffer: &gtk4::TextBuffer,
    current_line_len: usize,
) -> (usize, usize, usize, usize) {
    if let Some((start, end)) = buffer.selection_bounds() {
        let selected_chars = (end.offset() - start.offset()).max(0) as usize;
        let selected_line_breaks = (end.line() - start.line()).max(0) as usize;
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
        (selected_chars, selected_line_breaks, resulting_line_len, new_col)
    } else {
        let (_, col) = current_line_and_col(buffer);
        (0, 0, current_line_len, col + 1)
    }
}

fn fits_without_clamping(
    text: &str,
    prefix_chars: usize,
    suffix_chars: usize,
    current_total_chars: usize,
    current_lines: usize,
    format: crate::paper_format::PaperFormat,
) -> bool {
    if text.contains('\r') {
        return false;
    }
    let line_cap = format.line_capacity();
    let page_line_cap = format.page_line_capacity();
    let page_cap = format.page_capacity();

    let inserted_chars = text.chars().count();
    if current_total_chars + inserted_chars > page_cap {
        return false;
    }

    let mut segments = text.split('\n');
    let first = segments.next().unwrap_or("");
    let mut prev_len = prefix_chars + first.chars().count();
    let mut extra_lines = 0usize;

    for seg in segments {
        if prev_len > line_cap {
            return false;
        }
        extra_lines += 1;
        prev_len = seg.chars().count();
    }

    if current_lines + extra_lines > page_line_cap {
        return false;
    }

    prev_len + suffix_chars <= line_cap
}

fn fit_text_to_capacity(
    text: &str,
    prefix_chars: usize,
    suffix_chars: usize,
    current_total_chars: usize,
    current_lines: usize,
    format: crate::paper_format::PaperFormat,
) -> Option<String> {
    if fits_without_clamping(
        text,
        prefix_chars,
        suffix_chars,
        current_total_chars,
        current_lines,
        format,
    ) {
        return None;
    }

    let line_cap = format.line_capacity();
    let page_line_cap = format.page_line_capacity();
    let page_cap = format.page_capacity();

    let remaining_chars = page_cap.saturating_sub(current_total_chars);
    let remaining_newlines = page_line_cap.saturating_sub(current_lines);
    let is_single_char = text.chars().count() == 1;

    let mut out = String::new();
    let mut cur_line_len = prefix_chars;
    let mut used_newlines = 0usize;
    let mut used_chars = 0usize;

    for ch in text.chars() {
        if ch == '\r' {
            continue;
        }
        if used_chars >= remaining_chars {
            break;
        }
        if ch == '\n' {
            if used_newlines < remaining_newlines {
                out.push('\n');
                cur_line_len = 0;
                used_newlines += 1;
                used_chars += 1;
            } else {
                break;
            }
        } else if cur_line_len < line_cap {
            out.push(ch);
            cur_line_len += 1;
            used_chars += 1;
        } else if !is_single_char
            && used_newlines < remaining_newlines
            && used_chars + 1 < remaining_chars
        {
            // Wrap long pasted lines instead of dropping text mid-paste
            out.push('\n');
            out.push(ch);
            cur_line_len = 1;
            used_newlines += 1;
            used_chars += 2;
        } else {
            break;
        }
    }

    // Ensure characters following the cursor on the final line still fit within line_cap
    while cur_line_len + suffix_chars > line_cap {
        match out.pop() {
            Some('\n') => {
                // Keep the newline if popping would merge back onto a fuller line
                out.push('\n');
                break;
            }
            Some(_) => {
                cur_line_len = cur_line_len.saturating_sub(1);
            }
            None => break,
        }
    }

    Some(out)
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
    st.carriage_steps = col;
    if line_chars < capacity {
        st.bell_played_on_line = false;
    }
    st.needs_redraw = true;
}

fn install_insert_limit_handler(
    buffer: &gtk4::TextBuffer,
    paper_format: &Rc<RefCell<crate::paper_format::PaperFormat>>,
    allow_unbounded_insert: &Rc<Cell<bool>>,
) {
    let pf = paper_format.clone();
    let allow_flag = allow_unbounded_insert.clone();
    buffer.connect_insert_text(move |buf, location, text| {
        if allow_flag.get() {
            return;
        }
        let format = *pf.borrow();
        let prefix_chars = location.line_offset().max(0) as usize;
        let mut line_end = *location;
        if !line_end.ends_line() {
            line_end.forward_to_line_end();
        }
        let suffix_chars = (line_end.line_offset() - location.line_offset()).max(0) as usize;
        let total_chars = buf.char_count().max(0) as usize;
        let total_lines = buf.line_count().max(1) as usize;

        if let Some(fitted) = fit_text_to_capacity(
            text,
            prefix_chars,
            suffix_chars,
            total_chars,
            total_lines,
            format,
        ) {
            buf.stop_signal_emission_by_name("insert-text");
            if !fitted.is_empty() {
                allow_flag.set(true);
                let _guard = FlagGuard(&allow_flag);
                buf.insert(location, &fitted);
            }
        }
    });
}

pub fn create_editor(
    sound_manager: Rc<crate::sound_manager::SoundManager>,
    typewriter_state: Rc<RefCell<crate::typewriter_view::TypewriterState>>,
    paper_format: Rc<RefCell<crate::paper_format::PaperFormat>>,
    allow_unbounded_insert: Rc<Cell<bool>>,
) -> gtk4::TextView {
    let text_view = gtk4::TextView::new();
    text_view.set_wrap_mode(gtk4::WrapMode::Char);
    text_view.set_left_margin(55);
    text_view.set_right_margin(55);
    text_view.set_top_margin(45);
    text_view.set_bottom_margin(45);
    text_view.add_css_class("typewriter-paper");
    text_view.add_css_class("typewriter-sheet");
    text_view.add_css_class("font-size-11");
    text_view.set_monospace(true);
    text_view.set_cursor_visible(true);
    text_view.set_vexpand(true);
    text_view.set_halign(gtk4::Align::Center);
    text_view.set_width_request(paper_format.borrow().width_pixels());

    let buffer = text_view.buffer();
    install_insert_limit_handler(&buffer, &paper_format, &allow_unbounded_insert);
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
        let (selected_chars, selected_line_breaks, resulting_line_len, new_col) =
            line_len_after_selection(&buf, current_line_len);
        let chars_after_selection = (buf.char_count().max(0) as usize).saturating_sub(selected_chars);
        let lines_after_selection =
            (buf.line_count().max(1) as usize).saturating_sub(selected_line_breaks);

        match keyval {
            gtk4::gdk::Key::Return | gtk4::gdk::Key::KP_Enter => {
                if lines_after_selection >= page_line_capacity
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
                st.is_returning = false;
                st.return_progress = 0.0;
                st.return_steps = 0;
                st.last_char = None;
                st.active_key_index = None;
                st.needs_redraw = true;
                gtk4::glib::Propagation::Proceed
            }
            gtk4::gdk::Key::space | gtk4::gdk::Key::KP_Space => {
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
                    st.is_returning = false;
                    st.return_progress = 0.0;
                    st.return_steps = 0;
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
                    if ch == '\t' {
                        if resulting_line_len >= capacity || chars_after_selection >= page_capacity
                        {
                            return gtk4::glib::Propagation::Stop;
                        }
                        return gtk4::glib::Propagation::Proceed;
                    }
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
                        _ => ch as usize % 19,
                    };

                    // Eğer bu harf satırın son karakteriyse, daktilo uyarı zili (tik sesi) çalar!
                    let mut play_bell = false;
                    {
                        let mut st = tw.borrow_mut();
                        if resulting_line_len + 1 >= capacity && !st.bell_played_on_line {
                            st.bell_played_on_line = true;
                            play_bell = true;
                        }
                        st.is_returning = false;
                        st.return_progress = 0.0;
                        st.return_steps = 0;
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

#[cfg(test)]
mod tests {
    use super::fit_text_to_capacity;
    use crate::paper_format::PaperFormat;
    use gtk4::prelude::*;

    #[test]
    fn paste_that_fits_is_not_modified() {
        assert_eq!(
            fit_text_to_capacity("Merhaba", 10, 5, 15, 1, PaperFormat::A4),
            None
        );
    }

    #[test]
    fn single_char_at_line_limit_is_blocked() {
        assert_eq!(
            fit_text_to_capacity("\t", 76, 0, 76, 1, PaperFormat::A4),
            Some(String::new())
        );
    }

    #[test]
    fn multi_char_paste_wraps_and_respects_suffix_and_page_limit() {
        let fitted = fit_text_to_capacity("abcdef", 42, 2, 44, 1, PaperFormat::Novel);
        assert_eq!(fitted.as_deref(), Some("ab\ncdef"));

        let at_last_line = fit_text_to_capacity("abcdef", 42, 2, 100, 60, PaperFormat::Novel);
        assert_eq!(at_last_line.as_deref(), Some(""));

        let mid_line = fit_text_to_capacity("abcdef", 40, 2, 100, 60, PaperFormat::Novel);
        assert_eq!(mid_line.as_deref(), Some("ab"));
    }

    #[test]
    fn text_buffer_insert_handler_enforces_limits_and_allows_programmatic_load() {
        if gtk4::init().is_err() {
            return;
        }
        let buf = gtk4::TextBuffer::new(None);
        let pf = std::rc::Rc::new(std::cell::RefCell::new(PaperFormat::Novel));
        let allow = std::rc::Rc::new(std::cell::Cell::new(false));
        super::install_insert_limit_handler(&buf, &pf, &allow);

        let long_paste = "a".repeat(50);
        let mut iter = buf.start_iter();
        buf.insert(&mut iter, &long_paste);
        let text = buf.text(&buf.start_iter(), &buf.end_iter(), false);
        assert_eq!(text.as_str(), format!("{}\n{}", "a".repeat(44), "a".repeat(6)));

        // Single char beyond line limit is blocked
        let mut line_end = buf.iter_at_line(0).unwrap();
        line_end.forward_to_line_end();
        buf.insert(&mut line_end, "\t");
        let after_tab = buf.text(&buf.start_iter(), &buf.end_iter(), false);
        assert_eq!(after_tab.as_str(), format!("{}\n{}", "a".repeat(44), "a".repeat(6)));

        // Programmatic document load bypasses interactive limit
        allow.set(true);
        let raw = "b".repeat(80);
        buf.set_text(&raw);
        allow.set(false);
        assert_eq!(buf.text(&buf.start_iter(), &buf.end_iter(), false).as_str(), raw);
    }
}
