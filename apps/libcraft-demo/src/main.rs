mod fig_view;
mod grid_view;
mod word_view;

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use fig_view::FigViewState;
use grid_view::GridViewState;
use libcraft_core::pdf::PdfDocument;
use libcraft_core::word::{ParagraphStyle, WordDocument};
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
use word_view::WordViewState;

const APP_ID: &str = "io.github.skray9403.LibCraftFedora";

#[derive(Clone, Copy)]
struct AppMeta {
    kind: CraftAppKind,
    name: &'static str,
    doc_title: &'static str,
    subtitle: &'static str,
    accent_rgb: [u8; 3],
    toolbar_cmds: &'static [&'static str],
}

const APPS: [AppMeta; 4] = [
    AppMeta {
        kind: CraftAppKind::LibPDF,
        name: "LibPDF",
        doc_title: "No PDF Open (Press Ctrl+O)",
        subtitle: "hayro Pure-Rust PDF Engine",
        accent_rgb: [0xD9, 0x30, 0x25],
        toolbar_cmds: &[
            "file.open",
            "view.zoomIn",
            "view.zoomOut",
            "view.zoomReset",
            "file.print",
        ],
    },
    AppMeta {
        kind: CraftAppKind::LibWord,
        name: "LibWord",
        doc_title: "Open Studio Handbook.docx",
        subtitle: "OOXML .docx · Pango Rich Text",
        accent_rgb: [0x1A, 0x73, 0xE8],
        toolbar_cmds: &[
            "file.open",
            "file.save",
            "edit.undo",
            "edit.redo",
            "format.bold",
            "format.italic",
            "format.underline",
        ],
    },
    AppMeta {
        kind: CraftAppKind::LibGrid,
        name: "LibGrid",
        doc_title: "Q4_Budget_2026.xlsx",
        subtitle: "XLSX/CSV · Live Calc Engine",
        accent_rgb: [0x18, 0x80, 0x38],
        toolbar_cmds: &["file.open", "file.save"],
    },
    AppMeta {
        kind: CraftAppKind::LibFig,
        name: "LibFig",
        doc_title: "Mobile App UI.figcraft",
        subtitle: "tiny-skia Vector Artboard",
        accent_rgb: [0x84, 0x30, 0xCE],
        toolbar_cmds: &[
            "file.open",
            "file.save",
            "view.zoomIn",
            "view.zoomOut",
            "view.zoomReset",
        ],
    },
];

struct LoadedPdf {
    filename: String,
    doc: PdfDocument,
    current_page: usize,
}

fn main() -> gtk::glib::ExitCode {
    let app = adw::Application::builder()
        .application_id(APP_ID)
        .flags(gtk::gio::ApplicationFlags::HANDLES_OPEN)
        .build();

    let state_slot: Rc<
        RefCell<Option<(adw::ApplicationWindow, Rc<dyn Fn(&std::path::Path)>)>>,
    > = Rc::new(RefCell::new(None));

    {
        let state_slot = Rc::clone(&state_slot);
        app.connect_activate(move |app| {
            let mut guard = state_slot.borrow_mut();
            let (win, _) = guard.get_or_insert_with(|| build_window(app));
            win.present();
        });
    }

    {
        let state_slot = Rc::clone(&state_slot);
        app.connect_open(move |app, files, _| {
            let mut guard = state_slot.borrow_mut();
            let (win, open_fn) = guard.get_or_insert_with(|| build_window(app));
            win.present();
            if let Some(path) = files.iter().find_map(|f| f.path()) {
                open_fn(&path);
            }
        });
    }

    app.run()
}

fn build_window(app: &adw::Application) -> (adw::ApplicationWindow, Rc<dyn Fn(&std::path::Path)>) {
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

        let tab_page = shell.tab_view.append(&content_stack);
        tab_page.set_title(APPS[0].doc_title);

        let word_refresh_slot: Rc<RefCell<Option<Rc<dyn Fn()>>>> = Rc::new(RefCell::new(None));
        let word_state = WordViewState::new({
            let slot = Rc::clone(&word_refresh_slot);
            Rc::new(move || {
                if let Some(cb) = slot.borrow().as_ref() {
                    cb();
                }
            })
        });
        content_stack.add_named(&word_state.root, Some("word"));

        let grid_refresh_slot: Rc<RefCell<Option<Rc<dyn Fn()>>>> = Rc::new(RefCell::new(None));
        let grid_state = GridViewState::new({
            let slot = Rc::clone(&grid_refresh_slot);
            Rc::new(move || {
                if let Some(cb) = slot.borrow().as_ref() {
                    cb();
                }
            })
        });
        content_stack.add_named(&grid_state.root, Some("grid"));

        let fig_state = FigViewState::new();

        {
            let active_idx = Rc::clone(&active_idx);
            let word_state = word_state.clone();
            let left_split = shell.left_split.clone();
            let right_split = shell.right_split.clone();
            *word_refresh_slot.borrow_mut() = Some(Rc::new(move || {
                if APPS[active_idx.get()].kind == CraftAppKind::LibWord {
                    left_split.set_sidebar(Some(&word_state.build_sidebar()));
                    right_split.set_sidebar(Some(&word_state.build_inspector()));
                }
            }));
        }
        {
            let active_idx = Rc::clone(&active_idx);
            let grid_state = grid_state.clone();
            let left_split = shell.left_split.clone();
            let right_split = shell.right_split.clone();
            *grid_refresh_slot.borrow_mut() = Some(Rc::new(move || {
                if APPS[active_idx.get()].kind == CraftAppKind::LibGrid {
                    left_split.set_sidebar(Some(&grid_state.build_sidebar()));
                    right_split.set_sidebar(Some(&grid_state.build_inspector()));
                }
            }));
        }

        let render_pdf_page_ui: Rc<dyn Fn(usize)> = {
            let loaded_pdf = Rc::clone(&loaded_pdf);
            let canvas = canvas.clone();
            let window_title = shell.window_title.clone();
            let right_split = shell.right_split.clone();
            let toast_overlay = shell.toast_overlay.clone();
            Rc::new(move |page_idx: usize| {
                let mut guard = loaded_pdf.borrow_mut();
                let Some(state) = guard.as_mut() else {
                    return;
                };
                let total = state.doc.page_count();
                if page_idx >= total {
                    return;
                }
                state.current_page = page_idx;
                match state.doc.render_page(page_idx, 1.75) {
                    Ok(rendered) => {
                        let m = canvas.set_rgba8(
                            rendered.width as i32,
                            rendered.height as i32,
                            rendered.rgba,
                        );
                        window_title.set_title(&state.filename);
                        window_title.set_subtitle(&format!(
                            "Page {} of {} · hayro",
                            page_idx + 1,
                            total
                        ));

                        let group = adw::PreferencesGroup::builder()
                            .title("LibPDF Inspector")
                            .margin_top(12)
                            .margin_bottom(12)
                            .margin_start(12)
                            .margin_end(12)
                            .build();
                        group.add(
                            &adw::ActionRow::builder()
                                .title("Page")
                                .subtitle(format!("{} / {}", page_idx + 1, total))
                                .build(),
                        );
                        group.add(
                            &adw::ActionRow::builder()
                                .title("Raster Size")
                                .subtitle(format!("{} × {} px", rendered.width, rendered.height))
                                .build(),
                        );
                        group.add(
                            &adw::ActionRow::builder()
                                .title("GPU Upload")
                                .subtitle(format!(
                                    "{:.2} ms",
                                    m.upload_duration.as_secs_f64() * 1000.0
                                ))
                                .build(),
                        );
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
                let Some(state) = guard.as_ref() else {
                    return;
                };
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
                let scroller = gtk::ScrolledWindow::builder()
                    .vexpand(true)
                    .child(&nav)
                    .build();
                left_split.set_sidebar(Some(&scroller));
            })
        };

        let render_fig_ui: Rc<dyn Fn()> = {
            let fig_state = fig_state.clone();
            let canvas = canvas.clone();
            let window_title = shell.window_title.clone();
            let tab_page = tab_page.clone();
            let right_split = shell.right_split.clone();
            let toast_overlay = shell.toast_overlay.clone();
            Rc::new(move || {
                let title = fig_state.scene.borrow().title.clone();
                let count = fig_state.scene.borrow().nodes.len();
                window_title.set_title(&title);
                window_title.set_subtitle(&format!("{count} layers · tiny-skia"));
                tab_page.set_title(&title);

                match fig_state.render_to_canvas(&canvas) {
                    Ok((_, _, ms)) => {
                        right_split.set_sidebar(Some(&fig_state.build_inspector(Some(ms))));
                    }
                    Err(e) => {
                        toast_overlay.add_toast(adw::Toast::new(&format!("Fig render error: {e}")));
                        right_split.set_sidebar(Some(&fig_state.build_inspector(None)));
                    }
                }
            })
        };

        let rebuild_fig_sidebar: Rc<dyn Fn()> = {
            let fig_state = fig_state.clone();
            let left_split = shell.left_split.clone();
            let render_fig_ui = Rc::clone(&render_fig_ui);
            Rc::new(move || {
                let sidebar = fig_state.build_sidebar(Rc::clone(&render_fig_ui));
                left_split.set_sidebar(Some(&sidebar));
            })
        };

        let open_path_for_kind: Rc<dyn Fn(CraftAppKind, &std::path::Path)> = {
            let loaded_pdf = Rc::clone(&loaded_pdf);
            let word_state = word_state.clone();
            let grid_state = grid_state.clone();
            let fig_state = fig_state.clone();
            let toast_overlay = shell.toast_overlay.clone();
            let tab_page = tab_page.clone();
            let window_title = shell.window_title.clone();
            let content_stack = content_stack.clone();
            let left_split = shell.left_split.clone();
            let right_split = shell.right_split.clone();
            let render_pdf_page_ui = Rc::clone(&render_pdf_page_ui);
            let rebuild_pdf_sidebar = Rc::clone(&rebuild_pdf_sidebar);
            let render_fig_ui = Rc::clone(&render_fig_ui);
            let rebuild_fig_sidebar = Rc::clone(&rebuild_fig_sidebar);

            Rc::new(move |kind: CraftAppKind, path: &std::path::Path| match kind {
                CraftAppKind::LibPDF => match PdfDocument::open_file(path) {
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
                        tab_page.set_title(&filename);
                        content_stack.set_visible_child_name("canvas");
                        rebuild_pdf_sidebar();
                        render_pdf_page_ui(0);
                        toast_overlay.add_toast(adw::Toast::new(&format!(
                            "Opened {filename} ({count} pages)"
                        )));
                    }
                    Err(err) => toast_overlay.add_toast(adw::Toast::new(&err)),
                },
                CraftAppKind::LibWord => match WordDocument::open_file(path) {
                    Ok(doc) => {
                        let title = doc.title.clone();
                        word_state.load_document(&doc);
                        tab_page.set_title(&title);
                        window_title.set_title(&title);
                        content_stack.set_visible_child_name("word");
                        left_split.set_sidebar(Some(&word_state.build_sidebar()));
                        right_split.set_sidebar(Some(&word_state.build_inspector()));
                        toast_overlay.add_toast(adw::Toast::new(&format!("Opened {title}")));
                    }
                    Err(err) => toast_overlay.add_toast(adw::Toast::new(&err)),
                },
                CraftAppKind::LibGrid => match grid_state.load_from_path(path) {
                    Ok(title) => {
                        tab_page.set_title(&title);
                        window_title.set_title(&title);
                        content_stack.set_visible_child_name("grid");
                        left_split.set_sidebar(Some(&grid_state.build_sidebar()));
                        right_split.set_sidebar(Some(&grid_state.build_inspector()));
                        toast_overlay.add_toast(adw::Toast::new(&format!("Opened {title}")));
                    }
                    Err(err) => toast_overlay.add_toast(adw::Toast::new(&err)),
                },
                CraftAppKind::LibFig => match fig_state.load_from_path(path) {
                    Ok(title) => {
                        content_stack.set_visible_child_name("canvas");
                        rebuild_fig_sidebar();
                        render_fig_ui();
                        toast_overlay.add_toast(adw::Toast::new(&format!("Opened {title}")));
                    }
                    Err(err) => toast_overlay.add_toast(adw::Toast::new(&err)),
                },
            })
        };

        let open_active_action: Rc<dyn Fn()> = {
            let win = shell.window.clone();
            let active_idx = Rc::clone(&active_idx);
            let open_path_for_kind = Rc::clone(&open_path_for_kind);

            Rc::new(move || {
                let kind = APPS[active_idx.get()].kind;
                let dialog_title = match kind {
                    CraftAppKind::LibPDF => "Open PDF Document",
                    CraftAppKind::LibWord => "Open Word Document (.docx)",
                    CraftAppKind::LibGrid => "Open Spreadsheet (.xlsx / .csv)",
                    CraftAppKind::LibFig => "Open Design (.figcraft)",
                };
                let open_path_for_kind = Rc::clone(&open_path_for_kind);
                open_file_dialog(&win, dialog_title, move |path| {
                    open_path_for_kind(kind, &path);
                });
            })
        };

        let save_active_action: Rc<dyn Fn()> = {
            let win = shell.window.clone();
            let active_idx = Rc::clone(&active_idx);
            let word_state = word_state.clone();
            let grid_state = grid_state.clone();
            let fig_state = fig_state.clone();
            let toast_overlay = shell.toast_overlay.clone();
            Rc::new(move || {
                let kind = APPS[active_idx.get()].kind;
                let (dialog_title, default_name) = match kind {
                    CraftAppKind::LibWord => ("Save Word Document", word_state.doc_title.borrow().clone()),
                    CraftAppKind::LibGrid => ("Save Spreadsheet", grid_state.doc.borrow().title.clone()),
                    CraftAppKind::LibPDF => ("Save PDF", "document.pdf".into()),
                    CraftAppKind::LibFig => ("Export PNG", "artboard.png".into()),
                };
                let word_state = word_state.clone();
                let grid_state = grid_state.clone();
                let fig_state = fig_state.clone();
                let toast_overlay = toast_overlay.clone();
                save_file_dialog(&win, dialog_title, &default_name, move |path| {
                    let res = match kind {
                        CraftAppKind::LibWord => word_state.save_to_path(&path),
                        CraftAppKind::LibGrid => grid_state.save_to_path(&path),
                        CraftAppKind::LibFig => fig_state.export_png_to_path(&path),
                        _ => Ok(()),
                    };
                    match res {
                        Ok(()) => toast_overlay
                            .add_toast(adw::Toast::new(&format!("Saved {}", path.display()))),
                        Err(e) => toast_overlay.add_toast(adw::Toast::new(&e)),
                    }
                });
            })
        };

        let run_command: Rc<dyn Fn(&str)> = {
            let active_idx = Rc::clone(&active_idx);
            let open_active_action = Rc::clone(&open_active_action);
            let save_active_action = Rc::clone(&save_active_action);
            let word_state = word_state.clone();
            let fig_state = fig_state.clone();
            let canvas = canvas.clone();
            let render_fig_ui = Rc::clone(&render_fig_ui);
            let toast_overlay = shell.toast_overlay.clone();
            Rc::new(move |cmd: &str| {
                let kind = APPS[active_idx.get()].kind;
                match cmd {
                    "file.open" => open_active_action(),
                    "file.save" => save_active_action(),
                    "edit.undo" if kind == CraftAppKind::LibWord => word_state.undo(),
                    "edit.redo" if kind == CraftAppKind::LibWord => word_state.redo(),
                    "format.bold" if kind == CraftAppKind::LibWord => word_state.toggle_tag("bold"),
                    "format.italic" if kind == CraftAppKind::LibWord => {
                        word_state.toggle_tag("italic")
                    }
                    "format.underline" if kind == CraftAppKind::LibWord => {
                        word_state.toggle_tag("underline")
                    }
                    "view.zoomIn" => {
                        if kind == CraftAppKind::LibFig {
                            fig_state.zoom_by(0.25);
                            render_fig_ui();
                        } else {
                            canvas.set_zoom(canvas.zoom() + 0.15);
                        }
                    }
                    "view.zoomOut" => {
                        if kind == CraftAppKind::LibFig {
                            fig_state.zoom_by(-0.25);
                            render_fig_ui();
                        } else {
                            canvas.set_zoom(canvas.zoom() - 0.15);
                        }
                    }
                    "view.zoomReset" => {
                        if kind == CraftAppKind::LibFig {
                            fig_state.reset_zoom();
                            render_fig_ui();
                        } else {
                            canvas.set_zoom(1.0);
                        }
                    }
                    _ => {
                        toast_overlay.add_toast(adw::Toast::new(&format!("Executed {cmd}")));
                    }
                }
            })
        };

        let rebuild_app_view: Rc<dyn Fn(usize)> = {
            let window_title = shell.window_title.clone();
            let left_split = shell.left_split.clone();
            let right_split = shell.right_split.clone();
            let format_bar = format_bar.clone();
            let canvas = canvas.clone();
            let content_stack = content_stack.clone();
            let tab_page = tab_page.clone();
            let loaded_pdf = Rc::clone(&loaded_pdf);
            let rebuild_pdf_sidebar = Rc::clone(&rebuild_pdf_sidebar);
            let render_pdf_page_ui = Rc::clone(&render_pdf_page_ui);
            let word_state = word_state.clone();
            let grid_state = grid_state.clone();
            let rebuild_fig_sidebar = Rc::clone(&rebuild_fig_sidebar);
            let render_fig_ui = Rc::clone(&render_fig_ui);
            let run_command = Rc::clone(&run_command);

            Rc::new(move |idx: usize| {
                let meta = APPS[idx];

                while let Some(child) = format_bar.first_child() {
                    format_bar.remove(&child);
                }
                for &cmd in meta.toolbar_cmds {
                    let btn = gtk::Button::builder()
                        .icon_name(symbolic_for_command(cmd))
                        .tooltip_text(cmd)
                        .build();
                    btn.add_css_class("flat");
                    let run_command = Rc::clone(&run_command);
                    let cmd_owned = cmd.to_string();
                    btn.connect_clicked(move |_| run_command(&cmd_owned));
                    format_bar.append(&btn);
                }

                if meta.kind == CraftAppKind::LibWord {
                    let style_dd = gtk::DropDown::from_strings(&[
                        "Normal",
                        "Title",
                        "Heading 1",
                        "Heading 2",
                        "Heading 3",
                        "Bullet",
                    ]);
                    style_dd.set_tooltip_text(Some("Paragraph Style"));
                    let word_state = word_state.clone();
                    style_dd.connect_selected_notify(move |dd| {
                        let style = match dd.selected() {
                            1 => ParagraphStyle::Title,
                            2 => ParagraphStyle::Heading1,
                            3 => ParagraphStyle::Heading2,
                            4 => ParagraphStyle::Heading3,
                            5 => ParagraphStyle::ListBullet,
                            _ => ParagraphStyle::Normal,
                        };
                        word_state.set_current_line_style(style);
                    });
                    format_bar.append(&style_dd);
                } else if meta.kind == CraftAppKind::LibPDF {
                    let prev_btn = gtk::Button::builder()
                        .icon_name("go-previous-symbolic")
                        .tooltip_text("Previous Page")
                        .build();
                    prev_btn.add_css_class("flat");
                    let next_btn = gtk::Button::builder()
                        .icon_name("go-next-symbolic")
                        .tooltip_text("Next Page")
                        .build();
                    next_btn.add_css_class("flat");

                    {
                        let loaded_pdf = Rc::clone(&loaded_pdf);
                        let render_pdf_page_ui = Rc::clone(&render_pdf_page_ui);
                        prev_btn.connect_clicked(move |_| {
                            let target = loaded_pdf
                                .borrow()
                                .as_ref()
                                .and_then(|s| s.current_page.checked_sub(1));
                            if let Some(p) = target {
                                render_pdf_page_ui(p);
                            }
                        });
                    }
                    {
                        let loaded_pdf = Rc::clone(&loaded_pdf);
                        let render_pdf_page_ui = Rc::clone(&render_pdf_page_ui);
                        next_btn.connect_clicked(move |_| {
                            let target = loaded_pdf.borrow().as_ref().and_then(|s| {
                                let next = s.current_page + 1;
                                (next < s.doc.page_count()).then_some(next)
                            });
                            if let Some(p) = target {
                                render_pdf_page_ui(p);
                            }
                        });
                    }

                    format_bar.append(&prev_btn);
                    format_bar.append(&next_btn);
                }

                match meta.kind {
                    CraftAppKind::LibPDF => {
                        content_stack.set_visible_child_name("canvas");
                        if loaded_pdf.borrow().is_some() {
                            rebuild_pdf_sidebar();
                            let cur = loaded_pdf
                                .borrow()
                                .as_ref()
                                .map(|p| p.current_page)
                                .unwrap_or(0);
                            render_pdf_page_ui(cur);
                        } else {
                            window_title.set_title(meta.doc_title);
                            window_title.set_subtitle(meta.subtitle);
                            tab_page.set_title(meta.doc_title);

                            let nav = gtk::ListBox::new();
                            nav.add_css_class("navigation-sidebar");
                            nav.append(
                                &gtk::Label::builder()
                                    .label("Open a .pdf file via Ctrl+O")
                                    .xalign(0.0)
                                    .margin_top(8)
                                    .margin_bottom(8)
                                    .margin_start(10)
                                    .margin_end(10)
                                    .build(),
                            );
                            left_split.set_sidebar(Some(&nav));

                            let group = adw::PreferencesGroup::builder()
                                .title("LibPDF Inspector")
                                .margin_top(12)
                                .margin_bottom(12)
                                .margin_start(12)
                                .margin_end(12)
                                .build();
                            group.add(
                                &adw::ActionRow::builder()
                                    .title("Engine")
                                    .subtitle("hayro 0.7 (CPU RGBA)")
                                    .build(),
                            );
                            group.add(
                                &adw::ActionRow::builder()
                                    .title("Status")
                                    .subtitle("Ready to open .pdf")
                                    .build(),
                            );
                            right_split.set_sidebar(Some(&group));

                            let rgba = render_preview_rgba8(680, 860, meta.accent_rgb);
                            let _ = canvas.set_rgba8(680, 860, rgba);
                        }
                    }
                    CraftAppKind::LibWord => {
                        let title = word_state.doc_title.borrow().clone();
                        window_title.set_title(&title);
                        window_title.set_subtitle(meta.subtitle);
                        tab_page.set_title(&title);
                        content_stack.set_visible_child_name("word");
                        left_split.set_sidebar(Some(&word_state.build_sidebar()));
                        right_split.set_sidebar(Some(&word_state.build_inspector()));
                    }
                    CraftAppKind::LibGrid => {
                        let title = grid_state.doc.borrow().title.clone();
                        window_title.set_title(&title);
                        window_title.set_subtitle(meta.subtitle);
                        tab_page.set_title(&title);
                        content_stack.set_visible_child_name("grid");
                        left_split.set_sidebar(Some(&grid_state.build_sidebar()));
                        right_split.set_sidebar(Some(&grid_state.build_inspector()));
                    }
                    CraftAppKind::LibFig => {
                        content_stack.set_visible_child_name("canvas");
                        rebuild_fig_sidebar();
                        render_fig_ui();
                    }
                }
            })
        };

        rebuild_app_view(0);

        {
            let active_idx = Rc::clone(&active_idx);
            let rebuild_app_view = Rc::clone(&rebuild_app_view);
            switcher.connect_selected_notify(move |dd| {
                let idx = (dd.selected() as usize).min(APPS.len() - 1);
                active_idx.set(idx);
                rebuild_app_view(idx);
            });
        }

        let win = shell.window.clone();
        let add_action = |name: &str, cb: Box<dyn Fn()>| {
            let act = gtk::gio::SimpleAction::new(name, None);
            act.connect_activate(move |_, _| cb());
            win.add_action(&act);
        };

        {
            let open_cb = Rc::clone(&open_active_action);
            add_action("file-open", Box::new(move || open_cb()));
        }
        {
            let save_cb = Rc::clone(&save_active_action);
            add_action("file-save", Box::new(move || save_cb()));
        }
        {
            let win_c = win.clone();
            add_action(
                "preferences",
                Box::new(move || present_preferences_dialog(&win_c, "LibCraft")),
            );
        }
        {
            let win_c = win.clone();
            add_action(
                "about",
                Box::new(move || {
                    present_about_dialog(
                        &win_c,
                        "LibCraft Suite (Fedora)",
                        APP_ID,
                        env!("CARGO_PKG_VERSION"),
                        "Native GTK 4.14+ and libadwaita 1.5+ suite with hayro PDF, OOXML .docx, Calc .xlsx/.csv, and tiny-skia .figcraft.",
                    );
                }),
            );
        }
        {
            let win_c = win.clone();
            let active_idx = Rc::clone(&active_idx);
            let run_command = Rc::clone(&run_command);
            add_action(
                "command-palette",
                Box::new(move || {
                    let meta = APPS[active_idx.get()];
                    let cmds: Vec<CommandEntry> = commands_for(meta.kind)
                        .into_iter()
                        .map(|c| CommandEntry::new(c.id, c.title, c.category, None))
                        .collect();
                    let run_command = Rc::clone(&run_command);
                    present_command_palette(&win_c, cmds, move |id| {
                        run_command(&id);
                    });
                }),
            );
        }
        {
            let left = shell.left_split.clone();
            add_action(
                "toggle-left-sidebar",
                Box::new(move || left.set_show_sidebar(!left.shows_sidebar())),
            );
        }
        {
            let right = shell.right_split.clone();
            add_action(
                "toggle-right-sidebar",
                Box::new(move || right.set_show_sidebar(!right.shows_sidebar())),
            );
        }
        {
            let run_command = Rc::clone(&run_command);
            add_action("zoom-in", Box::new(move || run_command("view.zoomIn")));
        }
        {
            let run_command = Rc::clone(&run_command);
            add_action("zoom-out", Box::new(move || run_command("view.zoomOut")));
        }
        {
            let run_command = Rc::clone(&run_command);
            add_action(
                "zoom-reset",
                Box::new(move || run_command("view.zoomReset")),
            );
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

        let open_external_path: Rc<dyn Fn(&std::path::Path)> = {
            let switcher = switcher.clone();
            let toast_overlay = shell.toast_overlay.clone();
            let open_path_for_kind = Rc::clone(&open_path_for_kind);
            Rc::new(move |path: &std::path::Path| {
                let ext = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_ascii_lowercase();
                let target_idx = match ext.as_str() {
                    "pdf" => Some(0_usize),
                    "docx" => Some(1_usize),
                    "xlsx" | "csv" => Some(2_usize),
                    "figcraft" => Some(3_usize),
                    _ => None,
                };
                if let Some(idx) = target_idx {
                    switcher.set_selected(idx as u32);
                    open_path_for_kind(APPS[idx].kind, path);
                } else {
                    toast_overlay.add_toast(adw::Toast::new(&format!(
                        "Unsupported file type: {}",
                        path.display()
                    )));
                }
            })
        };

        (shell.window, open_external_path)
}
