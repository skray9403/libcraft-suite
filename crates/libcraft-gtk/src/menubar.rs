//! Global menu model (`org.gtk.Menus` via `app.set_menubar`) and optional in-window
//! `GtkPopoverMenuBar` fallback.

use gtk::gio;
use gtk::prelude::*;

/// Where the application's File / Edit / View menu bar should be presented.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MenuPlacement {
    /// Export via `app.set_menubar(...)` (`org.gtk.Menus` over D-Bus) for GNOME Shell global-menu
    /// extensions or macOS, without adding an extra in-window menu row.
    #[default]
    GlobalTopBar,
    /// Export via `app.set_menubar(...)` AND also render a slim `GtkPopoverMenuBar` inside the
    /// window's `AdwToolbarView` top slot (useful when no GNOME Shell extension is installed).
    GlobalAndInWindow,
}

/// Declarative menu section item.
#[derive(Clone, Debug)]
pub struct MenuEntry {
    pub label: String,
    pub action: String,
}

impl MenuEntry {
    pub fn new(label: impl Into<String>, action: impl Into<String>) -> Self {
        Self { label: label.into(), action: action.into() }
    }
}

/// Declarative top-level menu (e.g. "File", "Edit", "View").
#[derive(Clone, Debug)]
pub struct TopMenu {
    pub label: String,
    pub sections: Vec<Vec<MenuEntry>>,
}

impl TopMenu {
    pub fn new(label: impl Into<String>, sections: Vec<Vec<MenuEntry>>) -> Self {
        Self { label: label.into(), sections }
    }
}

/// Builds a `gio::Menu` suitable for both `app.set_menubar(Some(&menu))` (`org.gtk.Menus`)
/// and `gtk::PopoverMenuBar::from_model(Some(&menu))`.
pub fn build_menu_model(menus: &[TopMenu]) -> gio::Menu {
    let root = gio::Menu::new();
    for top in menus {
        let submenu = gio::Menu::new();
        for section in &top.sections {
            let sec = gio::Menu::new();
            for entry in section {
                sec.append(Some(&entry.label), Some(&entry.action));
            }
            submenu.append_section(None, &sec);
        }
        root.append_submenu(Some(&top.label), &submenu);
    }
    root
}

/// Exports `menu` over D-Bus (`org.gtk.Menus`) on the `adw::Application`.
pub fn export_global_menubar(app: &adw::Application, menu: &gio::Menu) {
    app.set_menubar(Some(menu));
}

/// Standard starter menu structure shared across LibWord, LibPDF, LibGrid, and LibFig.
pub fn default_suite_menus() -> Vec<TopMenu> {
    vec![
        TopMenu::new(
            "_File",
            vec![
                vec![
                    MenuEntry::new("_New", "win.file-new"),
                    MenuEntry::new("_Open…", "win.file-open"),
                    MenuEntry::new("_Save", "win.file-save"),
                    MenuEntry::new("Export _PDF…", "win.file-export-pdf"),
                ],
                vec![MenuEntry::new("_Preferences…", "win.preferences")],
                vec![MenuEntry::new("_Quit", "app.quit")],
            ],
        ),
        TopMenu::new(
            "_Edit",
            vec![
                vec![
                    MenuEntry::new("_Undo", "win.edit-undo"),
                    MenuEntry::new("_Redo", "win.edit-redo"),
                ],
                vec![MenuEntry::new("_Command Palette…", "win.command-palette")],
            ],
        ),
        TopMenu::new(
            "_View",
            vec![
                vec![
                    MenuEntry::new("Toggle _Left Sidebar", "win.toggle-left-sidebar"),
                    MenuEntry::new("Toggle _Inspector", "win.toggle-right-sidebar"),
                ],
                vec![
                    MenuEntry::new("Zoom _In", "win.zoom-in"),
                    MenuEntry::new("Zoom _Out", "win.zoom-out"),
                    MenuEntry::new("_Reset Zoom", "win.zoom-reset"),
                ],
            ],
        ),
        TopMenu::new("_Help", vec![vec![MenuEntry::new("_About", "win.about")]]),
    ]
}
