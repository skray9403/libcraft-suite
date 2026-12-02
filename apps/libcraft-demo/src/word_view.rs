use std::cell::{Cell, RefCell};
use std::path::Path;
use std::rc::Rc;

use libcraft_core::word::{ParagraphStyle, WordDocument, WordParagraph, WordRun};
use libcraft_gtk::adw::prelude::*;
use libcraft_gtk::{adw, gtk};

#[derive(Clone)]
pub struct WordViewState {
    pub root: gtk::ScrolledWindow,
    pub buffer: gtk::TextBuffer,
    pub view: gtk::TextView,
    pub doc_title: Rc<RefCell<String>>,
    is_loading: Rc<Cell<bool>>,
    on_change: Rc<dyn Fn()>,
}

impl WordViewState {
    pub fn new(on_change: Rc<dyn Fn()>) -> Self {
        let buffer = gtk::TextBuffer::new(None::<&gtk::TextTagTable>);
        buffer.set_enable_undo(true);
        let tag_table = buffer.tag_table();

        let bold_tag = gtk::TextTag::builder().name("bold").weight(700).build();
        let italic_tag = gtk::TextTag::builder()
            .name("italic")
            .style(gtk::pango::Style::Italic)
            .build();
        let underline_tag = gtk::TextTag::builder()
            .name("underline")
            .underline(gtk::pango::Underline::Single)
            .build();
        let title_tag = gtk::TextTag::builder()
            .name("title")
            .weight(800)
            .scale(1.65)
            .pixels_below_lines(10)
            .build();
        let h1_tag = gtk::TextTag::builder()
            .name("h1")
            .weight(700)
            .scale(1.38)
            .pixels_above_lines(10)
            .pixels_below_lines(6)
            .build();
        let h2_tag = gtk::TextTag::builder()
            .name("h2")
            .weight(700)
            .scale(1.2)
            .pixels_above_lines(8)
            .pixels_below_lines(4)
            .build();
        let h3_tag = gtk::TextTag::builder()
            .name("h3")
            .weight(600)
            .scale(1.08)
            .pixels_above_lines(6)
            .pixels_below_lines(2)
            .build();

        for tag in [
            &bold_tag,
            &italic_tag,
            &underline_tag,
            &title_tag,
            &h1_tag,
            &h2_tag,
            &h3_tag,
        ] {
            tag_table.add(tag);
        }

        let view = gtk::TextView::builder()
            .buffer(&buffer)
            .wrap_mode(gtk::WrapMode::WordChar)
            .top_margin(36)
            .bottom_margin(48)
            .left_margin(44)
            .right_margin(44)
            .pixels_above_lines(3)
            .pixels_below_lines(5)
            .vexpand(true)
            .hexpand(true)
            .build();
        view.add_css_class("view");

        let card = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .margin_top(20)
            .margin_bottom(24)
            .margin_start(20)
            .margin_end(20)
            .build();
        card.add_css_class("card");
        card.append(&view);

        let clamp = adw::Clamp::builder()
            .maximum_size(780)
            .tightening_threshold(600)
            .child(&card)
            .build();

        let root = gtk::ScrolledWindow::builder()
            .vexpand(true)
            .hexpand(true)
            .child(&clamp)
            .build();

        let is_loading = Rc::new(Cell::new(false));
        {
            let is_loading = Rc::clone(&is_loading);
            let on_change = Rc::clone(&on_change);
            buffer.connect_changed(move |_| {
                if !is_loading.get() {
                    on_change();
                }
            });
        }

        let state = Self {
            root,
            buffer,
            view,
            doc_title: Rc::new(RefCell::new("Open Studio Handbook.docx".into())),
            is_loading,
            on_change,
        };
        state.load_document(&WordDocument::sample());
        state
    }

    pub fn load_document(&self, doc: &WordDocument) {
        self.is_loading.set(true);
        *self.doc_title.borrow_mut() = doc.title.clone();

        self.buffer.begin_irreversible_action();
        self.buffer.set_text("");

        let tag_table = self.buffer.tag_table();
        let mut iter = self.buffer.start_iter();

        for (p_idx, para) in doc.paragraphs.iter().enumerate() {
            if p_idx > 0 {
                self.buffer.insert(&mut iter, "\n");
            }
            let para_tag_name = match para.style {
                ParagraphStyle::Title => Some("title"),
                ParagraphStyle::Heading1 => Some("h1"),
                ParagraphStyle::Heading2 => Some("h2"),
                ParagraphStyle::Heading3 => Some("h3"),
                ParagraphStyle::Normal | ParagraphStyle::ListBullet => None,
            };

            if para.style == ParagraphStyle::ListBullet {
                self.buffer.insert(&mut iter, "• ");
            }

            let para_start_offset = iter.offset();
            for run in &para.runs {
                let run_start_offset = iter.offset();
                self.buffer.insert(&mut iter, &run.text);
                let run_end_offset = iter.offset();

                let start = self.buffer.iter_at_offset(run_start_offset);
                let end = self.buffer.iter_at_offset(run_end_offset);

                if run.bold {
                    if let Some(tag) = tag_table.lookup("bold") {
                        self.buffer.apply_tag(&tag, &start, &end);
                    }
                }
                if run.italic {
                    if let Some(tag) = tag_table.lookup("italic") {
                        self.buffer.apply_tag(&tag, &start, &end);
                    }
                }
                if run.underline {
                    if let Some(tag) = tag_table.lookup("underline") {
                        self.buffer.apply_tag(&tag, &start, &end);
                    }
                }
            }

            if let Some(tag_name) = para_tag_name {
                if let Some(tag) = tag_table.lookup(tag_name) {
                    let start = self.buffer.iter_at_offset(para_start_offset);
                    let end = self.buffer.iter_at_offset(iter.offset());
                    self.buffer.apply_tag(&tag, &start, &end);
                }
            }
        }

        self.buffer.end_irreversible_action();
        self.is_loading.set(false);
    }

    pub fn to_word_document(&self) -> WordDocument {
        let tag_table = self.buffer.tag_table();
        let bold_tag = tag_table.lookup("bold");
        let italic_tag = tag_table.lookup("italic");
        let underline_tag = tag_table.lookup("underline");
        let title_tag = tag_table.lookup("title");
        let h1_tag = tag_table.lookup("h1");
        let h2_tag = tag_table.lookup("h2");
        let h3_tag = tag_table.lookup("h3");

        let line_count = self.buffer.line_count();
        let mut paragraphs = Vec::with_capacity(line_count as usize);

        for line in 0..line_count {
            let Some(line_start) = self.buffer.iter_at_line(line) else {
                continue;
            };
            let mut line_end = line_start;
            if !line_end.ends_line() {
                line_end.forward_to_line_end();
            }

            let style = if title_tag.as_ref().is_some_and(|t| line_start.has_tag(t)) {
                ParagraphStyle::Title
            } else if h1_tag.as_ref().is_some_and(|t| line_start.has_tag(t)) {
                ParagraphStyle::Heading1
            } else if h2_tag.as_ref().is_some_and(|t| line_start.has_tag(t)) {
                ParagraphStyle::Heading2
            } else if h3_tag.as_ref().is_some_and(|t| line_start.has_tag(t)) {
                ParagraphStyle::Heading3
            } else {
                let raw = self.buffer.text(&line_start, &line_end, false);
                if raw.starts_with("• ") {
                    ParagraphStyle::ListBullet
                } else {
                    ParagraphStyle::Normal
                }
            };

            let mut cur = line_start;
            if style == ParagraphStyle::ListBullet {
                cur.forward_chars(2);
            }

            let mut runs: Vec<WordRun> = Vec::new();
            let mut active_text = String::new();
            let mut active_flags = (false, false, false);

            while cur < line_end {
                let b = bold_tag.as_ref().is_some_and(|t| cur.has_tag(t));
                let i = italic_tag.as_ref().is_some_and(|t| cur.has_tag(t));
                let u = underline_tag.as_ref().is_some_and(|t| cur.has_tag(t));
                let flags = (b, i, u);

                if !active_text.is_empty() && flags != active_flags {
                    runs.push(WordRun {
                        text: std::mem::take(&mut active_text),
                        bold: active_flags.0,
                        italic: active_flags.1,
                        underline: active_flags.2,
                    });
                }
                active_flags = flags;
                active_text.push(cur.char());
                if !cur.forward_char() {
                    break;
                }
            }

            if !active_text.is_empty() || runs.is_empty() {
                runs.push(WordRun {
                    text: active_text,
                    bold: active_flags.0,
                    italic: active_flags.1,
                    underline: active_flags.2,
                });
            }

            paragraphs.push(WordParagraph { style, runs });
        }

        WordDocument {
            title: self.doc_title.borrow().clone(),
            paragraphs,
        }
    }

    pub fn toggle_tag(&self, tag_name: &str) {
        let Some(tag) = self.buffer.tag_table().lookup(tag_name) else {
            return;
        };
        if let Some((start, end)) = self.buffer.selection_bounds() {
            let all_tagged = start.has_tag(&tag);
            if all_tagged {
                self.buffer.remove_tag(&tag, &start, &end);
            } else {
                self.buffer.apply_tag(&tag, &start, &end);
            }
        }
    }

    pub fn set_current_line_style(&self, style: ParagraphStyle) {
        let insert_iter = self.buffer.iter_at_mark(&self.buffer.get_insert());
        let line = insert_iter.line();
        let Some(mut line_start) = self.buffer.iter_at_line(line) else {
            return;
        };
        let mut line_end = line_start;
        if !line_end.ends_line() {
            line_end.forward_to_line_end();
        }

        let tag_table = self.buffer.tag_table();
        for name in ["title", "h1", "h2", "h3"] {
            if let Some(tag) = tag_table.lookup(name) {
                self.buffer.remove_tag(&tag, &line_start, &line_end);
            }
        }

        let raw = self.buffer.text(&line_start, &line_end, false);
        if raw.starts_with("• ") && style != ParagraphStyle::ListBullet {
            let mut bullet_end = line_start;
            bullet_end.forward_chars(2);
            self.buffer.delete(&mut line_start, &mut bullet_end);
        } else if !raw.starts_with("• ") && style == ParagraphStyle::ListBullet {
            self.buffer.insert(&mut line_start, "• ");
        }

        let Some(line_start) = self.buffer.iter_at_line(line) else {
            return;
        };
        let mut line_end = line_start;
        if !line_end.ends_line() {
            line_end.forward_to_line_end();
        }

        let tag_name = match style {
            ParagraphStyle::Title => Some("title"),
            ParagraphStyle::Heading1 => Some("h1"),
            ParagraphStyle::Heading2 => Some("h2"),
            ParagraphStyle::Heading3 => Some("h3"),
            ParagraphStyle::Normal | ParagraphStyle::ListBullet => None,
        };
        if let Some(name) = tag_name {
            if let Some(tag) = tag_table.lookup(name) {
                self.buffer.apply_tag(&tag, &line_start, &line_end);
            }
        }
        (self.on_change)();
    }

    pub fn undo(&self) {
        if self.buffer.can_undo() {
            self.buffer.undo();
        }
    }

    pub fn redo(&self) {
        if self.buffer.can_redo() {
            self.buffer.redo();
        }
    }

    pub fn save_to_path(&self, path: &Path) -> Result<(), String> {
        let doc = self.to_word_document();
        doc.save_file(path)
    }

    pub fn export_pdf_to_path(&self, path: &Path) -> Result<(), String> {
        let doc = self.to_word_document();
        let bytes = doc.to_pdf_bytes()?;
        std::fs::write(path, bytes).map_err(|e| format!("Write PDF failed: {e}"))
    }

    pub fn build_sidebar(&self) -> gtk::ScrolledWindow {
        let doc = self.to_word_document();
        let headings = doc.headings();

        let nav = gtk::ListBox::new();
        nav.add_css_class("navigation-sidebar");

        if headings.is_empty() {
            let lbl = gtk::Label::builder()
                .label("No headings in document")
                .xalign(0.0)
                .margin_top(8)
                .margin_bottom(8)
                .margin_start(10)
                .margin_end(10)
                .build();
            lbl.add_css_class("dim-label");
            nav.append(&lbl);
        } else {
            for h in headings {
                let indent = match h.level {
                    0 => "",
                    1 => "  ",
                    2 => "    ",
                    _ => "      ",
                };
                let row = gtk::ListBoxRow::new();
                row.set_widget_name(&h.paragraph_index.to_string());
                let lbl = gtk::Label::builder()
                    .label(format!("{indent}{}", h.text))
                    .xalign(0.0)
                    .ellipsize(gtk::pango::EllipsizeMode::End)
                    .margin_top(6)
                    .margin_bottom(6)
                    .margin_start(10)
                    .margin_end(10)
                    .build();
                row.set_child(Some(&lbl));
                nav.append(&row);
            }
        }

        let buffer = self.buffer.clone();
        let view = self.view.clone();
        nav.connect_row_activated(move |_, row| {
            if let Ok(line) = row.widget_name().parse::<i32>() {
                if let Some(mut iter) = buffer.iter_at_line(line) {
                    buffer.place_cursor(&iter);
                    view.scroll_to_iter(&mut iter, 0.15, false, 0.0, 0.1);
                    view.grab_focus();
                }
            }
        });

        gtk::ScrolledWindow::builder().vexpand(true).child(&nav).build()
    }

    pub fn build_inspector(&self) -> adw::PreferencesGroup {
        let doc = self.to_word_document();
        let stats = doc.stats();
        let group = adw::PreferencesGroup::builder()
            .title("LibWord Inspector")
            .margin_top(12)
            .margin_bottom(12)
            .margin_start(12)
            .margin_end(12)
            .build();
        group.add(
            &adw::ActionRow::builder()
                .title("Format")
                .subtitle("OOXML (.docx) · Pango Rich Text")
                .build(),
        );
        group.add(
            &adw::ActionRow::builder()
                .title("Words")
                .subtitle(stats.words.to_string())
                .build(),
        );
        group.add(
            &adw::ActionRow::builder()
                .title("Characters")
                .subtitle(stats.chars.to_string())
                .build(),
        );
        group.add(
            &adw::ActionRow::builder()
                .title("Paragraphs / Headings")
                .subtitle(format!("{} / {}", stats.paragraphs, stats.headings))
                .build(),
        );
        group
    }
}
