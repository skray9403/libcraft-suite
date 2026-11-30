//! Shared pure-Rust engine adapter & command dispatcher for both Fedora (GTK4) and Android (Compose).
//!
//! Each Craft engine (`wordcraft-engine`, `pdfcraft-engine`, `gridcraft-engine`, `figcraft-engine`)
//! plugs into `SuiteCommand` and renders RGBA8 pages/artboards into a flat byte buffer.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CraftAppKind {
    LibWord,
    LibPDF,
    LibGrid,
    LibFig,
}

#[derive(Clone, Debug)]
pub struct SuiteCommand {
    pub id: &'static str,
    pub title: &'static str,
    pub category: &'static str,
}

/// Core shared commands across all 4 LibCraft apps.
pub fn commands_for(app: CraftAppKind) -> Vec<SuiteCommand> {
    match app {
        CraftAppKind::LibWord => vec![
            SuiteCommand { id: "file.open", title: "Open Document…", category: "File" },
            SuiteCommand { id: "file.save", title: "Save Document", category: "File" },
            SuiteCommand { id: "file.exportPdf", title: "Export PDF (Strict)", category: "File" },
            SuiteCommand { id: "format.bold", title: "Toggle Bold", category: "Format" },
            SuiteCommand { id: "format.italic", title: "Toggle Italic", category: "Format" },
            SuiteCommand { id: "insert.table", title: "Insert Table", category: "Insert" },
            SuiteCommand { id: "review.trackChanges", title: "Track Changes", category: "Review" },
        ],
        CraftAppKind::LibPDF => vec![
            SuiteCommand { id: "file.open", title: "Open PDF…", category: "File" },
            SuiteCommand { id: "annot.highlight", title: "Highlight Selection", category: "Annotate" },
            SuiteCommand { id: "annot.note", title: "Add Sticky Note", category: "Annotate" },
            SuiteCommand { id: "tools.ocr", title: "Run OCR", category: "Workflows" },
            SuiteCommand { id: "tools.combine", title: "Combine PDFs…", category: "Workflows" },
            SuiteCommand { id: "tools.redact", title: "Redact Selection", category: "Security" },
        ],
        CraftAppKind::LibGrid => vec![
            SuiteCommand { id: "formula.sum", title: "Insert =SUM()", category: "Formulas" },
            SuiteCommand { id: "format.currency", title: "Format as Currency", category: "Number" },
            SuiteCommand { id: "data.sortAsc", title: "Sort A -> Z", category: "Data" },
            SuiteCommand { id: "pivot.open", title: "Pivot Table Fields", category: "Analyze" },
        ],
        CraftAppKind::LibFig => vec![
            SuiteCommand { id: "tool.frame", title: "Frame Tool (F)", category: "Tools" },
            SuiteCommand { id: "tool.pen", title: "Pen Vector Tool (P)", category: "Tools" },
            SuiteCommand { id: "layout.auto", title: "Add Auto Layout", category: "Design" },
            SuiteCommand { id: "vars.panel", title: "Design Variables", category: "Tokens" },
            SuiteCommand { id: "present.play", title: "Play Prototype", category: "Prototype" },
        ],
    }
}

/// Renders a sample RGBA8 surface (`width * height * 4` bytes) for quick smoke testing on Fedora & Android.
pub fn render_preview_rgba8(width: u32, height: u32, accent_rgb: [u8; 3]) -> Vec<u8> {
    let mut buf = vec![0xFA_u8; (width * height * 4) as usize];
    for y in 0..height {
        for x in 0..width {
            let i = ((y * width + x) * 4) as usize;
            if (40..48).contains(&y) && x >= 48 && x < width.saturating_sub(48) {
                buf[i] = accent_rgb[0];
                buf[i + 1] = accent_rgb[1];
                buf[i + 2] = accent_rgb[2];
            }
            buf[i + 3] = 0xFF;
        }
    }
    buf
}

#[cfg(target_os = "android")]
mod android_jni {
    use jni::JNIEnv;
    use jni::objects::JClass;
    use jni::sys::jstring;

    #[no_mangle]
    pub extern "system" fn Java_io_github_skray9403_libcraft_NativeBridge_engineVersion<'local>(
        env: JNIEnv<'local>,
        _class: JClass<'local>,
    ) -> jstring {
        let out = env
            .new_string(concat!("libcraft-core ", env!("CARGO_PKG_VERSION")))
            .expect("valid JNI string");
        out.into_raw()
    }
}
