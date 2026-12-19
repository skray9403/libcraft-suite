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
    source_path: std::path::PathBuf,
    doc: PdfDocument,
    current_page: usize,
}

struct TabSession {
    active_idx: Cell<usize>,
    loaded_pdf: RefCell<Option<LoadedPdf>>,
    word_state: WordViewState,
    grid_state: GridViewState,
    fig_state: FigViewState,
    canvas: TextureCanvas,
    content_stack: gtk::Stack,
    tab_page: adw::TabPage,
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

fn build_window(
    app: &adw::Application,
) -> (adw::ApplicationWindow, Rc<dyn Fn(&std::path::Path)>) {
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

    let new_tab_btn = gtk::Button::builder()
        .icon_name("tab-new-symbolic")
        .tooltip_text("New Tab (Ctrl+N)")
        .action_name("win.file-new")
        .build();
    shell.header_bar.pack_start(&new_tab_btn);

    let format_bar = gtk::Box::builder()
        .orientation(gtk::Orientation::Horizontal)
        .spacing(4)
        .margin_top(4)
        .margin_bottom(4)
        .margin_start(10)
        .margin_end(10)
        .build();
    format_bar.add_css_class("toolbar");
    let format_scroller = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Automatic)
        .vscrollbar_policy(gtk::PolicyType::Never)
        .propagate_natural_height(true)
        .propagate_natural_width(false)
        .child(&format_bar)
        .build();
    shell.add_top_toolbar(&format_scroller);

    let tabs: Rc<RefCell<Vec<Rc<TabSession>>>> = Rc::new(RefCell::new(Vec::new()));
    let syncing_switcher = Rc::new(Cell::new(false));

    let current_tab: Rc<dyn Fn() -> Option<Rc<TabSession>>> = {
        let tab_view = shell.tab_view.clone();
        let tabs = Rc::clone(&tabs);
        Rc::new(move || {
            let page = tab_view.selected_page()?;
            tabs.borrow()
                .iter()
                .find(|t| t.tab_page == page)
                .cloned()
        })
    };

    let is_selected_tab = {
        let tab_view = shell.tab_view.clone();
        Rc::new(move |tab: &Rc<TabSession>| {
            tab_view
                .selected_page()
                .is_some_and(|p| p == tab.tab_page)
        })
    };

    let render_pdf_page_ui: Rc<dyn Fn(&Rc<TabSession>, usize)> = {
        let window_title = shell.window_title.clone();
        let right_split = shell.right_split.clone();
        let toast_overlay = shell.toast_overlay.clone();
        let is_selected_tab = Rc::clone(&is_selected_tab);
        Rc::new(move |tab: &Rc<TabSession>, page_idx: usize| {
            let mut guard = tab.loaded_pdf.borrow_mut();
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
                    let m = tab.canvas.set_rgba8(
                        rendered.width as i32,
                        rendered.height as i32,
                        rendered.rgba,
                    );
                    tab.tab_page.set_title(&state.filename);
                    if is_selected_tab(tab) {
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
                }
                Err(e) => {
                    toast_overlay.add_toast(adw::Toast::new(&format!("Render error: {e}")));
                }
            }
        })
    };

    let rebuild_pdf_sidebar: Rc<dyn Fn(&Rc<TabSession>)> = {
        let left_split = shell.left_split.clone();
        let render_pdf_page_ui = Rc::clone(&render_pdf_page_ui);
        Rc::new(move |tab: &Rc<TabSession>| {
            let guard = tab.loaded_pdf.borrow();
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
            let tab_c = Rc::clone(tab);
            nav.connect_row_activated(move |_, row| {
                let idx = row.index().max(0) as usize;
                render_cb(&tab_c, idx);
            });
            let scroller = gtk::ScrolledWindow::builder()
                .vexpand(true)
                .child(&nav)
                .build();
            left_split.set_sidebar(Some(&scroller));
        })
    };

    let render_fig_slot: Rc<RefCell<Option<Rc<dyn Fn(&Rc<TabSession>)>>>> =
        Rc::new(RefCell::new(None));

    let render_fig_ui: Rc<dyn Fn(&Rc<TabSession>)> = {
        let window_title = shell.window_title.clone();
        let left_split = shell.left_split.clone();
        let right_split = shell.right_split.clone();
        let toast_overlay = shell.toast_overlay.clone();
        let is_selected_tab = Rc::clone(&is_selected_tab);
        let render_fig_slot = Rc::clone(&render_fig_slot);
        Rc::new(move |tab: &Rc<TabSession>| {
            let title = tab.fig_state.scene.borrow().title.clone();
            let count = tab.fig_state.scene.borrow().nodes.len();
            tab.tab_page.set_title(&title);

            let on_fig_change: Rc<dyn Fn()> = {
                let tab = Rc::clone(tab);
                let slot = Rc::clone(&render_fig_slot);
                Rc::new(move || {
                    if let Some(cb) = slot.borrow().as_ref() {
                        cb(&tab);
                    }
                })
            };

            let ms_opt = match tab.fig_state.render_to_canvas(&tab.canvas) {
                Ok((_, _, ms)) => Some(ms),
                Err(e) => {
                    toast_overlay.add_toast(adw::Toast::new(&format!("Fig render error: {e}")));
                    None
                }
            };

            if is_selected_tab(tab) {
                window_title.set_title(&title);
                window_title.set_subtitle(&format!("{count} layers · tiny-skia"));
                left_split.set_sidebar(Some(&tab.fig_state.build_sidebar(Rc::clone(&on_fig_change))));
                right_split.set_sidebar(Some(&tab.fig_state.build_inspector(ms_opt, on_fig_change)));
            }
        })
    };
    *render_fig_slot.borrow_mut() = Some(Rc::clone(&render_fig_ui));

    let open_path_for_tab: Rc<dyn Fn(&Rc<TabSession>, CraftAppKind, &std::path::Path)> = {
        let toast_overlay = shell.toast_overlay.clone();
        let window_title = shell.window_title.clone();
        let left_split = shell.left_split.clone();
        let right_split = shell.right_split.clone();
        let render_pdf_page_ui = Rc::clone(&render_pdf_page_ui);
        let rebuild_pdf_sidebar = Rc::clone(&rebuild_pdf_sidebar);
        let render_fig_ui = Rc::clone(&render_fig_ui);
        let is_selected_tab = Rc::clone(&is_selected_tab);

        Rc::new(move |tab: &Rc<TabSession>, kind: CraftAppKind, path: &std::path::Path| {
            match kind {
                CraftAppKind::LibPDF => match PdfDocument::open_file(path) {
                    Ok(doc) => {
                        let filename = path
                            .file_name()
                            .map(|s| s.to_string_lossy().to_string())
                            .unwrap_or_else(|| "Document.pdf".into());
                        let count = doc.page_count();
                        *tab.loaded_pdf.borrow_mut() = Some(LoadedPdf {
                            filename: filename.clone(),
                            source_path: path.to_path_buf(),
                            doc,
                            current_page: 0,
                        });
                        tab.tab_page.set_title(&filename);
                        tab.content_stack.set_visible_child_name("canvas");
                        if is_selected_tab(tab) {
                            rebuild_pdf_sidebar(tab);
                        }
                        render_pdf_page_ui(tab, 0);
                        toast_overlay.add_toast(adw::Toast::new(&format!(
                            "Opened {filename} ({count} pages)"
                        )));
                    }
                    Err(err) => toast_overlay.add_toast(adw::Toast::new(&err)),
                },
                CraftAppKind::LibWord => match WordDocument::open_file(path) {
                    Ok(doc) => {
                        let title = doc.title.clone();
                        tab.word_state.load_document(&doc);
                        tab.tab_page.set_title(&title);
                        tab.content_stack.set_visible_child_name("word");
                        if is_selected_tab(tab) {
                            window_title.set_title(&title);
                            left_split.set_sidebar(Some(&tab.word_state.build_sidebar()));
                            right_split.set_sidebar(Some(&tab.word_state.build_inspector()));
                        }
                        toast_overlay.add_toast(adw::Toast::new(&format!("Opened {title}")));
                    }
                    Err(err) => toast_overlay.add_toast(adw::Toast::new(&err)),
                },
                CraftAppKind::LibGrid => match tab.grid_state.load_from_path(path) {
                    Ok(title) => {
                        tab.tab_page.set_title(&title);
                        tab.content_stack.set_visible_child_name("grid");
                        if is_selected_tab(tab) {
                            window_title.set_title(&title);
                            left_split.set_sidebar(Some(&tab.grid_state.build_sidebar()));
                            right_split.set_sidebar(Some(&tab.grid_state.build_inspector()));
                        }
                        toast_overlay.add_toast(adw::Toast::new(&format!("Opened {title}")));
                    }
                    Err(err) => toast_overlay.add_toast(adw::Toast::new(&err)),
                },
                CraftAppKind::LibFig => match tab.fig_state.load_from_path(path) {
                    Ok(title) => {
                        tab.content_stack.set_visible_child_name("canvas");
                        render_fig_ui(tab);
                        toast_overlay.add_toast(adw::Toast::new(&format!("Opened {title}")));
                    }
                    Err(err) => toast_overlay.add_toast(adw::Toast::new(&err)),
                },
            }
        })
    };

    let open_active_action: Rc<dyn Fn()> = {
        let win = shell.window.clone();
        let current_tab = Rc::clone(&current_tab);
        let open_path_for_tab = Rc::clone(&open_path_for_tab);
        Rc::new(move || {
            let Some(tab) = current_tab() else { return };
            let kind = APPS[tab.active_idx.get()].kind;
            let dialog_title = match kind {
                CraftAppKind::LibPDF => "Open PDF Document",
                CraftAppKind::LibWord => "Open Word Document (.docx)",
                CraftAppKind::LibGrid => "Open Spreadsheet (.xlsx / .csv)",
                CraftAppKind::LibFig => "Open Design (.figcraft)",
            };
            let open_path_for_tab = Rc::clone(&open_path_for_tab);
            open_file_dialog(&win, dialog_title, move |path| {
                open_path_for_tab(&tab, kind, &path);
            });
        })
    };

    let save_active_action: Rc<dyn Fn()> = {
        let win = shell.window.clone();
        let current_tab = Rc::clone(&current_tab);
        let toast_overlay = shell.toast_overlay.clone();
        Rc::new(move || {
            let Some(tab) = current_tab() else { return };
            let kind = APPS[tab.active_idx.get()].kind;
            let (dialog_title, default_name) = match kind {
                CraftAppKind::LibWord => (
                    "Save Word Document",
                    tab.word_state.doc_title.borrow().clone(),
                ),
                CraftAppKind::LibGrid => (
                    "Save Spreadsheet",
                    tab.grid_state.doc.borrow().title.clone(),
                ),
                CraftAppKind::LibPDF => ("Save PDF", "document.pdf".into()),
                CraftAppKind::LibFig => ("Export PNG", "artboard.png".into()),
            };
            let toast_overlay = toast_overlay.clone();
            save_file_dialog(&win, dialog_title, &default_name, move |path| {
                let res = match kind {
                    CraftAppKind::LibWord => tab.word_state.save_to_path(&path),
                    CraftAppKind::LibGrid => tab.grid_state.save_to_path(&path),
                    CraftAppKind::LibFig => tab.fig_state.save_to_path(&path),
                    CraftAppKind::LibPDF => {
                        if let Some(pdf) = tab.loaded_pdf.borrow().as_ref() {
                            std::fs::copy(&pdf.source_path, &path)
                                .map(|_| ())
                                .map_err(|e| format!("Failed to save PDF: {e}"))
                        } else {
                            Err("No PDF is currently open to save".into())
                        }
                    }
                };
                match res {
                    Ok(()) => toast_overlay
                        .add_toast(adw::Toast::new(&format!("Saved {}", path.display()))),
                    Err(e) => toast_overlay.add_toast(adw::Toast::new(&e)),
                }
            });
        })
    };

    let export_pdf_action: Rc<dyn Fn()> = {
        let win = shell.window.clone();
        let current_tab = Rc::clone(&current_tab);
        let toast_overlay = shell.toast_overlay.clone();
        Rc::new(move || {
            let Some(tab) = current_tab() else { return };
            let kind = APPS[tab.active_idx.get()].kind;
            if kind != CraftAppKind::LibWord {
                toast_overlay.add_toast(adw::Toast::new(
                    "Switch to LibWord to export a document as PDF",
                ));
                return;
            }
            let base = tab
                .word_state
                .doc_title
                .borrow()
                .trim_end_matches(".docx")
                .to_string();
            let default_name = format!("{base}.pdf");
            let toast_overlay = toast_overlay.clone();
            save_file_dialog(&win, "Export PDF", &default_name, move |path| {
                match tab.word_state.export_pdf_to_path(&path) {
                    Ok(()) => toast_overlay
                        .add_toast(adw::Toast::new(&format!("Exported {}", path.display()))),
                    Err(e) => toast_overlay.add_toast(adw::Toast::new(&e)),
                }
            });
        })
    };

    let run_command: Rc<dyn Fn(&str)> = {
        let current_tab = Rc::clone(&current_tab);
        let open_active_action = Rc::clone(&open_active_action);
        let save_active_action = Rc::clone(&save_active_action);
        let export_pdf_action = Rc::clone(&export_pdf_action);
        let render_fig_ui = Rc::clone(&render_fig_ui);
        let toast_overlay = shell.toast_overlay.clone();
        Rc::new(move |cmd: &str| {
            let Some(tab) = current_tab() else { return };
            let kind = APPS[tab.active_idx.get()].kind;
            match cmd {
                "file.open" => open_active_action(),
                "file.save" => save_active_action(),
                "file.exportPdf" => export_pdf_action(),
                "edit.undo" if kind == CraftAppKind::LibWord => tab.word_state.undo(),
                "edit.redo" if kind == CraftAppKind::LibWord => tab.word_state.redo(),
                "format.bold" if kind == CraftAppKind::LibWord => {
                    tab.word_state.toggle_tag("bold")
                }
                "format.italic" if kind == CraftAppKind::LibWord => {
                    tab.word_state.toggle_tag("italic")
                }
                "format.underline" if kind == CraftAppKind::LibWord => {
                    tab.word_state.toggle_tag("underline")
                }
                "view.zoomIn" => {
                    if kind == CraftAppKind::LibFig {
                        tab.fig_state.zoom_by(0.25);
                        render_fig_ui(&tab);
                    } else {
                        tab.canvas.set_zoom(tab.canvas.zoom() + 0.15);
                    }
                }
                "view.zoomOut" => {
                    if kind == CraftAppKind::LibFig {
                        tab.fig_state.zoom_by(-0.25);
                        render_fig_ui(&tab);
                    } else {
                        tab.canvas.set_zoom(tab.canvas.zoom() - 0.15);
                    }
                }
                "view.zoomReset" => {
                    if kind == CraftAppKind::LibFig {
                        tab.fig_state.reset_zoom();
                        render_fig_ui(&tab);
                    } else {
                        tab.canvas.set_zoom(1.0);
                    }
                }
                "file.print" if kind == CraftAppKind::LibPDF => {
                    if let Some(pdf) = tab.loaded_pdf.borrow().as_ref() {
                        let uri = format!("file://{}", pdf.source_path.display());
                        match gtk::gio::AppInfo::launch_default_for_uri(&uri, None::<&gtk::gio::AppLaunchContext>) {
                            Ok(()) => toast_overlay.add_toast(adw::Toast::new("Opened PDF in system viewer for printing")),
                            Err(e) => toast_overlay.add_toast(adw::Toast::new(&format!("Print launch failed: {e}"))),
                        }
                    } else {
                        toast_overlay.add_toast(adw::Toast::new("Open a PDF before printing"));
                    }
                }
                "formula.sum" if kind == CraftAppKind::LibGrid => {
                    tab.grid_state.insert_formula("SUM");
                }
                "formula.avg" if kind == CraftAppKind::LibGrid => {
                    tab.grid_state.insert_formula("AVERAGE");
                }
                "tool.frame" if kind == CraftAppKind::LibFig => {
                    tab.fig_state.add_node_kind("FRAME");
                    render_fig_ui(&tab);
                }
                "tool.rect" | "tool.pen" if kind == CraftAppKind::LibFig => {
                    tab.fig_state.add_node_kind("RECTANGLE");
                    render_fig_ui(&tab);
                }
                "layout.auto" if kind == CraftAppKind::LibFig => {
                    tab.fig_state.auto_layout();
                    render_fig_ui(&tab);
                    toast_overlay.add_toast(adw::Toast::new("Applied Auto Layout"));
                }
                _ => {
                    toast_overlay.add_toast(adw::Toast::new(&format!("Not available in this app: {cmd}")));
                }
            }
        })
    };

    let rebuild_tab_view: Rc<dyn Fn(&Rc<TabSession>)> = {
        let window_title = shell.window_title.clone();
        let left_split = shell.left_split.clone();
        let right_split = shell.right_split.clone();
        let format_bar = format_bar.clone();
        let rebuild_pdf_sidebar = Rc::clone(&rebuild_pdf_sidebar);
        let render_pdf_page_ui = Rc::clone(&render_pdf_page_ui);
        let render_fig_ui = Rc::clone(&render_fig_ui);
        let run_command = Rc::clone(&run_command);
        let current_tab = Rc::clone(&current_tab);

        Rc::new(move |tab: &Rc<TabSession>| {
            let meta = APPS[tab.active_idx.get()];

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
                let tab_c = Rc::clone(tab);
                style_dd.connect_selected_notify(move |dd| {
                    let style = match dd.selected() {
                        1 => ParagraphStyle::Title,
                        2 => ParagraphStyle::Heading1,
                        3 => ParagraphStyle::Heading2,
                        4 => ParagraphStyle::Heading3,
                        5 => ParagraphStyle::ListBullet,
                        _ => ParagraphStyle::Normal,
                    };
                    tab_c.word_state.set_current_line_style(style);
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
                    let current_tab = Rc::clone(&current_tab);
                    let render_pdf_page_ui = Rc::clone(&render_pdf_page_ui);
                    prev_btn.connect_clicked(move |_| {
                        if let Some(t) = current_tab() {
                            let target = t
                                .loaded_pdf
                                .borrow()
                                .as_ref()
                                .and_then(|s| s.current_page.checked_sub(1));
                            if let Some(p) = target {
                                render_pdf_page_ui(&t, p);
                            }
                        }
                    });
                }
                {
                    let current_tab = Rc::clone(&current_tab);
                    let render_pdf_page_ui = Rc::clone(&render_pdf_page_ui);
                    next_btn.connect_clicked(move |_| {
                        if let Some(t) = current_tab() {
                            let target = t.loaded_pdf.borrow().as_ref().and_then(|s| {
                                let next = s.current_page + 1;
                                (next < s.doc.page_count()).then_some(next)
                            });
                            if let Some(p) = target {
                                render_pdf_page_ui(&t, p);
                            }
                        }
                    });
                }

                format_bar.append(&prev_btn);
                format_bar.append(&next_btn);
            }

            match meta.kind {
                CraftAppKind::LibPDF => {
                    tab.content_stack.set_visible_child_name("canvas");
                    if tab.loaded_pdf.borrow().is_some() {
                        rebuild_pdf_sidebar(tab);
                        let cur = tab
                            .loaded_pdf
                            .borrow()
                            .as_ref()
                            .map(|p| p.current_page)
                            .unwrap_or(0);
                        render_pdf_page_ui(tab, cur);
                    } else {
                        window_title.set_title(meta.doc_title);
                        window_title.set_subtitle(meta.subtitle);
                        tab.tab_page.set_title(meta.doc_title);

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
                        let _ = tab.canvas.set_rgba8(680, 860, rgba);
                    }
                }
                CraftAppKind::LibWord => {
                    let title = tab.word_state.doc_title.borrow().clone();
                    window_title.set_title(&title);
                    window_title.set_subtitle(meta.subtitle);
                    tab.tab_page.set_title(&title);
                    tab.content_stack.set_visible_child_name("word");
                    left_split.set_sidebar(Some(&tab.word_state.build_sidebar()));
                    right_split.set_sidebar(Some(&tab.word_state.build_inspector()));
                }
                CraftAppKind::LibGrid => {
                    let title = tab.grid_state.doc.borrow().title.clone();
                    window_title.set_title(&title);
                    window_title.set_subtitle(meta.subtitle);
                    tab.tab_page.set_title(&title);
                    tab.content_stack.set_visible_child_name("grid");
                    left_split.set_sidebar(Some(&tab.grid_state.build_sidebar()));
                    right_split.set_sidebar(Some(&tab.grid_state.build_inspector()));
                }
                CraftAppKind::LibFig => {
                    tab.content_stack.set_visible_child_name("canvas");
                    render_fig_ui(tab);
                }
            }
        })
    };

    let create_tab: Rc<dyn Fn(usize) -> Rc<TabSession>> = {
        let tab_view = shell.tab_view.clone();
        let tabs = Rc::clone(&tabs);
        let left_split = shell.left_split.clone();
        let right_split = shell.right_split.clone();
        let is_selected_tab = Rc::clone(&is_selected_tab);

        Rc::new(move |initial_app_idx: usize| {
            let canvas = TextureCanvas::new("LibCraft Engine Canvas");
            let content_stack = gtk::Stack::new();
            content_stack.add_named(canvas.widget(), Some("canvas"));

            let tab_page = tab_view.append(&content_stack);
            tab_page.set_title(APPS[initial_app_idx].doc_title);

            let tab_weak: Rc<RefCell<Option<Rc<TabSession>>>> = Rc::new(RefCell::new(None));

            let word_state = WordViewState::new({
                let tab_weak = Rc::clone(&tab_weak);
                let left_split = left_split.clone();
                let right_split = right_split.clone();
                let is_selected_tab = Rc::clone(&is_selected_tab);
                Rc::new(move || {
                    if let Some(t) = tab_weak.borrow().as_ref() {
                        if APPS[t.active_idx.get()].kind == CraftAppKind::LibWord
                            && is_selected_tab(t)
                        {
                            left_split.set_sidebar(Some(&t.word_state.build_sidebar()));
                            right_split.set_sidebar(Some(&t.word_state.build_inspector()));
                        }
                    }
                })
            });
            content_stack.add_named(&word_state.root, Some("word"));

            let grid_state = GridViewState::new({
                let tab_weak = Rc::clone(&tab_weak);
                let left_split = left_split.clone();
                let right_split = right_split.clone();
                let is_selected_tab = Rc::clone(&is_selected_tab);
                Rc::new(move || {
                    if let Some(t) = tab_weak.borrow().as_ref() {
                        if APPS[t.active_idx.get()].kind == CraftAppKind::LibGrid
                            && is_selected_tab(t)
                        {
                            left_split.set_sidebar(Some(&t.grid_state.build_sidebar()));
                            right_split.set_sidebar(Some(&t.grid_state.build_inspector()));
                        }
                    }
                })
            });
            content_stack.add_named(&grid_state.root, Some("grid"));

            let tab = Rc::new(TabSession {
                active_idx: Cell::new(initial_app_idx),
                loaded_pdf: RefCell::new(None),
                word_state,
                grid_state,
                fig_state: FigViewState::new(),
                canvas,
                content_stack,
                tab_page: tab_page.clone(),
            });
            *tab_weak.borrow_mut() = Some(Rc::clone(&tab));
            tabs.borrow_mut().push(Rc::clone(&tab));
            tab_view.set_selected_page(&tab_page);
            tab
        })
    };

    let first_tab = create_tab(0);
    rebuild_tab_view(&first_tab);

    {
        let current_tab = Rc::clone(&current_tab);
        let rebuild_tab_view = Rc::clone(&rebuild_tab_view);
        let syncing_switcher = Rc::clone(&syncing_switcher);
        let switcher_c = switcher.clone();
        shell.tab_view.connect_selected_page_notify(move |_| {
            if let Some(tab) = current_tab() {
                syncing_switcher.set(true);
                switcher_c.set_selected(tab.active_idx.get() as u32);
                syncing_switcher.set(false);
                rebuild_tab_view(&tab);
            }
        });
    }

    {
        let tabs = Rc::clone(&tabs);
        shell.tab_view.connect_close_page(move |_, page| {
            let mut guard = tabs.borrow_mut();
            if guard.len() <= 1 {
                return gtk::glib::Propagation::Stop;
            }
            guard.retain(|t| t.tab_page != *page);
            gtk::glib::Propagation::Proceed
        });
    }

    {
        let current_tab = Rc::clone(&current_tab);
        let rebuild_tab_view = Rc::clone(&rebuild_tab_view);
        let syncing_switcher = Rc::clone(&syncing_switcher);
        switcher.connect_selected_notify(move |dd| {
            if syncing_switcher.get() {
                return;
            }
            let idx = (dd.selected() as usize).min(APPS.len() - 1);
            if let Some(tab) = current_tab() {
                tab.active_idx.set(idx);
                rebuild_tab_view(&tab);
            }
        });
    }

    let win = shell.window.clone();
    let add_action = |name: &str, cb: Box<dyn Fn()>| {
        let act = gtk::gio::SimpleAction::new(name, None);
        act.connect_activate(move |_, _| cb());
        win.add_action(&act);
    };

    {
        let create_tab = Rc::clone(&create_tab);
        let rebuild_tab_view = Rc::clone(&rebuild_tab_view);
        let switcher = switcher.clone();
        add_action(
            "file-new",
            Box::new(move || {
                let idx = (switcher.selected() as usize).min(APPS.len() - 1);
                let tab = create_tab(idx);
                rebuild_tab_view(&tab);
            }),
        );
    }
    {
        let open_cb = Rc::clone(&open_active_action);
        add_action("file-open", Box::new(move || open_cb()));
    }
    {
        let save_cb = Rc::clone(&save_active_action);
        add_action("file-save", Box::new(move || save_cb()));
    }
    {
        let export_cb = Rc::clone(&export_pdf_action);
        add_action("file-export-pdf", Box::new(move || export_cb()));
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
                    "Native GTK 4.14+ and libadwaita 1.5+ multi-tab suite with hayro PDF, OOXML .docx + PDF export, Calc .xlsx/.csv, and tiny-skia .figcraft.",
                );
            }),
        );
    }
    {
        let win_c = win.clone();
        let current_tab = Rc::clone(&current_tab);
        let run_command = Rc::clone(&run_command);
        add_action(
            "command-palette",
            Box::new(move || {
                let idx = current_tab().map(|t| t.active_idx.get()).unwrap_or(0);
                let meta = APPS[idx];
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
    {
        let run_command = Rc::clone(&run_command);
        add_action("edit-undo", Box::new(move || run_command("edit.undo")));
    }
    {
        let run_command = Rc::clone(&run_command);
        add_action("edit-redo", Box::new(move || run_command("edit.redo")));
    }

    let quit_act = gtk::gio::SimpleAction::new("quit", None);
    let app_c = app.clone();
    quit_act.connect_activate(move |_, _| app_c.quit());
    app.add_action(&quit_act);

    app.set_accels_for_action("app.quit", &["<Primary>q"]);
    app.set_accels_for_action("win.file-new", &["<Primary>n", "<Primary>t"]);
    app.set_accels_for_action("win.file-open", &["<Primary>o"]);
    app.set_accels_for_action("win.file-save", &["<Primary>s"]);
    app.set_accels_for_action("win.command-palette", &["<Primary>k"]);
    app.set_accels_for_action("win.preferences", &["<Primary>comma"]);
    app.set_accels_for_action("win.toggle-left-sidebar", &["F9"]);
    app.set_accels_for_action("win.edit-undo", &["<Primary>z"]);
    app.set_accels_for_action("win.edit-redo", &["<Primary><Shift>z", "<Primary>y"]);

    let open_external_path: Rc<dyn Fn(&std::path::Path)> = {
        let create_tab = Rc::clone(&create_tab);
        let rebuild_tab_view = Rc::clone(&rebuild_tab_view);
        let open_path_for_tab = Rc::clone(&open_path_for_tab);
        let toast_overlay = shell.toast_overlay.clone();
        let syncing_switcher = Rc::clone(&syncing_switcher);
        let switcher = switcher.clone();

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
                let tab = create_tab(idx);
                syncing_switcher.set(true);
                switcher.set_selected(idx as u32);
                syncing_switcher.set(false);
                rebuild_tab_view(&tab);
                open_path_for_tab(&tab, APPS[idx].kind, path);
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
