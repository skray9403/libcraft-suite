//! AT-SPI accessibility helpers for custom-rendered LibCraft canvases.
//!
//! Custom canvases (`TextureCanvas` and future GridCraft `GtkSnapshot` grids) are invisible to
//! screen readers unless given explicit roles, labels, and (in Phase 2+) `GtkAccessibleText`.

use gtk::prelude::*;

/// Configures baseline AT-SPI metadata for a document/page/artboard canvas widget.
pub fn configure_canvas_a11y(widget: &(impl IsA<gtk::Widget> + IsA<gtk::Accessible>), label: &str, description: &str) {
    widget.update_property(&[
        gtk::accessible::Property::Label(label),
        gtk::accessible::Property::Description(description),
    ]);
}
