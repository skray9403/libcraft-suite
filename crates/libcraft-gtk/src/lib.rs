//! Shared native GTK 4.14+ and libadwaita 1.5+ shell for the LibCraft GNOME suite
//! (LibPDF, LibWord, LibGrid, and LibFig).
//!
//! Design baseline (v2 spec):
//! - GTK >= 4.14 (`GtkFileDialog`, `GtkAccessibleText`, `GtkPopoverMenuBar`)
//! - libadwaita >= 1.5 (`AdwDialog`, `AdwPreferencesDialog`, `AdwAlertDialog`, `AdwOverlaySplitView`)
//! - Global menu export via `app.set_menubar(...)` (`org.gtk.Menus` over D-Bus) with optional
//!   in-window `GtkPopoverMenuBar` fallback.

pub mod a11y;
pub mod canvas;
pub mod dialogs;
pub mod icons;
pub mod menubar;
pub mod palette;
pub mod shell;

pub use adw;
pub use gtk;

/// Minimum GTK4 version required by the LibCraft v2 baseline.
pub const MIN_GTK_VERSION: (u32, u32) = (4, 14);
/// Minimum libadwaita version required by the LibCraft v2 baseline.
pub const MIN_ADW_VERSION: (u32, u32) = (1, 5);

/// Checks whether the runtime GTK/libadwaita libraries satisfy the v2 baseline.
pub fn runtime_versions() -> ((u32, u32, u32), (u32, u32, u32)) {
    let gtk_ver = (gtk::major_version(), gtk::minor_version(), gtk::micro_version());
    let adw_ver = (adw::major_version(), adw::minor_version(), adw::micro_version());
    (gtk_ver, adw_ver)
}
