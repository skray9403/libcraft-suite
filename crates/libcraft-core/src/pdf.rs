//! Real pure-Rust PDF rendering powered by `hayro` + `hayro-syntax` (shared by Fedora GTK4 & Android JNI).

use std::path::Path;
use std::sync::Arc;

use hayro::hayro_interpret::InterpreterSettings;
use hayro::vello_cpu::color::palette::css::WHITE;
use hayro::{RenderCache, RenderSettings};
use hayro_syntax::Pdf;

/// A single rasterized PDF page in tightly packed RGBA8 format.
#[derive(Clone, Debug)]
pub struct RenderedPdfPage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// An opened PDF document backed by `hayro-syntax`.
pub struct PdfDocument {
    pdf: Pdf,
}

impl PdfDocument {
    /// Parses a PDF from raw bytes in memory.
    pub fn open_bytes(bytes: Vec<u8>) -> Result<Self, String> {
        let pdf = Pdf::new(Arc::new(bytes)).map_err(|e| format!("Failed to parse PDF: {e:?}"))?;
        Ok(Self { pdf })
    }

    /// Reads and parses a PDF from a local filesystem path.
    pub fn open_file(path: &Path) -> Result<Self, String> {
        let bytes = std::fs::read(path).map_err(|e| format!("Failed to read {}: {e}", path.display()))?;
        Self::open_bytes(bytes)
    }

    /// Total number of pages in the PDF.
    pub fn page_count(&self) -> usize {
        self.pdf.pages().len()
    }

    /// Renders `page_index` (0-based) at `scale` (e.g. `1.5` or `2.0`) to an RGBA8 buffer.
    pub fn render_page(&self, page_index: usize, scale: f32) -> Result<RenderedPdfPage, String> {
        let pages = self.pdf.pages();
        let page = pages
            .get(page_index)
            .ok_or_else(|| format!("Page index {page_index} out of range (total {})", pages.len()))?;

        let clamped_scale = scale.clamp(0.5, 4.0);
        let settings = RenderSettings {
            x_scale: clamped_scale,
            y_scale: clamped_scale,
            bg_color: WHITE,
            ..Default::default()
        };
        let pixmap = hayro::render(
            page,
            &RenderCache::new(),
            &InterpreterSettings::default(),
            &settings,
        );
        Ok(RenderedPdfPage {
            width: u32::from(pixmap.width()),
            height: u32::from(pixmap.height()),
            rgba: pixmap.data_as_u8_slice().to_vec(),
        })
    }
}
