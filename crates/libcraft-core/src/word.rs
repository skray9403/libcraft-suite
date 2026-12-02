//! Pure-Rust OOXML (`.docx`) document model, reader, writer, outline extractor, and stats engine.
//! Shared identically by Fedora (GTK4 TextView / Pango) and Android (Jetpack Compose via JNI).

use std::io::{Cursor, Read, Write};
use std::path::Path;

use quick_xml::events::Event;
use quick_xml::Reader;
use serde::{Deserialize, Serialize};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ParagraphStyle {
    Normal,
    Title,
    Heading1,
    Heading2,
    Heading3,
    ListBullet,
}

impl ParagraphStyle {
    pub fn heading_level(self) -> Option<u8> {
        match self {
            ParagraphStyle::Title => Some(0),
            ParagraphStyle::Heading1 => Some(1),
            ParagraphStyle::Heading2 => Some(2),
            ParagraphStyle::Heading3 => Some(3),
            _ => None,
        }
    }

    pub fn from_ooxml_style_id(id: &str) -> Self {
        let lower = id.to_ascii_lowercase();
        if lower == "title" {
            ParagraphStyle::Title
        } else if lower == "heading1" || lower == "heading 1" || lower == "1" {
            ParagraphStyle::Heading1
        } else if lower == "heading2" || lower == "heading 2" || lower == "2" {
            ParagraphStyle::Heading2
        } else if lower == "heading3" || lower == "heading 3" || lower == "3" {
            ParagraphStyle::Heading3
        } else if lower.contains("list") {
            ParagraphStyle::ListBullet
        } else {
            ParagraphStyle::Normal
        }
    }

    pub fn to_ooxml_style_id(self) -> Option<&'static str> {
        match self {
            ParagraphStyle::Normal => None,
            ParagraphStyle::Title => Some("Title"),
            ParagraphStyle::Heading1 => Some("Heading1"),
            ParagraphStyle::Heading2 => Some("Heading2"),
            ParagraphStyle::Heading3 => Some("Heading3"),
            ParagraphStyle::ListBullet => Some("ListParagraph"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WordRun {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
}

impl WordRun {
    pub fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            bold: false,
            italic: false,
            underline: false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WordParagraph {
    pub style: ParagraphStyle,
    pub runs: Vec<WordRun>,
}

impl WordParagraph {
    pub fn plain(style: ParagraphStyle, text: impl Into<String>) -> Self {
        Self {
            style,
            runs: vec![WordRun::plain(text)],
        }
    }

    pub fn plain_text(&self) -> String {
        let mut out = String::new();
        for run in &self.runs {
            out.push_str(&run.text);
        }
        out
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WordStats {
    pub words: usize,
    pub chars: usize,
    pub paragraphs: usize,
    pub headings: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WordHeading {
    pub paragraph_index: usize,
    pub level: u8,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WordDocument {
    pub title: String,
    pub paragraphs: Vec<WordParagraph>,
}

impl WordDocument {
    /// Default sample document shown before opening a `.docx` file.
    pub fn sample() -> Self {
        Self {
            title: "Open Studio Handbook.docx".into(),
            paragraphs: vec![
                WordParagraph::plain(ParagraphStyle::Title, "The Open Studio Handbook"),
                WordParagraph::plain(ParagraphStyle::Heading1, "1. Why share a studio?"),
                WordParagraph {
                    style: ParagraphStyle::Normal,
                    runs: vec![
                        WordRun::plain("Every Thursday evening the old print shop on Alder Street fills with people who make things. "),
                        WordRun {
                            text: "LibWord".into(),
                            bold: true,
                            italic: false,
                            underline: false,
                        },
                        WordRun::plain(" reads and writes native "),
                        WordRun {
                            text: ".docx".into(),
                            bold: false,
                            italic: true,
                            underline: false,
                        },
                        WordRun::plain(" OOXML documents using a shared pure-Rust engine across Fedora GTK4 and Android Jetpack Compose."),
                    ],
                },
                WordParagraph::plain(ParagraphStyle::Heading2, "What we agree on"),
                WordParagraph::plain(ParagraphStyle::ListBullet, "Leave every workbench cleaner than you found it."),
                WordParagraph::plain(ParagraphStyle::ListBullet, "Label shared tools, inks, and paper stock clearly."),
                WordParagraph::plain(ParagraphStyle::Heading1, "2. Membership & Editing"),
                WordParagraph::plain(
                    ParagraphStyle::Normal,
                    "Press Ctrl+O to open any .docx file, edit live with native IME, clipboard, and Bold/Italic/Underline formatting, then press Ctrl+S to save a standard .docx file.",
                ),
            ],
        }
    }

    pub fn open_file(path: &Path) -> Result<Self, String> {
        let bytes = std::fs::read(path).map_err(|e| format!("Failed to read {}: {e}", path.display()))?;
        let title = path
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "Document.docx".into());
        Self::open_bytes(&bytes, title)
    }

    pub fn open_bytes(bytes: &[u8], title: impl Into<String>) -> Result<Self, String> {
        let cursor = Cursor::new(bytes);
        let mut archive = ZipArchive::new(cursor).map_err(|e| format!("Invalid .docx archive: {e}"))?;

        let mut xml = String::new();
        {
            let mut doc_entry = archive
                .by_name("word/document.xml")
                .map_err(|_| "Missing word/document.xml in .docx archive".to_string())?;
            doc_entry
                .read_to_string(&mut xml)
                .map_err(|e| format!("Failed reading word/document.xml: {e}"))?;
        }

        let paragraphs = parse_document_xml(&xml)?;
        Ok(Self {
            title: title.into(),
            paragraphs,
        })
    }

    pub fn save_file(&self, path: &Path) -> Result<(), String> {
        let bytes = self.to_docx_bytes()?;
        std::fs::write(path, bytes).map_err(|e| format!("Failed to write {}: {e}", path.display()))
    }

    pub fn to_docx_bytes(&self) -> Result<Vec<u8>, String> {
        let mut buf = Cursor::new(Vec::new());
        {
            let mut zip = ZipWriter::new(&mut buf);
            let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

            zip.start_file("[Content_Types].xml", opts)
                .map_err(|e| e.to_string())?;
            zip.write_all(CONTENT_TYPES_XML.as_bytes())
                .map_err(|e| e.to_string())?;

            zip.start_file("_rels/.rels", opts)
                .map_err(|e| e.to_string())?;
            zip.write_all(ROOT_RELS_XML.as_bytes())
                .map_err(|e| e.to_string())?;

            zip.start_file("word/_rels/document.xml.rels", opts)
                .map_err(|e| e.to_string())?;
            zip.write_all(DOCUMENT_RELS_XML.as_bytes())
                .map_err(|e| e.to_string())?;

            zip.start_file("word/styles.xml", opts)
                .map_err(|e| e.to_string())?;
            zip.write_all(STYLES_XML.as_bytes())
                .map_err(|e| e.to_string())?;

            zip.start_file("word/document.xml", opts)
                .map_err(|e| e.to_string())?;
            let doc_xml = self.render_document_xml();
            zip.write_all(doc_xml.as_bytes())
                .map_err(|e| e.to_string())?;

            zip.finish().map_err(|e| e.to_string())?;
        }
        Ok(buf.into_inner())
    }

    pub fn stats(&self) -> WordStats {
        let mut words = 0_usize;
        let mut chars = 0_usize;
        let mut headings = 0_usize;
        for p in &self.paragraphs {
            if p.style.heading_level().is_some() && !p.plain_text().trim().is_empty() {
                headings += 1;
            }
            for r in &p.runs {
                words += r.text.split_whitespace().count();
                chars += r.text.chars().count();
            }
        }
        WordStats {
            words,
            chars,
            paragraphs: self.paragraphs.len(),
            headings,
        }
    }

    pub fn headings(&self) -> Vec<WordHeading> {
        let mut out = Vec::new();
        for (idx, p) in self.paragraphs.iter().enumerate() {
            if let Some(level) = p.style.heading_level() {
                let text = p.plain_text().trim().to_string();
                if !text.is_empty() {
                    out.push(WordHeading {
                        paragraph_index: idx,
                        level,
                        text,
                    });
                }
            }
        }
        out
    }

    /// Converts document to markdown-flavored rich text (`# `, `## `, `### `, `- `, `**bold**`, `*italic*`, `__underline__`)
    /// so inline styles round-trip cleanly between mobile Compose and OOXML `.docx`.
    pub fn to_marked_text(&self) -> String {
        let mut lines = Vec::with_capacity(self.paragraphs.len());
        for p in &self.paragraphs {
            let mut body = String::new();
            for r in &p.runs {
                let mut t = r.text.clone();
                if r.underline {
                    t = format!("__{t}__");
                }
                if r.italic {
                    t = format!("*{t}*");
                }
                if r.bold {
                    t = format!("**{t}**");
                }
                body.push_str(&t);
            }
            let line = match p.style {
                ParagraphStyle::Title => format!("# {body}"),
                ParagraphStyle::Heading1 => format!("## {body}"),
                ParagraphStyle::Heading2 => format!("### {body}"),
                ParagraphStyle::Heading3 => format!("#### {body}"),
                ParagraphStyle::ListBullet => format!("- {body}"),
                ParagraphStyle::Normal => body,
            };
            lines.push(line);
        }
        lines.join("\n")
    }

    /// Reconstructs a `WordDocument` with inline bold/italic/underline runs from marked text.
    pub fn from_marked_text(title: impl Into<String>, text: &str) -> Self {
        let mut paragraphs = Vec::new();
        for raw in text.lines() {
            let (style, body) = if let Some(rest) = raw.strip_prefix("#### ") {
                (ParagraphStyle::Heading3, rest)
            } else if let Some(rest) = raw.strip_prefix("### ") {
                (ParagraphStyle::Heading2, rest)
            } else if let Some(rest) = raw.strip_prefix("## ") {
                (ParagraphStyle::Heading1, rest)
            } else if let Some(rest) = raw.strip_prefix("# ") {
                (ParagraphStyle::Title, rest)
            } else if let Some(rest) = raw.strip_prefix("- ").or_else(|| raw.strip_prefix("• ")) {
                (ParagraphStyle::ListBullet, rest)
            } else {
                (ParagraphStyle::Normal, raw)
            };
            paragraphs.push(WordParagraph {
                style,
                runs: parse_inline_runs(body),
            });
        }
        if paragraphs.is_empty() {
            paragraphs.push(WordParagraph::plain(ParagraphStyle::Normal, ""));
        }
        Self {
            title: title.into(),
            paragraphs,
        }
    }

    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string(self).map_err(|e| e.to_string())
    }

    /// Exports the document to a multi-page PDF 1.4 byte stream using standard Type1 Helvetica fonts.
    pub fn to_pdf_bytes(&self) -> Result<Vec<u8>, String> {
        const PAGE_W: f32 = 595.0;
        const PAGE_H: f32 = 842.0;
        const MARGIN_X: f32 = 56.0;
        const TOP_Y: f32 = 786.0;
        const BOTTOM_Y: f32 = 56.0;

        let mut pages: Vec<String> = vec![String::new()];
        let mut y = TOP_Y;

        for para in &self.paragraphs {
            let (font_size, is_heading_bold, extra_gap) = match para.style {
                ParagraphStyle::Title => (22.0_f32, true, 10.0_f32),
                ParagraphStyle::Heading1 => (16.0, true, 8.0),
                ParagraphStyle::Heading2 => (13.0, true, 6.0),
                ParagraphStyle::Heading3 => (11.5, true, 4.0),
                ParagraphStyle::ListBullet | ParagraphStyle::Normal => (11.0, false, 4.0),
            };
            let line_height = font_size * 1.42;
            let max_chars = ((PAGE_W - 2.0 * MARGIN_X) / (font_size * 0.52)).max(20.0) as usize;
            let first_bold = is_heading_bold || para.runs.first().is_some_and(|r| r.bold);
            let first_italic = !is_heading_bold && para.runs.first().is_some_and(|r| r.italic);
            let font_name = if first_bold {
                "/F2"
            } else if first_italic {
                "/F3"
            } else {
                "/F1"
            };

            let mut text = if para.style == ParagraphStyle::ListBullet {
                String::from("- ")
            } else {
                String::new()
            };
            text.push_str(&para.plain_text());

            let wrapped = wrap_pdf_lines(&text, max_chars);
            for line in wrapped {
                if y - line_height < BOTTOM_Y {
                    pages.push(String::new());
                    y = TOP_Y;
                }
                let escaped = escape_pdf_text(&line);
                if let Some(cur_stream) = pages.last_mut() {
                    cur_stream.push_str(&format!(
                        "BT {font_name} {font_size:.1} Tf {MARGIN_X:.1} {y:.1} Td ({escaped}) Tj ET\n"
                    ));
                }
                y -= line_height;
            }
            y -= extra_gap;
        }

        // Build PDF objects:
        // 1: Catalog, 2: Pages, 3: F1 (Helvetica), 4: F2 (Helvetica-Bold), 5: F3 (Helvetica-Oblique)
        // Then per page: (Page obj, Content stream obj)
        let mut objects: Vec<Vec<u8>> = Vec::new();
        let page_count = pages.len();
        let mut page_ids = Vec::with_capacity(page_count);
        for i in 0..page_count {
            page_ids.push(6 + i * 2);
        }

        objects.push(b"<< /Type /Catalog /Pages 2 0 R >>".to_vec());
        let kids: Vec<String> = page_ids.iter().map(|id| format!("{id} 0 R")).collect();
        objects.push(
            format!(
                "<< /Type /Pages /Kids [{}] /Count {} >>",
                kids.join(" "),
                page_count
            )
            .into_bytes(),
        );
        objects.push(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_vec());
        objects.push(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold >>".to_vec());
        objects.push(b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Oblique >>".to_vec());

        for (i, stream) in pages.iter().enumerate() {
            let content_id = 6 + i * 2 + 1;
            let page_obj = format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {PAGE_W:.0} {PAGE_H:.0}] /Resources << /Font << /F1 3 0 R /F2 4 0 R /F3 5 0 R >> >> /Contents {content_id} 0 R >>"
            );
            objects.push(page_obj.into_bytes());

            let mut content_obj = format!("<< /Length {} >>\nstream\n", stream.len()).into_bytes();
            content_obj.extend_from_slice(stream.as_bytes());
            content_obj.extend_from_slice(b"endstream");
            objects.push(content_obj);
        }

        let mut pdf = Vec::from(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".as_slice());
        let mut offsets = Vec::with_capacity(objects.len() + 1);
        offsets.push(0_usize);
        for (idx, body) in objects.iter().enumerate() {
            offsets.push(pdf.len());
            pdf.extend_from_slice(format!("{} 0 obj\n", idx + 1).as_bytes());
            pdf.extend_from_slice(body);
            pdf.extend_from_slice(b"\nendobj\n");
        }

        let xref_offset = pdf.len();
        pdf.extend_from_slice(format!("xref\n0 {}\n", objects.len() + 1).as_bytes());
        pdf.extend_from_slice(b"0000000000 65535 f \n");
        for off in offsets.iter().skip(1) {
            pdf.extend_from_slice(format!("{off:010} 00000 n \n").as_bytes());
        }
        pdf.extend_from_slice(
            format!(
                "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_offset}\n%%EOF\n",
                objects.len() + 1
            )
            .as_bytes(),
        );
        Ok(pdf)
    }

    fn render_document_xml(&self) -> String {
        let mut out = String::from(
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
"#,
        );
        for p in &self.paragraphs {
            out.push_str("    <w:p>");
            if let Some(style_id) = p.style.to_ooxml_style_id() {
                out.push_str(&format!(r#"<w:pPr><w:pStyle w:val="{style_id}"/></w:pPr>"#));
            }
            let prefix_bullet = p.style == ParagraphStyle::ListBullet;
            if prefix_bullet {
                out.push_str(r#"<w:r><w:t xml:space="preserve">• </w:t></w:r>"#);
            }
            for r in &p.runs {
                out.push_str("<w:r>");
                if r.bold || r.italic || r.underline {
                    out.push_str("<w:rPr>");
                    if r.bold {
                        out.push_str("<w:b/>");
                    }
                    if r.italic {
                        out.push_str("<w:i/>");
                    }
                    if r.underline {
                        out.push_str(r#"<w:u w:val="single"/>"#);
                    }
                    out.push_str("</w:rPr>");
                }
                out.push_str(r#"<w:t xml:space="preserve">"#);
                out.push_str(&xml_escape(&r.text));
                out.push_str("</w:t></w:r>");
            }
            out.push_str("</w:p>\n");
        }
        out.push_str(
            r#"    <w:sectPr><w:pgSz w:w="11906" w:h="16838"/><w:pgMar w:top="1440" w:right="1440" w:bottom="1440" w:left="1440"/></w:sectPr>
  </w:body>
</w:document>
"#,
        );
        out
    }
}


fn parse_inline_runs(input: &str) -> Vec<WordRun> {
    let mut runs: Vec<WordRun> = Vec::new();
    let mut cur = String::new();
    let mut bold = false;
    let mut italic = false;
    let mut underline = false;
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;

    let flush = |runs: &mut Vec<WordRun>, cur: &mut String, b: bool, it: bool, u: bool| {
        if !cur.is_empty() {
            runs.push(WordRun {
                text: std::mem::take(cur),
                bold: b,
                italic: it,
                underline: u,
            });
        }
    };

    while i < chars.len() {
        if i + 1 < chars.len() && chars[i] == '*' && chars[i + 1] == '*' {
            flush(&mut runs, &mut cur, bold, italic, underline);
            bold = !bold;
            i += 2;
        } else if i + 1 < chars.len() && chars[i] == '_' && chars[i + 1] == '_' {
            flush(&mut runs, &mut cur, bold, italic, underline);
            underline = !underline;
            i += 2;
        } else if chars[i] == '*' {
            flush(&mut runs, &mut cur, bold, italic, underline);
            italic = !italic;
            i += 1;
        } else {
            cur.push(chars[i]);
            i += 1;
        }
    }
    flush(&mut runs, &mut cur, bold, italic, underline);
    if runs.is_empty() {
        runs.push(WordRun::plain(""));
    }
    runs
}

fn local_name(name: &[u8]) -> &[u8] {
    match name.iter().rposition(|&b| b == b':') {
        Some(pos) => &name[pos + 1..],
        None => name,
    }
}

fn attr_val(e: &quick_xml::events::BytesStart<'_>, target: &[u8]) -> Option<String> {
    for attr in e.attributes().flatten() {
        if local_name(attr.key.as_ref()) == target {
            if let Ok(v) = attr.unescape_value() {
                return Some(v.into_owned());
            }
        }
    }
    None
}

fn is_toggle_on(e: &quick_xml::events::BytesStart<'_>) -> bool {
    match attr_val(e, b"val") {
        Some(v) => !matches!(v.to_ascii_lowercase().as_str(), "0" | "false" | "none" | "off"),
        None => true,
    }
}

fn parse_document_xml(xml: &str) -> Result<Vec<WordParagraph>, String> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(false);

    let mut paragraphs: Vec<WordParagraph> = Vec::new();
    let mut cur_para: Option<WordParagraph> = None;
    let mut in_run = false;
    let mut in_text = false;
    let mut run_bold = false;
    let mut run_italic = false;
    let mut run_underline = false;
    let mut run_text = String::new();

    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => match local_name(e.name().as_ref()) {
                b"p" => {
                    cur_para = Some(WordParagraph {
                        style: ParagraphStyle::Normal,
                        runs: Vec::new(),
                    });
                }
                b"pStyle" => {
                    if let (Some(p), Some(val)) = (cur_para.as_mut(), attr_val(e, b"val")) {
                        p.style = ParagraphStyle::from_ooxml_style_id(&val);
                    }
                }
                b"numPr" => {
                    if let Some(p) = cur_para.as_mut() {
                        if p.style == ParagraphStyle::Normal {
                            p.style = ParagraphStyle::ListBullet;
                        }
                    }
                }
                b"r" => {
                    in_run = true;
                    run_bold = false;
                    run_italic = false;
                    run_underline = false;
                    run_text.clear();
                }
                b"b" if in_run => run_bold = is_toggle_on(e),
                b"i" if in_run => run_italic = is_toggle_on(e),
                b"u" if in_run => run_underline = is_toggle_on(e),
                b"t" if in_run => in_text = true,
                _ => {}
            },
            Ok(Event::Empty(ref e)) => match local_name(e.name().as_ref()) {
                b"pStyle" => {
                    if let (Some(p), Some(val)) = (cur_para.as_mut(), attr_val(e, b"val")) {
                        p.style = ParagraphStyle::from_ooxml_style_id(&val);
                    }
                }
                b"numPr" => {
                    if let Some(p) = cur_para.as_mut() {
                        if p.style == ParagraphStyle::Normal {
                            p.style = ParagraphStyle::ListBullet;
                        }
                    }
                }
                b"b" if in_run => run_bold = is_toggle_on(e),
                b"i" if in_run => run_italic = is_toggle_on(e),
                b"u" if in_run => run_underline = is_toggle_on(e),
                b"tab" if in_run => run_text.push('\t'),
                b"br" | b"cr" if in_run => run_text.push('\n'),
                _ => {}
            },
            Ok(Event::Text(e)) if in_text => {
                if let Ok(t) = e.unescape() {
                    run_text.push_str(&t);
                }
            }
            Ok(Event::End(ref e)) => match local_name(e.name().as_ref()) {
                b"t" => in_text = false,
                b"r" => {
                    if let Some(p) = cur_para.as_mut() {
                        if !run_text.is_empty() {
                            // Strip synthetic bullet prefix if already marked ListBullet
                            let cleaned = if p.style == ParagraphStyle::ListBullet && p.runs.is_empty() {
                                run_text.strip_prefix("• ").unwrap_or(&run_text).to_string()
                            } else {
                                run_text.clone()
                            };
                            if !cleaned.is_empty() {
                                p.runs.push(WordRun {
                                    text: cleaned,
                                    bold: run_bold,
                                    italic: run_italic,
                                    underline: run_underline,
                                });
                            }
                        }
                    }
                    in_run = false;
                    in_text = false;
                    run_text.clear();
                }
                b"p" => {
                    if let Some(p) = cur_para.take() {
                        paragraphs.push(p);
                    }
                }
                _ => {}
            },
            Ok(Event::Eof) => break,
            Err(err) => return Err(format!("XML parse error in word/document.xml: {err}")),
            _ => {}
        }
        buf.clear();
    }

    if paragraphs.is_empty() {
        paragraphs.push(WordParagraph::plain(ParagraphStyle::Normal, ""));
    }
    Ok(paragraphs)
}

fn xml_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

const CONTENT_TYPES_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
  <Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/>
</Types>
"#;

const ROOT_RELS_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
</Relationships>
"#;

const DOCUMENT_RELS_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>
</Relationships>
"#;

const STYLES_XML: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:style w:type="paragraph" w:default="1" w:styleId="Normal">
    <w:name w:val="Normal"/>
    <w:rPr><w:sz w:val="22"/></w:rPr>
  </w:style>
  <w:style w:type="paragraph" w:styleId="Title">
    <w:name w:val="Title"/>
    <w:basedOn w:val="Normal"/>
    <w:rPr><w:b/><w:sz w:val="44"/></w:rPr>
  </w:style>
  <w:style w:type="paragraph" w:styleId="Heading1">
    <w:name w:val="heading 1"/>
    <w:basedOn w:val="Normal"/>
    <w:rPr><w:b/><w:sz w:val="32"/></w:rPr>
  </w:style>
  <w:style w:type="paragraph" w:styleId="Heading2">
    <w:name w:val="heading 2"/>
    <w:basedOn w:val="Normal"/>
    <w:rPr><w:b/><w:sz w:val="26"/></w:rPr>
  </w:style>
  <w:style w:type="paragraph" w:styleId="Heading3">
    <w:name w:val="heading 3"/>
    <w:basedOn w:val="Normal"/>
    <w:rPr><w:b/><w:sz w:val="24"/></w:rPr>
  </w:style>
  <w:style w:type="paragraph" w:styleId="ListParagraph">
    <w:name w:val="List Paragraph"/>
    <w:basedOn w:val="Normal"/>
  </w:style>
</w:styles>
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn docx_roundtrip_preserves_styles_runs_and_stats() {
        let doc = WordDocument::sample();
        let bytes = doc.to_docx_bytes().expect("serialize docx");
        let parsed = WordDocument::open_bytes(&bytes, "Roundtrip.docx").expect("parse docx");

        assert_eq!(parsed.paragraphs.len(), doc.paragraphs.len());
        assert_eq!(parsed.paragraphs[0].style, ParagraphStyle::Title);
        assert_eq!(parsed.paragraphs[1].style, ParagraphStyle::Heading1);
        assert_eq!(parsed.paragraphs[3].style, ParagraphStyle::Heading2);
        assert_eq!(parsed.paragraphs[4].style, ParagraphStyle::ListBullet);

        // Verify bold & italic runs survived round-trip
        assert!(parsed.paragraphs[2].runs.iter().any(|r| r.bold && r.text == "LibWord"));
        assert!(parsed.paragraphs[2].runs.iter().any(|r| r.italic && r.text == ".docx"));

        let s1 = doc.stats();
        let s2 = parsed.stats();
        assert_eq!(s1.words, s2.words);
        assert_eq!(s1.headings, s2.headings);
        assert!(s2.headings >= 4);
    }

    #[test]
    fn marked_text_roundtrip() {
        let src = "# Title Line\n## Section One\nBody text here\n- First item";
        let doc = WordDocument::from_marked_text("Notes.docx", src);
        assert_eq!(doc.headings().len(), 2);
        assert_eq!(doc.paragraphs[3].style, ParagraphStyle::ListBullet);
        assert_eq!(doc.to_marked_text(), src);

        let rich = "Normal **bold** and *italic* and __under__";
        let rdoc = WordDocument::from_marked_text("Rich.docx", rich);
        let bytes = rdoc.to_docx_bytes().expect("docx bytes");
        let reparsed = WordDocument::open_bytes(&bytes, "Rich.docx").expect("reparse");
        assert!(reparsed.paragraphs[0].runs.iter().any(|r| r.bold && r.text == "bold"));
        assert!(reparsed.paragraphs[0].runs.iter().any(|r| r.italic && r.text == "italic"));
        assert!(reparsed.paragraphs[0].runs.iter().any(|r| r.underline && r.text == "under"));
    }

    #[test]
    fn pdf_export_parses_in_hayro() {
        let doc = WordDocument::sample();
        let pdf_bytes = doc.to_pdf_bytes().expect("export pdf");
        let pdf = crate::pdf::PdfDocument::open_bytes(pdf_bytes).expect("parse exported pdf");
        assert!(pdf.page_count() >= 1);
    }
}

fn wrap_pdf_lines(text: &str, max_chars: usize) -> Vec<String> {
    if text.trim().is_empty() {
        return vec![String::new()];
    }
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        if current.is_empty() {
            current.push_str(word);
        } else if current.len() + 1 + word.len() <= max_chars {
            current.push(' ');
            current.push_str(word);
        } else {
            lines.push(std::mem::take(&mut current));
            current.push_str(word);
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

fn escape_pdf_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '(' => out.push_str("\\("),
            ')' => out.push_str("\\)"),
            '•' => out.push('-'),
            '–' | '—' => out.push('-'),
            c if c.is_ascii() && !c.is_ascii_control() => out.push(c),
            _ => out.push(' '),
        }
    }
    out
}
