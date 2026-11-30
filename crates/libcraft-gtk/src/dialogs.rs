//! Native GTK 4.14+ / libadwaita 1.5+ dialog helpers (XDG Portal file chooser,
//! `AdwPreferencesDialog`, `AdwAlertDialog`, and `AdwAboutDialog`).

use std::path::PathBuf;

use adw::prelude::*;
use gtk::gio;

/// Opens a native XDG Desktop Portal file picker (`GtkFileDialog`).
pub fn open_file_dialog(
    parent: &adw::ApplicationWindow,
    title: &str,
    on_selected: impl Fn(PathBuf) + 'static,
) {
    let dialog = gtk::FileDialog::builder().title(title).modal(true).build();
    dialog.open(Some(parent), gio::Cancellable::NONE, move |res| {
        if let Ok(file) = res {
            if let Some(path) = file.path() {
                on_selected(path);
            }
        }
    });
}

/// Opens a native XDG Desktop Portal save dialog (`GtkFileDialog`).
pub fn save_file_dialog(
    parent: &adw::ApplicationWindow,
    title: &str,
    initial_name: &str,
    on_selected: impl Fn(PathBuf) + 'static,
) {
    let dialog = gtk::FileDialog::builder()
        .title(title)
        .initial_name(initial_name)
        .modal(true)
        .build();
    dialog.save(Some(parent), gio::Cancellable::NONE, move |res| {
        if let Ok(file) = res {
            if let Some(path) = file.path() {
                on_selected(path);
            }
        }
    });
}

/// Presents a standard libadwaita 1.5+ `AdwPreferencesDialog` with Appearance and Global Menu settings.
pub fn present_preferences_dialog(parent: &adw::ApplicationWindow, app_name: &str) {
    let dialog = adw::PreferencesDialog::builder()
        .title(format!("{app_name} Preferences"))
        .build();

    let appearance_page = adw::PreferencesPage::builder()
        .title("Appearance")
        .icon_name("preferences-desktop-appearance-symbolic")
        .build();

    let style_group = adw::PreferencesGroup::builder()
        .title("GNOME Integration")
        .description("Follows your Fedora GNOME theme and accent color automatically via AdwStyleManager.")
        .build();

    let dark_row = adw::SwitchRow::builder()
        .title("Prefer Dark Style")
        .subtitle("Overrides system appearance when enabled")
        .active(adw::StyleManager::default().is_dark())
        .build();
    dark_row.connect_active_notify(|row| {
        let mgr = adw::StyleManager::default();
        if row.is_active() {
            mgr.set_color_scheme(adw::ColorScheme::ForceDark);
        } else {
            mgr.set_color_scheme(adw::ColorScheme::Default);
        }
    });

    let menu_row = adw::ActionRow::builder()
        .title("Global Top-Bar Menu")
        .subtitle("Exported over D-Bus (org.gtk.Menus) for GNOME Shell top-bar extensions")
        .build();

    style_group.add(&dark_row);
    style_group.add(&menu_row);
    appearance_page.add(&style_group);
    dialog.add(&appearance_page);
    dialog.present(Some(parent));
}

/// Presents a native `AdwAlertDialog` for unsaved-changes confirmation.
pub fn present_unsaved_changes_dialog(
    parent: &adw::ApplicationWindow,
    document_name: &str,
    on_choice: impl Fn(&str) + 'static,
) {
    let dialog = adw::AlertDialog::builder()
        .heading("Save Changes?")
        .body(format!(
            "“{document_name}” contains unsaved changes. Changes which are not saved will be permanently lost."
        ))
        .default_response("save")
        .close_response("cancel")
        .build();
    dialog.add_responses(&[
        ("cancel", "_Cancel"),
        ("discard", "_Discard"),
        ("save", "_Save"),
    ]);
    dialog.set_response_appearance("discard", adw::ResponseAppearance::Destructive);
    dialog.set_response_appearance("save", adw::ResponseAppearance::Suggested);
    dialog.connect_response(None, move |_, response| {
        on_choice(response);
    });
    dialog.present(Some(parent));
}

/// Presents a standard `AdwAboutDialog`.
pub fn present_about_dialog(
    parent: &adw::ApplicationWindow,
    app_name: &str,
    app_id: &str,
    version: &str,
    comments: &str,
) {
    let dialog = adw::AboutDialog::builder()
        .application_name(app_name)
        .application_icon(app_id)
        .version(version)
        .comments(comments)
        .license_type(gtk::License::MitX11)
        .build();
    dialog.present(Some(parent));
}
