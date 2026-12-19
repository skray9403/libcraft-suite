use std::cell::{Cell, RefCell};
use std::path::Path;
use std::rc::Rc;

use libcraft_core::grid::GridDocument;
use libcraft_gtk::adw::prelude::*;
use libcraft_gtk::{adw, gtk};

#[derive(Clone)]
const MAX_VISIBLE_ROWS: usize = 60;
const MAX_VISIBLE_COLS: usize = 26;

pub struct GridViewState {
    pub root: gtk::Box,
    pub doc: Rc<RefCell<GridDocument>>,
    pub selected: Rc<Cell<(usize, usize)>>,
    row_offset: Rc<Cell<usize>>,
    ref_lbl: gtk::Label,
    fx_entry: gtk::Entry,
    sheet_bar: gtk::Box,
    scroller: gtk::ScrolledWindow,
    on_update: Rc<dyn Fn()>,
}

fn col_label(c: usize) -> String {
    let mut n = c;
    let mut s = String::new();
    loop {
        s.insert(0, (b'A' + (n % 26) as u8) as char);
        if n < 26 {
            break;
        }
        n = n / 26 - 1;
    }
    s
}

impl GridViewState {
    pub fn new(on_update: Rc<dyn Fn()>) -> Self {
        let doc = Rc::new(RefCell::new(GridDocument::sample()));
        let selected = Rc::new(Cell::new((4_usize, 2_usize)));
        let row_offset = Rc::new(Cell::new(0_usize));

        let root = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(8)
            .margin_top(12)
            .margin_bottom(12)
            .margin_start(14)
            .margin_end(14)
            .build();

        let fx_row = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(8)
            .build();

        let ref_lbl = gtk::Label::new(Some("C5"));
        ref_lbl.add_css_class("heading");
        ref_lbl.set_width_chars(5);

        let fx_entry = gtk::Entry::builder()
            .text("=SUM(C2:C4)")
            .hexpand(true)
            .build();
        let apply_btn = gtk::Button::with_label("Apply");
        apply_btn.add_css_class("suggested-action");
        let add_row_btn = gtk::Button::with_label("+ Row");

        fx_row.append(&ref_lbl);
        fx_row.append(&fx_entry);
        fx_row.append(&apply_btn);
        fx_row.append(&add_row_btn);
        root.append(&fx_row);

        let sheet_bar = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(6)
            .build();
        root.append(&sheet_bar);

        let scroller = gtk::ScrolledWindow::builder()
            .vexpand(true)
            .hexpand(true)
            .build();
        root.append(&scroller);

        let state = Self {
            root,
            doc,
            selected,
            row_offset,
            ref_lbl,
            fx_entry,
            sheet_bar,
            scroller,
            on_update,
        };

        let apply_edit = {
            let state = state.clone();
            Rc::new(move || {
                let (r, c) = state.selected.get();
                let new_val = state.fx_entry.text().to_string();
                {
                    let mut guard = state.doc.borrow_mut();
                    guard.normalize();
                    if r < guard.rows.len() && c < guard.rows[r].len() {
                        guard.rows[r][c] = new_val;
                    }
                }
                state.rebuild_grid();
                (state.on_update)();
            })
        };

        {
            let apply_edit = Rc::clone(&apply_edit);
            apply_btn.connect_clicked(move |_| apply_edit());
        }
        {
            let apply_edit = Rc::clone(&apply_edit);
            state.fx_entry.connect_activate(move |_| apply_edit());
        }
        {
            let state = state.clone();
            add_row_btn.connect_clicked(move |_| {
                {
                    let mut guard = state.doc.borrow_mut();
                    guard.normalize();
                    let cols = guard.rows.first().map(|r| r.len()).unwrap_or(4);
                    guard.rows.push(vec![String::new(); cols]);
                }
                state.rebuild_grid();
                (state.on_update)();
            });
        }

        state.rebuild_grid();
        state
    }

    pub fn insert_formula(&self, func_name: &str) {
        let (r, c) = self.selected.get();
        let col = col_label(c);
        let end_row = r.max(2);
        let formula = format!("={func_name}({col}2:{col}{end_row})");
        {
            let mut doc = self.doc.borrow_mut();
            while doc.rows.len() <= r {
                doc.rows.push(Vec::new());
            }
            while doc.rows[r].len() <= c {
                doc.rows[r].push(String::new());
            }
            doc.rows[r][c] = formula.clone();
            doc.sync_active_sheet();
        }
        self.fx_entry.set_text(&formula);
        self.rebuild_grid();
    }

    pub fn rebuild_grid(&self) {
        while let Some(child) = self.sheet_bar.first_child() {
            self.sheet_bar.remove(&child);
        }
        {
            let mut guard = self.doc.borrow_mut();
            guard.sync_active_sheet();
            let active = guard.active_sheet;
            for (idx, sheet) in guard.sheets.iter().enumerate() {
                let btn = gtk::Button::with_label(&sheet.name);
                btn.add_css_class(if idx == active { "suggested-action" } else { "flat" });
                let state = self.clone();
                btn.connect_clicked(move |_| {
                    state.doc.borrow_mut().switch_sheet(idx);
                    state.selected.set((0, 0));
                    state.row_offset.set(0);
                    state.rebuild_grid();
                    (state.on_update)();
                });
                self.sheet_bar.append(&btn);
            }
            let add_sheet = gtk::Button::with_label("+ Sheet");
            add_sheet.add_css_class("flat");
            let state = self.clone();
            add_sheet.connect_clicked(move |_| {
                let next_num = state.doc.borrow().sheets.len() + 1;
                state.doc.borrow_mut().add_sheet(format!("Sheet{next_num}"));
                state.selected.set((0, 0));
                    state.row_offset.set(0);
                state.rebuild_grid();
                (state.on_update)();
            });
            self.sheet_bar.append(&add_sheet);
        }

        let eval = self.doc.borrow().evaluate();
        let (sel_r, sel_c) = self.selected.get();
        let sel_r = sel_r.min(eval.row_count.saturating_sub(1));
        let sel_c = sel_c.min(eval.col_count.saturating_sub(1));
        self.selected.set((sel_r, sel_c));

        self.ref_lbl
            .set_text(&format!("{}{}", col_label(sel_c), sel_r + 1));
        let raw_sel = eval
            .rows
            .get(sel_r)
            .and_then(|r| r.get(sel_c))
            .cloned()
            .unwrap_or_default();
        self.fx_entry.set_text(&raw_sel);

        let grid = gtk::Grid::builder()
            .row_spacing(2)
            .column_spacing(2)
            .column_homogeneous(false)
            .build();

        // Column headers
        let corner = gtk::Label::new(Some("#"));
        corner.add_css_class("dim-label");
        corner.set_width_chars(4);
        grid.attach(&corner, 0, 0, 1, 1);

        let total_rows = eval.row_count;
        let vis_cols = eval.col_count.min(MAX_VISIBLE_COLS);
        let mut r_start = self.row_offset.get();
        if r_start >= total_rows {
            r_start = 0;
            self.row_offset.set(0);
        }
        let r_end = (r_start + MAX_VISIBLE_ROWS).min(total_rows);

        if total_rows > MAX_VISIBLE_ROWS {
            let sep = gtk::Separator::new(gtk::Orientation::Vertical);
            self.sheet_bar.append(&sep);

            let prev_btn = gtk::Button::with_label("◀");
            prev_btn.add_css_class("flat");
            prev_btn.set_sensitive(r_start > 0);
            let st_p = self.clone();
            prev_btn.connect_clicked(move |_| {
                let cur = st_p.row_offset.get();
                st_p.row_offset.set(cur.saturating_sub(MAX_VISIBLE_ROWS));
                st_p.rebuild_grid();
            });
            self.sheet_bar.append(&prev_btn);

            let rng_lbl = gtk::Label::new(Some(&format!("Rows {}–{} / {}", r_start + 1, r_end, total_rows)));
            rng_lbl.add_css_class("dim-label");
            self.sheet_bar.append(&rng_lbl);

            let next_btn = gtk::Button::with_label("▶");
            next_btn.add_css_class("flat");
            next_btn.set_sensitive(r_end < total_rows);
            let st_n = self.clone();
            next_btn.connect_clicked(move |_| {
                let cur = st_n.row_offset.get();
                if cur + MAX_VISIBLE_ROWS < total_rows {
                    st_n.row_offset.set(cur + MAX_VISIBLE_ROWS);
                    st_n.rebuild_grid();
                }
            });
            self.sheet_bar.append(&next_btn);
        }

        for c in 0..vis_cols {
            let lbl = gtk::Label::new(Some(&col_label(c)));
            lbl.add_css_class("heading");
            lbl.set_hexpand(true);
            grid.attach(&lbl, (c + 1) as i32, 0, 1, 1);
        }

        for (vis_idx, r) in (r_start..r_end).enumerate() {
            let row_hdr = gtk::Label::new(Some(&(r + 1).to_string()));
            row_hdr.add_css_class("dim-label");
            row_hdr.set_width_chars(4);
            grid.attach(&row_hdr, 0, (vis_idx + 1) as i32, 1, 1);

            for c in 0..vis_cols {
                let display_val = eval
                    .evaluated
                    .get(r)
                    .and_then(|row| row.get(c))
                    .map(|s| s.as_str())
                    .unwrap_or("");
                let raw_val = eval
                    .rows
                    .get(r)
                    .and_then(|row| row.get(c))
                    .map(|s| s.as_str())
                    .unwrap_or("");

                let btn = gtk::Button::with_label(if display_val.is_empty() {
                    " "
                } else {
                    display_val
                });
                btn.set_hexpand(true);
                if r == sel_r && c == sel_c {
                    btn.add_css_class("suggested-action");
                } else if r == 0 || raw_val.starts_with('=') {
                    btn.add_css_class("accent");
                } else {
                    btn.add_css_class("flat");
                }

                let state = self.clone();
                btn.connect_clicked(move |_| {
                    state.selected.set((r, c));
                    state.rebuild_grid();
                    (state.on_update)();
                });

                grid.attach(&btn, (c + 1) as i32, (vis_idx + 1) as i32, 1, 1);
            }
        }

        self.scroller.set_child(Some(&grid));
    }

    pub fn load_from_path(&self, path: &Path) -> Result<String, String> {
        let title = path
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "Sheet.xlsx".into());
        let is_csv = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("csv"));

        let doc = if is_csv {
            let text = std::fs::read_to_string(path).map_err(|e| format!("Read CSV failed: {e}"))?;
            GridDocument::from_csv(&title, &text)
        } else {
            let bytes = std::fs::read(path).map_err(|e| format!("Read XLSX failed: {e}"))?;
            GridDocument::open_xlsx_bytes(&bytes, &title)?
        };

        *self.doc.borrow_mut() = doc;
        self.selected.set((0, 0));
        self.row_offset.set(0);
        self.rebuild_grid();
        (self.on_update)();
        Ok(title)
    }

    pub fn save_to_path(&self, path: &Path) -> Result<(), String> {
        let is_csv = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("csv"));

        let guard = self.doc.borrow();
        if is_csv {
            let mut out = String::new();
            for row in &guard.rows {
                let escaped: Vec<String> = row
                    .iter()
                    .map(|c| {
                        if c.contains(',') || c.contains('"') {
                            format!("\"{}\"", c.replace('"', "\"\""))
                        } else {
                            c.clone()
                        }
                    })
                    .collect();
                out.push_str(&escaped.join(","));
                out.push('\n');
            }
            std::fs::write(path, out).map_err(|e| format!("Write CSV failed: {e}"))
        } else {
            let bytes = guard.to_xlsx_bytes()?;
            std::fs::write(path, bytes).map_err(|e| format!("Write XLSX failed: {e}"))
        }
    }

    pub fn build_sidebar(&self) -> gtk::ScrolledWindow {
        let eval = self.doc.borrow().evaluate();
        let (sheets, active) = {
            let mut guard = self.doc.borrow_mut();
            guard.sync_active_sheet();
            (
                guard.sheets.iter().map(|s| s.name.clone()).collect::<Vec<_>>(),
                guard.active_sheet,
            )
        };
        let formula_count = eval
            .rows
            .iter()
            .flatten()
            .filter(|c| c.trim_start().starts_with('='))
            .count();

        let nav = gtk::ListBox::new();
        nav.add_css_class("navigation-sidebar");

        for (idx, name) in sheets.iter().enumerate() {
            let marker = if idx == active { "● " } else { "○ " };
            let row = gtk::ListBoxRow::new();
            row.set_widget_name(&idx.to_string());
            let lbl = gtk::Label::builder()
                .label(format!("{marker}{name}"))
                .xalign(0.0)
                .margin_top(6)
                .margin_bottom(6)
                .margin_start(10)
                .margin_end(10)
                .build();
            row.set_child(Some(&lbl));
            nav.append(&row);
        }

        let state = self.clone();
        nav.connect_row_activated(move |_, row| {
            if let Ok(idx) = row.widget_name().parse::<usize>() {
                state.doc.borrow_mut().switch_sheet(idx);
                state.selected.set((0, 0));
                    state.row_offset.set(0);
                state.rebuild_grid();
                (state.on_update)();
            }
        });

        for item in [
            format!("Grid: {} rows × {} cols", eval.row_count, eval.col_count),
            format!("Active formulas: {formula_count}"),
        ] {
            let lbl = gtk::Label::builder()
                .label(item)
                .xalign(0.0)
                .margin_top(6)
                .margin_bottom(6)
                .margin_start(10)
                .margin_end(10)
                .build();
            lbl.add_css_class("dim-label");
            nav.append(&lbl);
        }
        gtk::ScrolledWindow::builder().vexpand(true).child(&nav).build()
    }

    pub fn build_inspector(&self) -> adw::PreferencesGroup {
        let eval = self.doc.borrow().evaluate();
        let (r, c) = self.selected.get();
        let cell_ref = format!("{}{}", col_label(c), r + 1);
        let raw = eval
            .rows
            .get(r)
            .and_then(|row| row.get(c))
            .cloned()
            .unwrap_or_default();
        let val = eval
            .evaluated
            .get(r)
            .and_then(|row| row.get(c))
            .cloned()
            .unwrap_or_default();

        let group = adw::PreferencesGroup::builder()
            .title("LibGrid Inspector")
            .margin_top(12)
            .margin_bottom(12)
            .margin_start(12)
            .margin_end(12)
            .build();
        group.add(
            &adw::ActionRow::builder()
                .title("Active Cell")
                .subtitle(cell_ref)
                .build(),
        );
        group.add(
            &adw::ActionRow::builder()
                .title("Formula / Raw")
                .subtitle(if raw.is_empty() {
                    "(empty)".into()
                } else {
                    gtk::glib::markup_escape_text(&raw)
                })
                .build(),
        );
        group.add(
            &adw::ActionRow::builder()
                .title("Evaluated Value")
                .subtitle(if val.is_empty() {
                    "(empty)".into()
                } else {
                    gtk::glib::markup_escape_text(&val)
                })
                .build(),
        );
        group.add(
            &adw::ActionRow::builder()
                .title("Supported Calc")
                .subtitle("=SUM, =AVERAGE, =MIN, =MAX, =COUNT, + - * /")
                .build(),
        );
        group
    }
}
