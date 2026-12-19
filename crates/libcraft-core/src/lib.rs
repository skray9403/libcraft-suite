//! Shared pure-Rust engine adapter & command dispatcher for both Fedora (GTK4) and Android (Compose).

pub mod fig;
pub mod grid;
pub mod pdf;
pub mod word;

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

pub fn commands_for(app: CraftAppKind) -> Vec<SuiteCommand> {
    match app {
        CraftAppKind::LibWord => vec![
            SuiteCommand { id: "file.open", title: "Open .docx Document…", category: "File" },
            SuiteCommand { id: "file.save", title: "Save .docx Document…", category: "File" },
            SuiteCommand { id: "file.exportPdf", title: "Export Document as PDF…", category: "File" },
            SuiteCommand { id: "edit.undo", title: "Undo", category: "Edit" },
            SuiteCommand { id: "edit.redo", title: "Redo", category: "Edit" },
            SuiteCommand { id: "format.bold", title: "Toggle Bold (**)", category: "Format" },
            SuiteCommand { id: "format.italic", title: "Toggle Italic (*)", category: "Format" },
            SuiteCommand { id: "format.underline", title: "Toggle Underline (__)", category: "Format" },
        ],
        CraftAppKind::LibPDF => vec![
            SuiteCommand { id: "file.open", title: "Open PDF…", category: "File" },
            SuiteCommand { id: "file.save", title: "Save Copy of PDF…", category: "File" },
            SuiteCommand { id: "file.print", title: "Open PDF in System Viewer / Print…", category: "File" },
            SuiteCommand { id: "view.zoomIn", title: "Zoom In", category: "View" },
            SuiteCommand { id: "view.zoomOut", title: "Zoom Out", category: "View" },
            SuiteCommand { id: "view.zoomReset", title: "Reset Zoom (100%)", category: "View" },
        ],
        CraftAppKind::LibGrid => vec![
            SuiteCommand { id: "file.open", title: "Open .xlsx / .csv…", category: "File" },
            SuiteCommand { id: "file.save", title: "Save .xlsx…", category: "File" },
            SuiteCommand { id: "formula.sum", title: "Insert =SUM() into Active Cell", category: "Formulas" },
            SuiteCommand { id: "formula.avg", title: "Insert =AVERAGE() into Active Cell", category: "Formulas" },
        ],
        CraftAppKind::LibFig => vec![
            SuiteCommand { id: "file.open", title: "Open .figcraft…", category: "File" },
            SuiteCommand { id: "file.save", title: "Save .figcraft / Export PNG…", category: "File" },
            SuiteCommand { id: "tool.frame", title: "Add Frame Layer", category: "Tools" },
            SuiteCommand { id: "tool.rect", title: "Add Rectangle Layer", category: "Tools" },
            SuiteCommand { id: "layout.auto", title: "Auto Layout Layers", category: "Design" },
        ],
    }
}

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


/// Maximum uncompressed size allowed for a single ZIP archive entry (32 MiB)
/// to protect against ZIP-bomb decompression DoS on Android and Fedora.
pub(crate) const MAX_ARCHIVE_ENTRY_BYTES: u64 = 32 * 1024 * 1024;

pub(crate) fn read_zip_entry_capped<R: std::io::Read>(
    reader: R,
    entry_name: &str,
) -> Result<String, String> {
    use std::io::Read;
    let mut buf = Vec::new();
    reader
        .take(MAX_ARCHIVE_ENTRY_BYTES + 1)
        .read_to_end(&mut buf)
        .map_err(|e| format!("Failed reading {entry_name}: {e}"))?;
    if buf.len() as u64 > MAX_ARCHIVE_ENTRY_BYTES {
        return Err(format!(
            "{entry_name} exceeds maximum allowed uncompressed size (32 MiB)"
        ));
    }
    String::from_utf8(buf).map_err(|_| format!("{entry_name} is not valid UTF-8"))
}

#[cfg(target_os = "android")]
mod android_jni {
    use jni::JNIEnv;
    use jni::objects::{JByteArray, JClass, JString};
    use jni::sys::{jbyteArray, jfloat, jint, jstring};

    use crate::fig::FigScene;
    use crate::grid::GridDocument;
    use crate::pdf::PdfDocument;
    use crate::word::WordDocument;

    /// Maximum single JNI byte-array payload accepted from managed code (64 MiB).
    const MAX_JNI_INPUT_BYTES: usize = 64 * 1024 * 1024;

    fn read_jbyte_array_capped<'local>(
        env: &JNIEnv<'local>,
        arr: JByteArray<'local>,
    ) -> Option<Vec<u8>> {
        let len = env.get_array_length(&arr).ok()?;
        if len < 0 || (len as usize) > MAX_JNI_INPUT_BYTES {
            return None;
        }
        env.convert_byte_array(arr).ok()
    }

    #[no_mangle]
    pub extern "system" fn Java_io_github_skray9403_libcraft_NativeBridge_engineVersion<'local>(
        env: JNIEnv<'local>,
        _class: JClass<'local>,
    ) -> jstring {
        env.new_string(concat!(
            "libcraft-core ",
            env!("CARGO_PKG_VERSION"),
            " (hayro + OOXML + Calc + tiny-skia)"
        ))
        .map(|s| s.into_raw())
        .unwrap_or(std::ptr::null_mut())
    }

    // --- LibPDF (hayro) ---

    #[no_mangle]
    pub extern "system" fn Java_io_github_skray9403_libcraft_NativeBridge_pdfPageCount<'local>(
        env: JNIEnv<'local>,
        _class: JClass<'local>,
        pdf_bytes: JByteArray<'local>,
    ) -> jint {
        let Some(bytes) = read_jbyte_array_capped(&env, pdf_bytes) else {
            return -1;
        };
        match PdfDocument::open_bytes(bytes) {
            Ok(doc) => doc.page_count() as jint,
            Err(_) => -1,
        }
    }

    #[no_mangle]
    pub extern "system" fn Java_io_github_skray9403_libcraft_NativeBridge_renderPdfPage<'local>(
        env: JNIEnv<'local>,
        _class: JClass<'local>,
        pdf_bytes: JByteArray<'local>,
        page_index: jint,
        scale: jfloat,
    ) -> jbyteArray {
        let empty = || {
            env.byte_array_from_slice(&[])
                .map(|a| a.into_raw())
                .unwrap_or(std::ptr::null_mut())
        };
        if page_index < 0 {
            return empty();
        }
        let Some(bytes) = read_jbyte_array_capped(&env, pdf_bytes) else {
            return empty();
        };
        let Ok(doc) = PdfDocument::open_bytes(bytes) else {
            return empty();
        };
        let Ok(page) = doc.render_page(page_index as usize, scale) else {
            return empty();
        };
        let mut packed = Vec::with_capacity(8 + page.rgba.len());
        packed.extend_from_slice(&page.width.to_be_bytes());
        packed.extend_from_slice(&page.height.to_be_bytes());
        packed.extend_from_slice(&page.rgba);
        env.byte_array_from_slice(&packed)
            .map(|a| a.into_raw())
            .unwrap_or_else(|_| empty())
    }

    // --- LibWord (OOXML .docx) ---

    #[no_mangle]
    pub extern "system" fn Java_io_github_skray9403_libcraft_NativeBridge_wordParseDocx<'local>(
        mut env: JNIEnv<'local>,
        _class: JClass<'local>,
        docx_bytes: JByteArray<'local>,
        title: JString<'local>,
    ) -> jstring {
        let empty = |env: &JNIEnv<'local>| {
            env.new_string("")
                .map(|s| s.into_raw())
                .unwrap_or(std::ptr::null_mut())
        };
        let Some(bytes) = read_jbyte_array_capped(&env, docx_bytes) else {
            return empty(&env);
        };
        let title_str: String = env
            .get_string(&title)
            .map(|s| s.into())
            .unwrap_or_else(|_| "Document.docx".into());
        let Ok(doc) = WordDocument::open_bytes(&bytes, title_str) else {
            return empty(&env);
        };
        let marked = doc.to_marked_text();
        env.new_string(marked)
            .map(|s| s.into_raw())
            .unwrap_or_else(|_| empty(&env))
    }

    #[no_mangle]
    pub extern "system" fn Java_io_github_skray9403_libcraft_NativeBridge_wordBuildDocx<'local>(
        mut env: JNIEnv<'local>,
        _class: JClass<'local>,
        title: JString<'local>,
        marked_text: JString<'local>,
    ) -> jbyteArray {
        let empty = |env: &JNIEnv<'local>| {
            env.byte_array_from_slice(&[])
                .map(|a| a.into_raw())
                .unwrap_or(std::ptr::null_mut())
        };
        let title_str: String = env
            .get_string(&title)
            .map(|s| s.into())
            .unwrap_or_else(|_| "Document.docx".into());
        let text_str: String = match env.get_string(&marked_text) {
            Ok(s) => s.into(),
            Err(_) => return empty(&env),
        };
        let doc = WordDocument::from_marked_text(title_str, &text_str);
        match doc.to_docx_bytes() {
            Ok(bytes) => env
                .byte_array_from_slice(&bytes)
                .map(|a| a.into_raw())
                .unwrap_or_else(|_| empty(&env)),
            Err(_) => empty(&env),
        }
    }

    #[no_mangle]
    pub extern "system" fn Java_io_github_skray9403_libcraft_NativeBridge_wordBuildPdf<'local>(
        mut env: JNIEnv<'local>,
        _class: JClass<'local>,
        title: JString<'local>,
        marked_text: JString<'local>,
    ) -> jbyteArray {
        let empty = |env: &JNIEnv<'local>| {
            env.byte_array_from_slice(&[])
                .map(|a| a.into_raw())
                .unwrap_or(std::ptr::null_mut())
        };
        let title_str: String = env
            .get_string(&title)
            .map(|s| s.into())
            .unwrap_or_else(|_| "Document.pdf".into());
        let text_str: String = match env.get_string(&marked_text) {
            Ok(s) => s.into(),
            Err(_) => return empty(&env),
        };
        let doc = WordDocument::from_marked_text(title_str, &text_str);
        match doc.to_pdf_bytes() {
            Ok(bytes) => env
                .byte_array_from_slice(&bytes)
                .map(|a| a.into_raw())
                .unwrap_or_else(|_| empty(&env)),
            Err(_) => empty(&env),
        }
    }

    #[no_mangle]
    pub extern "system" fn Java_io_github_skray9403_libcraft_NativeBridge_wordStatsJson<'local>(
        mut env: JNIEnv<'local>,
        _class: JClass<'local>,
        marked_text: JString<'local>,
    ) -> jstring {
        let text_str: String = env
            .get_string(&marked_text)
            .map(|s| s.into())
            .unwrap_or_default();
        let doc = WordDocument::from_marked_text("Document.docx", &text_str);
        let json = serde_json::to_string(&doc.stats()).unwrap_or_else(|_| "{}".into());
        env.new_string(json)
            .map(|s| s.into_raw())
            .unwrap_or(std::ptr::null_mut())
    }

    // --- LibGrid (.xlsx / .csv + Formula Calc) ---

    #[no_mangle]
    pub extern "system" fn Java_io_github_skray9403_libcraft_NativeBridge_gridSampleJson<'local>(
        env: JNIEnv<'local>,
        _class: JClass<'local>,
    ) -> jstring {
        let eval = GridDocument::sample().evaluate();
        let json = serde_json::to_string(&eval).unwrap_or_else(|_| "{}".into());
        env.new_string(json)
            .map(|s| s.into_raw())
            .unwrap_or(std::ptr::null_mut())
    }

    #[no_mangle]
    pub extern "system" fn Java_io_github_skray9403_libcraft_NativeBridge_gridEvalJson<'local>(
        mut env: JNIEnv<'local>,
        _class: JClass<'local>,
        raw_grid_json: JString<'local>,
    ) -> jstring {
        let raw: String = env.get_string(&raw_grid_json).map(|s| s.into()).unwrap_or_default();
        let doc: GridDocument = serde_json::from_str(&raw).unwrap_or_else(|_| GridDocument::sample());
        let eval = doc.evaluate();
        let json = serde_json::to_string(&eval).unwrap_or_else(|_| "{}".into());
        env.new_string(json)
            .map(|s| s.into_raw())
            .unwrap_or(std::ptr::null_mut())
    }

    #[no_mangle]
    pub extern "system" fn Java_io_github_skray9403_libcraft_NativeBridge_gridOpenXlsx<'local>(
        mut env: JNIEnv<'local>,
        _class: JClass<'local>,
        xlsx_bytes: JByteArray<'local>,
        title: JString<'local>,
    ) -> jstring {
        let empty = |env: &JNIEnv<'local>| {
            env.new_string("")
                .map(|s| s.into_raw())
                .unwrap_or(std::ptr::null_mut())
        };
        let Some(bytes) = read_jbyte_array_capped(&env, xlsx_bytes) else {
            return empty(&env);
        };
        let title_str: String = env
            .get_string(&title)
            .map(|s| s.into())
            .unwrap_or_else(|_| "Workbook.xlsx".into());
        let Ok(doc) = GridDocument::open_xlsx_bytes(&bytes, title_str) else {
            return empty(&env);
        };
        let json = serde_json::to_string(&doc.evaluate()).unwrap_or_default();
        env.new_string(json)
            .map(|s| s.into_raw())
            .unwrap_or_else(|_| empty(&env))
    }

    #[no_mangle]
    pub extern "system" fn Java_io_github_skray9403_libcraft_NativeBridge_gridOpenCsv<'local>(
        mut env: JNIEnv<'local>,
        _class: JClass<'local>,
        csv_text: JString<'local>,
        title: JString<'local>,
    ) -> jstring {
        let csv: String = env.get_string(&csv_text).map(|s| s.into()).unwrap_or_default();
        let title_str: String = env
            .get_string(&title)
            .map(|s| s.into())
            .unwrap_or_else(|_| "Sheet.csv".into());
        let doc = GridDocument::from_csv(title_str, &csv);
        let json = serde_json::to_string(&doc.evaluate()).unwrap_or_default();
        env.new_string(json)
            .map(|s| s.into_raw())
            .unwrap_or(std::ptr::null_mut())
    }

    #[no_mangle]
    pub extern "system" fn Java_io_github_skray9403_libcraft_NativeBridge_gridBuildXlsx<'local>(
        mut env: JNIEnv<'local>,
        _class: JClass<'local>,
        raw_grid_json: JString<'local>,
    ) -> jbyteArray {
        let empty = |env: &JNIEnv<'local>| {
            env.byte_array_from_slice(&[])
                .map(|a| a.into_raw())
                .unwrap_or(std::ptr::null_mut())
        };
        let raw: String = match env.get_string(&raw_grid_json) {
            Ok(s) => s.into(),
            Err(_) => return empty(&env),
        };
        let doc: GridDocument = match serde_json::from_str(&raw) {
            Ok(d) => d,
            Err(_) => return empty(&env),
        };
        match doc.to_xlsx_bytes() {
            Ok(bytes) => env
                .byte_array_from_slice(&bytes)
                .map(|a| a.into_raw())
                .unwrap_or_else(|_| empty(&env)),
            Err(_) => empty(&env),
        }
    }

    // --- LibFig (.figcraft + tiny-skia) ---

    #[no_mangle]
    pub extern "system" fn Java_io_github_skray9403_libcraft_NativeBridge_figSampleJson<'local>(
        env: JNIEnv<'local>,
        _class: JClass<'local>,
    ) -> jstring {
        let json = serde_json::to_string(&FigScene::sample()).unwrap_or_else(|_| "{}".into());
        env.new_string(json)
            .map(|s| s.into_raw())
            .unwrap_or(std::ptr::null_mut())
    }

    #[no_mangle]
    pub extern "system" fn Java_io_github_skray9403_libcraft_NativeBridge_figParseArchive<'local>(
        mut env: JNIEnv<'local>,
        _class: JClass<'local>,
        fig_bytes: JByteArray<'local>,
        title: JString<'local>,
    ) -> jstring {
        let empty = |env: &JNIEnv<'local>| {
            env.new_string("")
                .map(|s| s.into_raw())
                .unwrap_or(std::ptr::null_mut())
        };
        let Some(bytes) = read_jbyte_array_capped(&env, fig_bytes) else {
            return empty(&env);
        };
        let title_str: String = env
            .get_string(&title)
            .map(|s| s.into())
            .unwrap_or_else(|_| "Design.figcraft".into());
        let Ok(scene) = FigScene::open_bytes(&bytes, title_str) else {
            return empty(&env);
        };
        let json = serde_json::to_string(&scene).unwrap_or_default();
        env.new_string(json)
            .map(|s| s.into_raw())
            .unwrap_or_else(|_| empty(&env))
    }

    #[no_mangle]
    pub extern "system" fn Java_io_github_skray9403_libcraft_NativeBridge_figRenderPage<'local>(
        mut env: JNIEnv<'local>,
        _class: JClass<'local>,
        fig_json: JString<'local>,
        selected_idx: jint,
        scale: jfloat,
    ) -> jbyteArray {
        let empty = |env: &JNIEnv<'local>| {
            env.byte_array_from_slice(&[])
                .map(|a| a.into_raw())
                .unwrap_or(std::ptr::null_mut())
        };
        let raw: String = match env.get_string(&fig_json) {
            Ok(s) => s.into(),
            Err(_) => return empty(&env),
        };
        let scene: FigScene = serde_json::from_str(&raw).unwrap_or_else(|_| FigScene::sample());
        let sel = if selected_idx >= 0 {
            Some(selected_idx as usize)
        } else {
            None
        };
        let Ok(rendered) = scene.render(sel, scale) else {
            return empty(&env);
        };
        let mut packed = Vec::with_capacity(8 + rendered.rgba.len());
        packed.extend_from_slice(&rendered.width.to_be_bytes());
        packed.extend_from_slice(&rendered.height.to_be_bytes());
        packed.extend_from_slice(&rendered.rgba);
        env.byte_array_from_slice(&packed)
            .map(|a| a.into_raw())
            .unwrap_or_else(|_| empty(&env))
    }
}

#[cfg(test)]
mod security_tests {
    use super::*;
    use std::io::Read;

    #[test]
    fn zip_entry_cap_accepts_valid_and_rejects_oversized() {
        let ok = read_zip_entry_capped(b"hello world".as_slice(), "test.xml").unwrap();
        assert_eq!(ok, "hello world");

        let huge = std::io::repeat(b'A').take(MAX_ARCHIVE_ENTRY_BYTES + 16);
        let err = read_zip_entry_capped(huge, "bomb.xml").unwrap_err();
        assert!(err.contains("exceeds maximum allowed uncompressed size"));
    }
}
