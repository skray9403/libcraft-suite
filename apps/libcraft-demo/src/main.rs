use std::cell::{Cell, RefCell};
use std::rc::Rc;

use libcraft_core::pdf::PdfDocument;
use libcraft_core::{CraftAppKind, commands_for, render_preview_rgba8};
use libcraft_gtk::adw::prelude::*;
use libcraft_gtk::canvas::TextureCanvas;
use libcraft_gtk::dialogs::{
    open_file_dialog, present_about_dialog, present_preferences_dialog, save_file_dialog,
};
use libcraft_gtk::icons::symbolic_for_command;
use libcraft_gtk::menubar::{MenuPlacement, default_suite_menus};
use libcraft_gtk::palette::{CommandEntry, present_command_palette};
use libcraft_gtk::shell::{LibCraftShell, ShellConfig};
use libcraft_gtk::{adw, gtk};

const APP_ID: &str = "io.github.skray9403.LibCraftFedora";

#[derive(Clone, Copy)]
struct AppMeta {
    kind: CraftAppKind,
    name: &'static str,
    doc_title: &'static str,
    subtitle: &'static str,
    accent_rgb: [u8; 3],
    sidebar_items: &'static [&'static str],
    inspector_rows: &'static [(&'static str, &'static str)],
    toolbar_cmds: &'static [&'static str],
}

const APPS: [AppMeta; 4] = [
    AppMeta {
        kind: CraftAppKind::LibPDF,
        name: "LibPDF",
        doc_title: "No PDF Open (Press Ctrl+O)",
        subtitle: "hayro Pure-Rust PDF Engine",
        accent_rgb: [0xD9, 0x30, 0x25],
        sidebar_items: &["Open a .pdf file via Ctrl+O"],
        inspector_rows: &[("Engine", "hayro 0.7 (CPU RGBA)"), ("Status", "Ready to open .pdf")],
        toolbar_cmds: &["file.open", "view.zoomIn", "view.zoomOut", "view.zoomReset", "file.print"],
    },
    AppMeta {
        kind: CraftAppKind::LibWord,
        name: "LibWord",
        doc_title: "Open Studio Handbook",
        subtitle: "Saved · .docx · vello_cpu",
        accent_rgb: [0x1A, 0x73, 0xE8],
        sidebar_items: &["1. Open Studio Handbook", "   Why share a studio?", "   What we agree on", "2. Membership"],
        inspector_rows: &[("Style", "Body Text · 12 pt"), ("Margins", "2.54 cm"), ("Words", "1,428")],
        toolbar_cmds: &["file.open", "file.save", "edit.undo", "edit.redo", "format.bold", "format.italic", "format.underline"],
    },
    AppMeta {
        kind: CraftAppKind::LibGrid,
        name: "LibGrid",
        doc_title: "Q4_Budget_2026.xlsx",
        subtitle: "3 Sheets · Calc Engine",
        accent_rgb: [0x18, 0x80, 0x38],
        sidebar_items: &["Sheet 1 · Q4 Budget", "Sheet 2 · Summary", "Sheet 3 · Charts"],
        inspector_rows: &[("Active Cell", "C4 (=SUM(C2:C3))"), ("Number Format", "Currency ($)"), ("Freeze", "Row 1")],
        toolbar_cmds: &["file.open", "file.save", "edit.undo", "edit.redo", "format.bold"],
    },
    AppMeta {
        kind: CraftAppKind::LibFig,
        name: "LibFig",
        doc_title: "Mobile App UI.figcraft",
        subtitle: "2 Artboards · tiny-skia",
        accent_rgb: [0x84, 0x30, 0xCE],
        sidebar_items: &["# Home Screen (390×620)", "  ▭ Top App Bar", "  ▭ Hero Feature Card", "  ▭ Primary Pill CTA"],
        inspector_rows: &[("Auto Layout", "Vertical · 12 px gap"), ("Corner Radius", "16 px"), ("Export", "PNG 2× / SVG")],
        toolbar_cmds: &["file.open", "file.save", "edit.undo", "edit.redo", "view.zoomIn", "view.zoomOut"],
    },
];

struct LoadedPdf {
    filename: String,
    doc: PdfDocument,
    current_page: usize,
}

fn main() -> gtk::glib::ExitCode {
    let app = adw::Application::builder().application_id(APP_ID).build();

    app.connect_activate(|app| {
        let active_idx = Rc::new(Cell::new(0_usize));
        let loaded_pdf: Rc<RefCell<Option<LoadedPdf>>> = Rc::new(RefCell::new(None));

        let shell = LibCraftShell::new(
            app,
            ShellConfig {
                app_name: "LibCraft Suite".into(),
                title: APPS[0].doc_title.into(),
                subtitle: APPS[0].subtitle.into(),
                default_width: 1320,
                default_height: 840,
                menu_placement: MenuPlacement::GlobalTopBar,
                menus: default_suite_menus(),
            },
        );

        let app_names: Vec<&str> = APPS.iter().map(|a| a.name).collect();
        let switcher = gtk::DropDown::from_strings(&app_names);
        switcher.set_tooltip_text(Some("Switch LibCraft App"));
        shell.header_bar.pack_start(&switcher);

        let format_bar = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(4)
            .margin_top(4)
            .margin_bottom(4)
            .margin_start(10)
            .margin_end(10)
            .build();
        format_bar.add_css_class("toolbar");
        shell.add_top_toolbar(&format_bar);

        let canvas = TextureCanvas::new("LibCraft Engine Canvas");
        let content_stack = gtk::Stack::new();
        content_stack.add_named(canvas.widget(), Some("canvas"));
        content_stack.add_named(&build_grid_view(), Some("grid"));

        let tab_page = shell.tab_view.append(&content_stack);
        tab_page.set_title(APPS[0].doc_title);

        let render_pdf_page_ui: Rc<dyn Fn(usize)> = {
            let loaded_pdf = Rc::clone(&loaded_pdf);
            let canvas = canvas.clone();
            let window_title = shell.window_title.clone();
            let right_split = shell.right_split.clone();
            let toast_overlay = shell.toast_overlay.clone();
            Rc::new(move |page_idx: usize| {
                let mut guard = loaded_pdf.borrow_mut();
                let Some(state) = guard.as_mut() else { return };
                let total = state.doc.page_count();
                if page_idx >= total {
                    return;
                }
                state.current_page = page_idx;
                match state.doc.render_page(page_idx, 1.75) {
                    Ok(rendered) => {
                        let m = canvas.set_rgba8(rendered.width as i32, rendered.height as i32, rendered.rgba);
                        window_title.set_title(&state.filename);
                        window_title.set_subtitle(&format!("Page {} of {} · hayro", page_idx + 1, total));

                        let group = adw::PreferencesGroup::builder()
                            .title("LibPDF Inspector")
                            .margin_top(12)
                            .margin_bottom(12)
                            .margin_start(12)
                            .margin_end(12)
                            .build();
                        group.add(&adw::ActionRow::builder().title("Page").subtitle(format!("{} / {}", page_idx + 1, total)).build());
                        group.add(&adw::ActionRow::builder().title("Raster Size").subtitle(format!("{} × {} px", rendered.width, rendered.height)).build());
                        group.add(&adw::ActionRow::builder().title("GPU Upload").subtitle(format!("{:.2} ms", m.upload_duration.as_secs_f64() * 1000.0)).build());
                        right_split.set_sidebar(Some(&group));
                    }
                    Err(e) => {
                        toast_overlay.add_toast(adw::Toast::new(&format!("Render error: {e}")));
                    }
                }
            })
        };

        let rebuild_pdf_sidebar: Rc<dyn Fn()> = {
            let loaded_pdf = Rc::clone(&loaded_pdf);
            let left_split = shell.left_split.clone();
            let render_pdf_page_ui = Rc::clone(&render_pdf_page_ui);
            Rc::new(move || {
                let guard = loaded_pdf.borrow();
                let Some(state) = guard.as_ref() else { return };
                let total = state.doc.page_count();
                let nav = gtk::ListBox::new();
                nav.add_css_class("navigation-sidebar");
                for i in 0..total {
                    let row = gtk::ListBoxRow::new();
                    let lbl = gtk::Label::builder()
                        .label(format!("Page {}", i + 1))
                        .xalign(0.0)
                        .margin_top(6)
                        .margin_bottom(6)
                        .margin_start(10)
                        .margin_end(10)
                        .build();
                    row.set_child(Some(&lbl));
                    nav.append(&row);
                }
                let render_cb = Rc::clone(&render_pdf_page_ui);
                nav.connect_row_activated(move |_, row| {
                    let idx = row.index().max(0) as usize;
                    render_cb(idx);
                });
                let scroller = gtk::ScrolledWindow::builder().vexpand(true).child(&nav).build();
                left_split.set_sidebar(Some(&scroller));
            })
        };

        let open_pdf_action: Rc<dyn Fn()> = {
            let win = shell.window.clone();
            let loaded_pdf = Rc::clone(&loaded_pdf);
            let toast_overlay = shell.toast_overlay.clone();
            let tab_page = tab_page.clone();
            let content_stack = content_stack.clone();
            let switcher = switcher.clone();
            let render_pdf_page_ui = Rc::clone(&render_pdf_page_ui);
            let rebuild_pdf_sidebar = Rc::clone(&rebuild_pdf_sidebar);
            Rc::new(move || {
                let loaded_pdf = Rc::clone(&loaded_pdf);
                let toast_overlay = toast_overlay.clone();
                let tab_page = tab_page.clone();
                let content_stack = content_stack.clone();
                let switcher = switcher.clone();
                let render_pdf_page_ui = Rc::clone(&render_pdf_page_ui);
                let rebuild_pdf_sidebar = Rc::clone(&rebuild_pdf_sidebar);
                open_file_dialog(&win, "Open PDF Document", move |path| {
                    match PdfDocument::open_file(&path) {
                        Ok(doc) => {
                            let filename = path
                                .file_name()
                                .map(|s| s.to_string_lossy().to_string())
                                .unwrap_or_else(|| "Document.pdf".into());
                            let count = doc.page_count();
                            *loaded_pdf.borrow_mut() = Some(LoadedPdf {
                                filename: filename.clone(),
                                doc,
                                current_page: 0,
                            });
                            switcher.set_selected(0);
                            tab_page.set_title(&filename);
                            content_stack.set_visible_child_name("canvas");
                            rebuild_pdf_sidebar();
                            render_pdf_page_ui(0);
                            toast_overlay.add_toast(adw::Toast::new(&format!("Opened {filename} ({count} pages)")));
                        }
                        Err(err) => {
                            toast_overlay.add_toast(adw::Toast::new(&err));
                        }
                    }
                });
            })
        };

        let rebuild_app_view = {
            let window_title = shell.window_title.clone();
            let left_split = shell.left_split.clone();
            let right_split = shell.right_split.clone();
            let toast_overlay = shell.toast_overlay.clone();
            let format_bar = format_bar.clone();
            let canvas = canvas.clone();
            let content_stack = content_stack.clone();
            let tab_page = tab_page.clone();
            let open_pdf_action = Rc::clone(&open_pdf_action);
            let loaded_pdf = Rc::clone(&loaded_pdf);
            let rebuild_pdf_sidebar = Rc::clone(&rebuild_pdf_sidebar);
            let render_pdf_page_ui = Rc::clone(&render_pdf_page_ui);

            move |idx: usize| {
                let meta = APPS[idx];
                window_title.set_title(meta.doc_title);
                window_title.set_subtitle(meta.subtitle);
                tab_page.set_title(meta.doc_title);

                while let Some(child) = format_bar.first_child() {
                    format_bar.remove(&child);
                }
                for &cmd in meta.toolbar_cmds {
                    let btn = gtk::Button::builder()
                        .icon_name(symbolic_for_command(cmd))
                        .tooltip_text(cmd)
                        .build();
                    btn.add_css_class("flat");
                    if cmd == "file.open" {
                        let open_cb = Rc::clone(&open_pdf_action);
                        btn.connect_clicked(move |_| open_cb());
                    } else if cmd == "view.zoomIn" {
                        let c = canvas.clone();
                        btn.connect_clicked(move |_| { c.set_zoom(c.zoom() + 0.15); });
                    } else if cmd == "view.zoomOut" {
                        let c = canvas.clone();
                        btn.connect_clicked(move |_| { c.set_zoom(c.zoom() - 0.15); });
                    } else if cmd == "view.zoomReset" {
                        let c = canvas.clone();
                        btn.connect_clicked(move |_| { c.set_zoom(1.0); });
                    } else {
                        let toast_c = toast_overlay.clone();
                        btn.connect_clicked(move |_| {
                            toast_c.add_toast(adw::Toast::new(&format!("Ran {cmd}")));
                        });
                    }
                    format_bar.append(&btn);
                }

                if meta.kind == CraftAppKind::LibPDF && loaded_pdf.borrow().is_some() {
                    content_stack.set_visible_child_name("canvas");
                    rebuild_pdf_sidebar();
                    let cur = loaded_pdf.borrow().as_ref().map(|p| p.current_page).unwrap_or(0);
                    render_pdf_page_ui(cur);
                    return;
                }

                let nav = gtk::ListBox::new();
                nav.add_css_class("navigation-sidebar");
                for &item in meta.sidebar_items {
                    let lbl = gtk::Label::builder()
                        .label(item)
                        .xalign(0.0)
                        .margin_top(6)
                        .margin_bottom(6)
                        .margin_start(10)
                        .margin_end(10)
                        .build();
                    nav.append(&lbl);
                }
                left_split.set_sidebar(Some(&nav));

                let group = adw::PreferencesGroup::builder()
                    .title(format!("{} Inspector", meta.name))
                    .margin_top(12)
                    .margin_bottom(12)
                    .margin_start(12)
                    .margin_end(12)
                    .build();
                for &(k, v) in meta.inspector_rows {
                    group.add(&adw::ActionRow::builder().title(k).subtitle(v).build());
                }
                right_split.set_sidebar(Some(&group));

                if meta.kind == CraftAppKind::LibGrid {
                    content_stack.set_visible_child_name("grid");
                } else {
                    let rgba = render_preview_rgba8(680, 860, meta.accent_rgb);
                    let _ = canvas.set_rgba8(680, 860, rgba);
                    content_stack.set_visible_child_name("canvas");
                }
            }
        };

        rebuild_app_view(0);

        {
            let active_idx = Rc::clone(&active_idx);
            switcher.connect_selected_notify(move |dd| {
                let idx = (dd.selected() as usize).min(APPS.len() - 1);
                active_idx.set(idx);
                rebuild_app_view(idx);
            });
        }

        let win = shell.window.clone();
        let toast_overlay = shell.toast_overlay.clone();
        let add_action = |name: &str, cb: Box<dyn Fn()>| {
            let act = gtk::gio::SimpleAction::new(name, None);
            act.connect_activate(move |_, _| cb());
            win.add_action(&act);
        };

        {
            let open_cb = Rc::clone(&open_pdf_action);
            add_action("file-open", Box::new(move || open_cb()));
        }
        {
            let win_c = win.clone();
            let toast_c = toast_overlay.clone();
            add_action("file-save", Box::new(move || {
                let toast_c = toast_c.clone();
                save_file_dialog(&win_c, "Save Document", "document.pdf", move |path| {
                    toast_c.add_toast(adw::Toast::new(&format!("Saved {}", path.display())));
                });
            }));
        }
        {
            let win_c = win.clone();
            add_action("preferences", Box::new(move || present_preferences_dialog(&win_c, "LibCraft")));
        }
        {
            let win_c = win.clone();
            add_action("about", Box::new(move || {
                present_about_dialog(
                    &win_c,
                    "LibCraft Suite (Fedora)",
                    APP_ID,
                    env!("CARGO_PKG_VERSION"),
                    "Native GTK 4.14+ and libadwaita 1.5+ shell with real hayro PDF rendering.",
                );
            }));
        }
        {
            let win_c = win.clone();
            let toast_c = toast_overlay.clone();
            let active_idx = Rc::clone(&active_idx);
            add_action("command-palette", Box::new(move || {
                let toast_c = toast_c.clone();
                let meta = APPS[active_idx.get()];
                let cmds: Vec<CommandEntry> = commands_for(meta.kind)
                    .into_iter()
                    .map(|c| CommandEntry::new(c.id, c.title, c.category, None))
                    .collect();
                present_command_palette(&win_c, cmds, move |id| {
                    toast_c.add_toast(adw::Toast::new(&format!("Executed {id}")));
                });
            }));
        }
        {
            let left = shell.left_split.clone();
            add_action("toggle-left-sidebar", Box::new(move || left.set_show_sidebar(!left.shows_sidebar())));
        }
        {
            let right = shell.right_split.clone();
            add_action("toggle-right-sidebar", Box::new(move || right.set_show_sidebar(!right.shows_sidebar())));
        }
        {
            let c = canvas.clone();
            add_action("zoom-in", Box::new(move || { c.set_zoom(c.zoom() + 0.15); }));
        }
        {
            let c = canvas.clone();
            add_action("zoom-out", Box::new(move || { c.set_zoom(c.zoom() - 0.15); }));
        }
        {
            let c = canvas.clone();
            add_action("zoom-reset", Box::new(move || { c.set_zoom(1.0); }));
        }

        let quit_act = gtk::gio::SimpleAction::new("quit", None);
        let app_c = app.clone();
        quit_act.connect_activate(move |_, _| app_c.quit());
        app.add_action(&quit_act);

        app.set_accels_for_action("app.quit", &["<Primary>q"]);
        app.set_accels_for_action("win.file-open", &["<Primary>o"]);
        app.set_accels_for_action("win.file-save", &["<Primary>s"]);
        app.set_accels_for_action("win.command-palette", &["<Primary>k"]);
        app.set_accels_for_action("win.preferences", &["<Primary>comma"]);
        app.set_accels_for_action("win.toggle-left-sidebar", &["F9"]);

        shell.window.present();
    });

    app.run()
}

fn build_grid_view() -> gtk::Box {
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
    let ref_lbl = gtk::Label::new(Some("C4"));
    ref_lbl.add_css_class("heading");
    let fx_entry = gtk::Entry::builder().text("=SUM(C2:C3)").hexpand(true).build();
    fx_row.append(&ref_lbl);
    fx_row.append(&fx_entry);
    root.append(&fx_row);

    let grid = gtk::Grid::builder().row_spacing(1).column_spacing(1).column_homogeneous(true).build();
    let rows = [
        ["Category", "Owner", "Q4 Budget", "Status"],
        ["Cloud CI", "Infra", "$1,200", "On Track"],
        ["Design Ops", "Studio", "$2,400", "Active"],
        ["Total", "All", "$3,600", "Under Budget"],
    ];
    for (r, cols) in rows.iter().enumerate() {
        for (c, val) in cols.iter().enumerate() {
            let cell = gtk::Button::with_label(val);
            cell.add_css_class(if r == 0 || r == 3 { "suggested-action" } else { "flat" });
            let ref_lbl = ref_lbl.clone();
            let fx_entry = fx_entry.clone();
            let cell_ref = format!("{}{}", (b'A' + c as u8) as char, r + 1);
            let val_s = (*val).to_string();
            cell.connect_clicked(move |_| {
                ref_lbl.set_text(&cell_ref);
                fx_entry.set_text(if cell_ref == "C4" { "=SUM(C2:C3)" } else { &val_s });
            });
            grid.attach(&cell, c as i32, r as i32, 1, 1);
        }
    }

    let scroller = gtk::ScrolledWindow::builder().vexpand(true).child(&grid).build();
    root.append(&scroller);
    root
}
