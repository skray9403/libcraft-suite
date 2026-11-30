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

const APP_ID: &str = "io.github.skray9403.LibCraftDemo";

fn main() -> gtk::glib::ExitCode {
    let app = adw::Application::builder().application_id(APP_ID).build();

    app.connect_activate(|app| {
        let shell = LibCraftShell::new(
            app,
            ShellConfig {
                app_name: "LibCraft Shell Demo".into(),
                title: "Untitled Document".into(),
                subtitle: "LibCraft GTK4 + libadwaita Phase 0".into(),
                default_width: 1280,
                default_height: 820,
                menu_placement: MenuPlacement::GlobalTopBar,
                menus: default_suite_menus(),
            },
        );

        // Flat single-row contextual formatting toolbar (Apple Pages / GNOME style).
        let format_bar = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(6)
            .margin_top(4)
            .margin_bottom(4)
            .margin_start(10)
            .margin_end(10)
            .build();
        format_bar.add_css_class("toolbar");
        for cmd in [
            "file.open",
            "file.save",
            "edit.undo",
            "edit.redo",
            "format.bold",
            "format.italic",
            "format.underline",
            "format.alignLeft",
            "format.alignCenter",
            "format.alignRight",
        ] {
            let btn = gtk::Button::builder()
                .icon_name(symbolic_for_command(cmd))
                .tooltip_text(cmd)
                .build();
            btn.add_css_class("flat");
            format_bar.append(&btn);
        }
        shell.add_top_toolbar(&format_bar);

        // Left Outline sidebar.
        let outline_list = gtk::ListBox::new();
        outline_list.add_css_class("navigation-sidebar");
        for heading in ["1. Introduction", "2. Architecture", "3. GTK4 Canvas", "4. Fedora CI"] {
            let row = gtk::Label::builder()
                .label(heading)
                .xalign(0.0)
                .margin_top(6)
                .margin_bottom(6)
                .margin_start(8)
                .margin_end(8)
                .build();
            outline_list.append(&row);
        }
        shell.left_split.set_sidebar(Some(&outline_list));

        // Right Properties Inspector (boxed-list style).
        let inspector_group = adw::PreferencesGroup::builder()
            .title("Document")
            .margin_top(12)
            .margin_bottom(12)
            .margin_start(12)
            .margin_end(12)
            .build();
        let (gtk_v, adw_v) = libcraft_gtk::runtime_versions();
        inspector_group.add(
            &adw::ActionRow::builder()
                .title("GTK Runtime")
                .subtitle(format!("{}.{}.{}", gtk_v.0, gtk_v.1, gtk_v.2))
                .build(),
        );
        inspector_group.add(
            &adw::ActionRow::builder()
                .title("libadwaita Runtime")
                .subtitle(format!("{}.{}.{}", adw_v.0, adw_v.1, adw_v.2))
                .build(),
        );
        shell.right_split.set_sidebar(Some(&inspector_group));

        // Sample RGBA8 document page rendered into GPU-composited TextureCanvas.
        let canvas = TextureCanvas::new("Sample Document Page");
        let (pw, ph) = (640_i32, 820_i32);
        let mut rgba = vec![250_u8; (pw * ph * 4) as usize];
        for y in 0..ph {
            for x in 0..pw {
                let idx = ((y * pw + x) * 4) as usize;
                // Subtle Adwaita cobalt header accent strip inside the sample page.
                if (48..54).contains(&y) && (56..260).contains(&x) {
                    rgba[idx] = 0x35;
                    rgba[idx + 1] = 0x84;
                    rgba[idx + 2] = 0xE4;
                    rgba[idx + 3] = 0xFF;
                } else {
                    rgba[idx + 3] = 0xFF;
                }
            }
        }
        let metrics = canvas.set_rgba8(pw, ph, rgba);
        let page = shell.tab_view.append(canvas.widget());
        page.set_title("Untitled Document");
        shell.show_toast(&format!(
            "Page rendered in {:.2} ms",
            metrics.upload_duration.as_secs_f64() * 1000.0
        ));

        // Wire window actions.
        let win = shell.window.clone();
        let toast_overlay = shell.toast_overlay.clone();

        let add_action = |name: &str, cb: Box<dyn Fn()>| {
            let act = gtk::gio::SimpleAction::new(name, None);
            act.connect_activate(move |_, _| cb());
            win.add_action(&act);
        };

        {
            let win_c = win.clone();
            let toast_c = toast_overlay.clone();
            add_action(
                "file-open",
                Box::new(move || {
                    let toast_c = toast_c.clone();
                    open_file_dialog(&win_c, "Open Document", move |path| {
                        toast_c.add_toast(adw::Toast::new(&format!("Opened {}", path.display())));
                    });
                }),
            );
        }
        {
            let win_c = win.clone();
            let toast_c = toast_overlay.clone();
            add_action(
                "file-save",
                Box::new(move || {
                    let toast_c = toast_c.clone();
                    save_file_dialog(&win_c, "Save Document", "untitled.docx", move |path| {
                        toast_c.add_toast(adw::Toast::new(&format!("Saved {}", path.display())));
                    });
                }),
            );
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
                        "LibCraft Shell Demo",
                        APP_ID,
                        env!("CARGO_PKG_VERSION"),
                        "Shared GTK 4.14+ and libadwaita 1.5+ shell for LibPDF, LibWord, LibGrid, and LibFig.",
                    );
                }),
            );
        }
        {
            let win_c = win.clone();
            let toast_c = toast_overlay.clone();
            add_action(
                "command-palette",
                Box::new(move || {
                    let toast_c = toast_c.clone();
                    let cmds = vec![
                        CommandEntry::new("file.open", "Open Document…", "File", Some("Ctrl+O")),
                        CommandEntry::new("file.save", "Save Document", "File", Some("Ctrl+S")),
                        CommandEntry::new("view.zoomIn", "Zoom In", "View", Some("Ctrl++")),
                        CommandEntry::new("view.zoomOut", "Zoom Out", "View", Some("Ctrl+-")),
                        CommandEntry::new("app.preferences", "Open Preferences", "Application", Some("Ctrl+,")),
                    ];
                    present_command_palette(&win_c, cmds, move |id| {
                        toast_c.add_toast(adw::Toast::new(&format!("Executed command: {id}")));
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
