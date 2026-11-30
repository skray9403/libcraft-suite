//! GPU-composited RGBA page/artboard viewport (`gdk::MemoryTexture` + `gtk::Picture`) shared by
//! `vello_cpu` (WordCraft), `hayro` (PdfCraft), and `tiny-skia` (FigCraft).

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use gtk::gdk;
use gtk::glib;
use gtk::prelude::*;

use crate::a11y;

/// Performance metrics recorded on every RGBA frame upload (supports v2 frame-time budgets).
#[derive(Clone, Copy, Debug, Default)]
pub struct UploadMetrics {
    pub width: i32,
    pub height: i32,
    pub upload_duration: Duration,
}

/// Scrollable, pinch-zoomable canvas that blits CPU RGBA8 buffers onto the GPU via GSK.
#[derive(Clone)]
pub struct TextureCanvas {
    scroller: gtk::ScrolledWindow,
    picture: gtk::Picture,
    zoom: Rc<Cell<f64>>,
    base_size: Rc<Cell<(i32, i32)>>,
    last_metrics: Rc<RefCell<UploadMetrics>>,
}

impl TextureCanvas {
    pub fn new(accessible_label: &str) -> Self {
        let picture = gtk::Picture::new();
        picture.set_can_shrink(false);
        picture.set_halign(gtk::Align::Center);
        picture.set_valign(gtk::Align::Center);
        picture.set_margin_top(24);
        picture.set_margin_bottom(24);
        picture.set_margin_start(24);
        picture.set_margin_end(24);
        picture.add_css_class("card");

        a11y::configure_canvas_a11y(
            &picture,
            accessible_label,
            "Engine-rendered document or artboard canvas",
        );

        let scroller = gtk::ScrolledWindow::builder()
            .hexpand(true)
            .vexpand(true)
            .child(&picture)
            .build();
        scroller.add_css_class("view");

        let zoom = Rc::new(Cell::new(1.0));
        let base_size = Rc::new(Cell::new((0, 0)));
        let last_metrics = Rc::new(RefCell::new(UploadMetrics::default()));

        // Native Wayland pinch-to-zoom gesture.
        let zoom_gesture = gtk::GestureZoom::new();
        let zoom_start = Rc::new(Cell::new(1.0));
        {
            let zoom = Rc::clone(&zoom);
            let zoom_start = Rc::clone(&zoom_start);
            zoom_gesture.connect_begin(move |_, _| {
                zoom_start.set(zoom.get());
            });
        }
        {
            let zoom = Rc::clone(&zoom);
            let zoom_start = Rc::clone(&zoom_start);
            let base_size = Rc::clone(&base_size);
            let picture = picture.clone();
            zoom_gesture.connect_scale_changed(move |_, scale| {
                let next = (zoom_start.get() * scale).clamp(0.25, 4.0);
                zoom.set(next);
                let (w, h) = base_size.get();
                if w > 0 && h > 0 {
                    picture.set_size_request(
                        (f64::from(w) * next).round() as i32,
                        (f64::from(h) * next).round() as i32,
                    );
                }
            });
        }
        scroller.add_controller(zoom_gesture);

        Self { scroller, picture, zoom, base_size, last_metrics }
    }

    /// Returns the root widget to mount inside `AdwOverlaySplitView` or `AdwTabView`.
    pub fn widget(&self) -> &gtk::ScrolledWindow {
        &self.scroller
    }

    /// Uploads a tightly packed RGBA8 buffer (`width * height * 4` bytes) to a `gdk::MemoryTexture`.
    pub fn set_rgba8(&self, width: i32, height: i32, rgba: Vec<u8>) -> UploadMetrics {
        let start = Instant::now();
        let stride = (width as usize).saturating_mul(4);
        let bytes = glib::Bytes::from_owned(rgba);
        let texture = gdk::MemoryTexture::new(
            width,
            height,
            gdk::MemoryFormat::R8g8b8a8,
            &bytes,
            stride,
        );
        self.base_size.set((width, height));
        self.picture.set_paintable(Some(&texture));
        self.apply_zoom(self.zoom.get());

        let metrics = UploadMetrics { width, height, upload_duration: start.elapsed() };
        *self.last_metrics.borrow_mut() = metrics;
        metrics
    }

    /// Sets the viewport zoom factor (clamped to 25%..400%).
    pub fn set_zoom(&self, factor: f64) -> f64 {
        let clamped = factor.clamp(0.25, 4.0);
        self.zoom.set(clamped);
        self.apply_zoom(clamped);
        clamped
    }

    pub fn zoom(&self) -> f64 {
        self.zoom.get()
    }

    pub fn last_metrics(&self) -> UploadMetrics {
        *self.last_metrics.borrow()
    }

    fn apply_zoom(&self, factor: f64) {
        let (w, h) = self.base_size.get();
        if w > 0 && h > 0 {
            self.picture.set_size_request(
                (f64::from(w) * factor).round() as i32,
                (f64::from(h) * factor).round() as i32,
            );
        }
    }
}
