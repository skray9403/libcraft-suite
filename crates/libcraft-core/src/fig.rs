//! Pure-Rust `.figcraft` document parser & `tiny-skia` 2D vector artboard renderer
//! for LibFig across Android (JNI) and Fedora (GTK4).

use std::io::{Cursor, Read, Write};

use serde::{Deserialize, Serialize};
use tiny_skia::{Color, FillRule, Paint, PathBuilder, Pixmap, Rect, Stroke, Transform};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FigNode {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub fill_hex: String,
    pub corner_radius: f32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FigScene {
    pub title: String,
    pub page_name: String,
    pub width: f32,
    pub height: f32,
    pub bg_hex: String,
    pub nodes: Vec<FigNode>,
}

pub struct RenderedFig {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl FigScene {
    pub fn sample() -> Self {
        Self {
            title: "Mobile App UI.figcraft".into(),
            page_name: "Home Screen (390×620)".into(),
            width: 390.0,
            height: 620.0,
            bg_hex: "#F8F7FC".into(),
            nodes: vec![
                FigNode {
                    id: "n1".into(),
                    name: "Top Floating Pill Chrome".into(),
                    kind: "FRAME".into(),
                    x: 20.0,
                    y: 26.0,
                    width: 350.0,
                    height: 46.0,
                    fill_hex: "#FFFFFF".into(),
                    corner_radius: 23.0,
                },
                FigNode {
                    id: "n2".into(),
                    name: "Hero Feature Card".into(),
                    kind: "RECTANGLE".into(),
                    x: 20.0,
                    y: 92.0,
                    width: 350.0,
                    height: 184.0,
                    fill_hex: "#E9D2FD".into(),
                    corner_radius: 22.0,
                },
                FigNode {
                    id: "n3".into(),
                    name: "Accent Avatar Orb".into(),
                    kind: "ELLIPSE".into(),
                    x: 42.0,
                    y: 116.0,
                    width: 54.0,
                    height: 54.0,
                    fill_hex: "#8430CE".into(),
                    corner_radius: 27.0,
                },
                FigNode {
                    id: "n4".into(),
                    name: "Secondary Metric Card".into(),
                    kind: "RECTANGLE".into(),
                    x: 20.0,
                    y: 294.0,
                    width: 168.0,
                    height: 126.0,
                    fill_hex: "#D3E3FD".into(),
                    corner_radius: 18.0,
                },
                FigNode {
                    id: "n5".into(),
                    name: "Tertiary Metric Card".into(),
                    kind: "RECTANGLE".into(),
                    x: 202.0,
                    y: 294.0,
                    width: 168.0,
                    height: 126.0,
                    fill_hex: "#CEEAD6".into(),
                    corner_radius: 18.0,
                },
                FigNode {
                    id: "n6".into(),
                    name: "324dp Morphing Dock Rail".into(),
                    kind: "FRAME".into(),
                    x: 33.0,
                    y: 544.0,
                    width: 324.0,
                    height: 52.0,
                    fill_hex: "#1E1F22".into(),
                    corner_radius: 26.0,
                },
            ],
        }
    }

    /// Opens a real `.figcraft` ZIP archive (`document.json`) or raw JSON scene.
    pub fn open_bytes(bytes: &[u8], title: impl Into<String>) -> Result<Self, String> {
        let title_s = title.into();
        let json_text = if bytes.starts_with(b"PK\x03\x04") {
            let mut archive = ZipArchive::new(Cursor::new(bytes))
                .map_err(|e| format!("Invalid .figcraft archive: {e}"))?;
            let mut doc = archive
                .by_name("document.json")
                .map_err(|_| "Missing document.json in .figcraft archive".to_string())?;
            let mut s = String::new();
            doc.read_to_string(&mut s).map_err(|e| e.to_string())?;
            s
        } else {
            String::from_utf8(bytes.to_vec()).map_err(|_| "Unsupported .figcraft encoding".to_string())?
        };

        // First try direct FigScene JSON
        if let Ok(scene) = serde_json::from_str::<FigScene>(&json_text) {
            return Ok(scene);
        }

        // Otherwise parse official storytold/figcraft document.json schema
        let val: serde_json::Value =
            serde_json::from_str(&json_text).map_err(|e| format!("Invalid .figcraft JSON: {e}"))?;
        let mut nodes = Vec::new();
        let mut page_name = "Page 1".to_string();
        let mut min_x = f32::INFINITY;
        let mut min_y = f32::INFINITY;
        let mut max_x = 390.0_f32;
        let mut max_y = 620.0_f32;

        if let Some(pages) = val.get("pages").and_then(|p| p.as_array()) {
            if let Some(first_page) = pages.first() {
                if let Some(n) = first_page.get("name").and_then(|v| v.as_str()) {
                    page_name = n.to_string();
                }
                if let Some(raw_nodes) = first_page.get("nodes").and_then(|n| n.as_array()) {
                    collect_figcraft_nodes(raw_nodes, 0.0, 0.0, &mut nodes);
                }
            }
        }

        for n in &nodes {
            min_x = min_x.min(n.x);
            min_y = min_y.min(n.y);
            max_x = max_x.max(n.x + n.width);
            max_y = max_y.max(n.y + n.height);
        }
        if min_x.is_finite() && min_y.is_finite() && (min_x < 0.0 || min_y < 0.0) {
            for n in &mut nodes {
                n.x -= min_x;
                n.y -= min_y;
            }
            max_x -= min_x;
            max_y -= min_y;
        }
        if nodes.is_empty() {
            return Ok(Self::sample());
        }

        Ok(Self {
            title: title_s,
            page_name,
            width: max_x.clamp(320.0, 1800.0),
            height: max_y.clamp(320.0, 1800.0),
            bg_hex: "#F4F3F8".into(),
            nodes,
        })
    }

    pub fn render(&self, selected_idx: Option<usize>, scale: f32) -> Result<RenderedFig, String> {
        let pixmap = self.render_pixmap(selected_idx, scale)?;
        let w = pixmap.width();
        let h = pixmap.height();

        // Convert premultiplied RGBA to straight RGBA8
        let mut rgba = Vec::with_capacity((w * h * 4) as usize);
        for px in pixmap.pixels() {
            let c = px.demultiply();
            rgba.push(c.red());
            rgba.push(c.green());
            rgba.push(c.blue());
            rgba.push(c.alpha());
        }

        Ok(RenderedFig { width: w, height: h, rgba })
    }

    pub fn render_png(&self, selected_idx: Option<usize>, scale: f32) -> Result<Vec<u8>, String> {
        let pixmap = self.render_pixmap(selected_idx, scale)?;
        pixmap
            .encode_png()
            .map_err(|e| format!("PNG encode failed: {e}"))
    }

    /// Serializes the scene into a `.figcraft` ZIP archive (`document.json`).
    pub fn to_figcraft_bytes(&self) -> Result<Vec<u8>, String> {
        let json = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        let mut buf = Cursor::new(Vec::new());
        {
            let mut zip = ZipWriter::new(&mut buf);
            let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
            zip.start_file("document.json", opts)
                .map_err(|e| format!("Zip start_file failed: {e}"))?;
            zip.write_all(&json)
                .map_err(|e| format!("Zip write failed: {e}"))?;
            zip.finish().map_err(|e| format!("Zip finish failed: {e}"))?;
        }
        Ok(buf.into_inner())
    }

    fn render_pixmap(&self, selected_idx: Option<usize>, scale: f32) -> Result<Pixmap, String> {
        let s = scale.clamp(0.5, 3.0);
        let w = (self.width * s).round().clamp(64.0, 2048.0) as u32;
        let h = (self.height * s).round().clamp(64.0, 2048.0) as u32;
        let mut pixmap = Pixmap::new(w, h).ok_or_else(|| "Failed to allocate tiny-skia pixmap".to_string())?;

        pixmap.fill(parse_hex_color(&self.bg_hex, Color::from_rgba8(248, 247, 252, 255)));

        let tf = Transform::from_scale(s, s);
        for (idx, node) in self.nodes.iter().enumerate() {
            let mut paint = Paint::default();
            paint.anti_alias = true;
            paint.set_color(parse_hex_color(&node.fill_hex, Color::from_rgba8(210, 210, 220, 255)));

            let path = if node.kind.eq_ignore_ascii_case("ELLIPSE") {
                build_ellipse_path(node.x, node.y, node.width, node.height)
            } else {
                build_rounded_rect_path(node.x, node.y, node.width, node.height, node.corner_radius)
            };

            if let Some(p) = path {
                pixmap.fill_path(&p, &paint, FillRule::Winding, tf, None);
                // Subtle outline
                let mut stroke_paint = Paint::default();
                stroke_paint.anti_alias = true;
                stroke_paint.set_color(Color::from_rgba8(0, 0, 0, 26));
                let stroke = Stroke { width: 1.0, ..Stroke::default() };
                pixmap.stroke_path(&p, &stroke_paint, &stroke, tf, None);
            }

            // Draw LibFig violet selection bounding box & corner handles
            if selected_idx == Some(idx) {
                if let Some(sel_rect) = Rect::from_xywh(node.x, node.y, node.width.max(1.0), node.height.max(1.0)) {
                    let mut pb = PathBuilder::new();
                    pb.push_rect(sel_rect);
                    if let Some(sp) = pb.finish() {
                        let mut sel_paint = Paint::default();
                        sel_paint.anti_alias = true;
                        sel_paint.set_color(Color::from_rgba8(0x84, 0x30, 0xCE, 0xFF));
                        let stroke = Stroke { width: 2.0, ..Stroke::default() };
                        pixmap.stroke_path(&sp, &sel_paint, &stroke, tf, None);
                    }
                    let corners = [
                        (node.x, node.y),
                        (node.x + node.width, node.y),
                        (node.x, node.y + node.height),
                        (node.x + node.width, node.y + node.height),
                    ];
                    let mut handle_fill = Paint::default();
                    handle_fill.set_color(Color::WHITE);
                    let mut handle_stroke = Paint::default();
                    handle_stroke.set_color(Color::from_rgba8(0x84, 0x30, 0xCE, 0xFF));
                    let stroke = Stroke { width: 1.5, ..Stroke::default() };
                    for (cx, cy) in corners {
                        if let Some(hr) = Rect::from_xywh(cx - 4.0, cy - 4.0, 8.0, 8.0) {
                            let mut hpb = PathBuilder::new();
                            hpb.push_rect(hr);
                            if let Some(hp) = hpb.finish() {
                                pixmap.fill_path(&hp, &handle_fill, FillRule::Winding, tf, None);
                                pixmap.stroke_path(&hp, &handle_stroke, &stroke, tf, None);
                            }
                        }
                    }
                }
            }
        }

        Ok(pixmap)
    }
}

fn collect_figcraft_nodes(
    raw_nodes: &[serde_json::Value],
    ox: f32,
    oy: f32,
    out: &mut Vec<FigNode>,
) {
    for (i, n) in raw_nodes.iter().enumerate() {
        let x = n.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32 + ox;
        let y = n.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32 + oy;
        let w = n.get("width").and_then(|v| v.as_f64()).unwrap_or(120.0) as f32;
        let h = n.get("height").and_then(|v| v.as_f64()).unwrap_or(48.0) as f32;
        let kind = n
            .get("type")
            .or_else(|| n.get("kind"))
            .and_then(|v| v.as_str())
            .unwrap_or("RECTANGLE")
            .to_string();
        let name = n
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("Layer")
            .to_string();
        let id = n
            .get("id")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| format!("node_{i}"));
        let corner_radius = n
            .get("cornerRadius")
            .or_else(|| n.get("corner_radius"))
            .and_then(|v| v.as_f64())
            .unwrap_or(8.0) as f32;
        let fill_hex = extract_fill_hex(n).unwrap_or_else(|| "#D7AEFB".into());

        if out.len() < 48 {
            out.push(FigNode {
                id,
                name,
                kind,
                x,
                y,
                width: w.max(4.0),
                height: h.max(4.0),
                fill_hex,
                corner_radius,
            });
        }
        if let Some(children) = n.get("children").and_then(|c| c.as_array()) {
            collect_figcraft_nodes(children, x, y, out);
        }
    }
}

fn extract_fill_hex(node: &serde_json::Value) -> Option<String> {
    let fills = node.get("fills")?.as_array()?;
    let first = fills.first()?;
    if let Some(hex) = first.get("color").and_then(|c| c.as_str()) {
        return Some(hex.to_string());
    }
    let col = first.get("color")?;
    let r = (col.get("r")?.as_f64()? * 255.0).round().clamp(0.0, 255.0) as u8;
    let g = (col.get("g")?.as_f64()? * 255.0).round().clamp(0.0, 255.0) as u8;
    let b = (col.get("b")?.as_f64()? * 255.0).round().clamp(0.0, 255.0) as u8;
    Some(format!("#{r:02X}{g:02X}{b:02X}"))
}

fn parse_hex_color(hex: &str, fallback: Color) -> Color {
    let h = hex.trim().trim_start_matches('#');
    if h.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&h[0..2], 16),
            u8::from_str_radix(&h[2..4], 16),
            u8::from_str_radix(&h[4..6], 16),
        ) {
            return Color::from_rgba8(r, g, b, 255);
        }
    }
    fallback
}

fn build_ellipse_path(x: f32, y: f32, w: f32, h: f32) -> Option<tiny_skia::Path> {
    let rect = Rect::from_xywh(x, y, w.max(1.0), h.max(1.0))?;
    PathBuilder::from_oval(rect)
}

fn build_rounded_rect_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<tiny_skia::Path> {
    let r = r.min(w * 0.5).min(h * 0.5).max(0.0);
    if r <= 0.5 {
        let rect = Rect::from_xywh(x, y, w.max(1.0), h.max(1.0))?;
        let mut pb = PathBuilder::new();
        pb.push_rect(rect);
        return pb.finish();
    }
    let k = 0.5522848 * r;
    let mut pb = PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
    pb.line_to(x, y + r);
    pb.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    pb.close();
    pb.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_fig_renders_tiny_skia_rgba8() {
        let scene = FigScene::sample();
        let rendered = scene.render(Some(1), 1.5).expect("render fig");
        assert!(rendered.width > 500 && rendered.height > 800);
        assert_eq!(rendered.rgba.len(), (rendered.width * rendered.height * 4) as usize);
    }

    #[test]
    fn figcraft_roundtrip_preserves_nodes() {
        let scene = FigScene::sample();
        let bytes = scene.to_figcraft_bytes().expect("serialize figcraft");
        let parsed = FigScene::open_bytes(&bytes, "Roundtrip.figcraft").expect("parse figcraft");
        assert_eq!(parsed.nodes.len(), scene.nodes.len());
        assert_eq!(parsed.page_name, scene.page_name);
    }
}
