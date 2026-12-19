use std::cell::{Cell, RefCell};
use std::path::Path;
use std::rc::Rc;

use libcraft_core::fig::FigScene;
use libcraft_gtk::adw::prelude::*;
use libcraft_gtk::canvas::TextureCanvas;
use libcraft_gtk::{adw, gtk};

#[derive(Clone)]
pub struct FigViewState {
    pub scene: Rc<RefCell<FigScene>>,
    pub selected_idx: Rc<Cell<Option<usize>>>,
    pub scale: Rc<Cell<f32>>,
}

impl FigViewState {
    pub fn new() -> Self {
        Self {
            scene: Rc::new(RefCell::new(FigScene::sample())),
            selected_idx: Rc::new(Cell::new(Some(0))),
            scale: Rc::new(Cell::new(1.5)),
        }
    }

    pub fn render_to_canvas(&self, canvas: &TextureCanvas) -> Result<(u32, u32, f64), String> {
        let rendered = self
            .scene
            .borrow()
            .render(self.selected_idx.get(), self.scale.get())?;
        let metrics = canvas.set_rgba8(
            rendered.width as i32,
            rendered.height as i32,
            rendered.rgba,
        );
        Ok((
            rendered.width,
            rendered.height,
            metrics.upload_duration.as_secs_f64() * 1000.0,
        ))
    }

    pub fn load_from_path(&self, path: &Path) -> Result<String, String> {
        let title = path
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "Design.figcraft".into());
        let bytes = std::fs::read(path).map_err(|e| format!("Read .figcraft failed: {e}"))?;
        let scene = FigScene::open_bytes(&bytes, &title)?;
        let first_sel = if scene.nodes.is_empty() { None } else { Some(0) };
        *self.scene.borrow_mut() = scene;
        self.selected_idx.set(first_sel);
        Ok(title)
    }

    pub fn zoom_by(&self, delta: f32) {
        let next = (self.scale.get() + delta).clamp(0.5, 4.0);
        self.scale.set(next);
    }

    pub fn reset_zoom(&self) {
        self.scale.set(1.5);
    }

    pub fn export_png_to_path(&self, path: &Path) -> Result<(), String> {
        let png_bytes = self
            .scene
            .borrow()
            .render_png(None, self.scale.get())?;
        std::fs::write(path, png_bytes).map_err(|e| format!("Write PNG failed: {e}"))
    }

    pub fn save_to_path(&self, path: &Path) -> Result<(), String> {
        let is_figcraft = path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("figcraft"));
        if is_figcraft {
            let bytes = self.scene.borrow().to_figcraft_bytes()?;
            std::fs::write(path, bytes).map_err(|e| format!("Write .figcraft failed: {e}"))
        } else {
            self.export_png_to_path(path)
        }
    }

    pub fn cycle_selected_color(&self) {
        const PALETTE: [&str; 7] = [
            "#E8DEF8", "#1A73E8", "#188038", "#D93025", "#8430CE", "#FFFFFF", "#F1F3F4",
        ];
        let Some(idx) = self.selected_idx.get() else {
            return;
        };
        let mut scene = self.scene.borrow_mut();
        if let Some(node) = scene.nodes.get_mut(idx) {
            let pos = PALETTE
                .iter()
                .position(|c| c.eq_ignore_ascii_case(&node.fill_hex))
                .map(|i| (i + 1) % PALETTE.len())
                .unwrap_or(0);
            node.fill_hex = PALETTE[pos].to_string();
        }
    }

    pub fn delete_selected(&self) {
        let Some(idx) = self.selected_idx.get() else {
            return;
        };
        let mut scene = self.scene.borrow_mut();
        if idx < scene.nodes.len() {
            scene.nodes.remove(idx);
            let next = if scene.nodes.is_empty() {
                None
            } else {
                Some(idx.min(scene.nodes.len() - 1))
            };
            self.selected_idx.set(next);
        }
    }

    pub fn nudge_selected(&self, dx: f32, dy: f32, dw: f32, dh: f32, dr: f32) {
        let Some(idx) = self.selected_idx.get() else {
            return;
        };
        let mut scene = self.scene.borrow_mut();
        if let Some(node) = scene.nodes.get_mut(idx) {
            node.x = (node.x + dx).max(0.0);
            node.y = (node.y + dy).max(0.0);
            node.width = (node.width + dw).max(16.0);
            node.height = (node.height + dh).max(16.0);
            node.corner_radius = (node.corner_radius + dr).max(0.0);
        }
    }

    pub fn add_node_kind(&self, kind: &str) {
        let mut scene = self.scene.borrow_mut();
        let n = scene.nodes.len() + 1;
        let is_frame = kind.eq_ignore_ascii_case("FRAME");
        scene.nodes.push(libcraft_core::fig::FigNode {
            id: format!("n_{n}"),
            name: format!("{} {n}", if is_frame { "Frame" } else { "Layer" }),
            kind: kind.to_ascii_uppercase(),
            x: if is_frame { 20.0 } else { 40.0 + ((n as f32 * 16.0) % 120.0) },
            y: 40.0 + ((n as f32 * 24.0) % 240.0),
            width: if is_frame { 350.0 } else { 140.0 },
            height: if is_frame { 120.0 } else { 64.0 },
            fill_hex: if is_frame { "#2A2A35".into() } else { "#E8DEF8".into() },
            corner_radius: if is_frame { 18.0 } else { 12.0 },
        });
        self.selected_idx.set(Some(scene.nodes.len() - 1));
    }

    pub fn auto_layout(&self) {
        let mut scene = self.scene.borrow_mut();
        let mut cursor_y = 24.0_f32;
        let pad_x = 20.0_f32;
        let gap = 14.0_f32;
        let max_w = (scene.width - pad_x * 2.0).max(80.0);
        for node in &mut scene.nodes {
            node.x = pad_x;
            node.y = cursor_y;
            if node.width > max_w {
                node.width = max_w;
            }
            cursor_y += node.height + gap;
        }
        if cursor_y + 24.0 > scene.height {
            scene.height = cursor_y + 24.0;
        }
    }

    pub fn add_sample_rect(&self) {
        let mut scene = self.scene.borrow_mut();
        let n = scene.nodes.len() + 1;
        scene.nodes.push(libcraft_core::fig::FigNode {
            id: format!("n_{n}"),
            name: format!("Layer {n}"),
            kind: "RECTANGLE".into(),
            x: 40.0 + ((n as f32 * 16.0) % 120.0),
            y: 120.0 + ((n as f32 * 24.0) % 240.0),
            width: 140.0,
            height: 64.0,
            fill_hex: "#E8DEF8".into(),
            corner_radius: 12.0,
        });
        self.selected_idx.set(Some(scene.nodes.len() - 1));
    }

    pub fn build_sidebar(&self, on_select: Rc<dyn Fn()>) -> gtk::ScrolledWindow {
        let scene = self.scene.borrow();
        let nav = gtk::ListBox::new();
        nav.add_css_class("navigation-sidebar");

        let header = gtk::Label::builder()
            .label(format!(
                "# {} ({:.0}×{:.0})",
                scene.page_name, scene.width, scene.height
            ))
            .xalign(0.0)
            .margin_top(8)
            .margin_bottom(6)
            .margin_start(10)
            .margin_end(10)
            .build();
        header.add_css_class("heading");
        nav.append(&header);

        for (idx, node) in scene.nodes.iter().enumerate() {
            let row = gtk::ListBoxRow::new();
            row.set_widget_name(&idx.to_string());
            let prefix = match node.kind.as_str() {
                "FRAME" => "▭",
                "TEXT" => "T",
                "ELLIPSE" => "◯",
                _ => "◇",
            };
            let lbl = gtk::Label::builder()
                .label(format!("  {prefix} {}", node.name))
                .xalign(0.0)
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .margin_top(6)
                .margin_bottom(6)
                .margin_start(10)
                .margin_end(10)
                .build();
            row.set_child(Some(&lbl));
            nav.append(&row);
        }

        let selected_idx = Rc::clone(&self.selected_idx);
        nav.connect_row_activated(move |_, row| {
            if let Ok(idx) = row.widget_name().parse::<usize>() {
                selected_idx.set(Some(idx));
                on_select();
            }
        });

        gtk::ScrolledWindow::builder().vexpand(true).child(&nav).build()
    }

    pub fn build_inspector(&self, upload_ms: Option<f64>, on_change: Rc<dyn Fn()>) -> adw::PreferencesGroup {
        let scene = self.scene.borrow();
        let group = adw::PreferencesGroup::builder()
            .title("LibFig Inspector")
            .margin_top(12)
            .margin_bottom(12)
            .margin_start(12)
            .margin_end(12)
            .build();

        let add_btn = gtk::Button::with_label("+ Layer");
        add_btn.add_css_class("flat");
        {
            let fig = self.clone();
            let on_change = Rc::clone(&on_change);
            add_btn.connect_clicked(move |_| {
                fig.add_sample_rect();
                on_change();
            });
        }
        group.set_header_suffix(Some(&add_btn));

        group.add(
            &adw::ActionRow::builder()
                .title("Artboard")
                .subtitle(format!(
                    "{:.0} × {:.0} px · {:.0}%",
                    scene.width,
                    scene.height,
                    self.scale.get() * 100.0
                ))
                .build(),
        );
        group.add(
            &adw::ActionRow::builder()
                .title("Renderer")
                .subtitle("tiny-skia 0.11 (CPU RGBA)")
                .build(),
        );
        if let Some(ms) = upload_ms {
            group.add(
                &adw::ActionRow::builder()
                    .title("GPU Upload")
                    .subtitle(format!("{ms:.2} ms"))
                    .build(),
            );
        }

        if let Some(idx) = self.selected_idx.get() {
            if let Some(node) = scene.nodes.get(idx) {
                let sel_row = adw::ActionRow::builder()
                    .title("Selected Layer")
                    .subtitle(format!("{} ({})", node.name, node.kind))
                    .build();
                let del_btn = gtk::Button::builder()
                    .icon_name("user-trash-symbolic")
                    .tooltip_text("Delete Layer")
                    .build();
                del_btn.add_css_class("flat");
                {
                    let fig = self.clone();
                    let on_change = Rc::clone(&on_change);
                    del_btn.connect_clicked(move |_| {
                        fig.delete_selected();
                        on_change();
                    });
                }
                sel_row.add_suffix(&del_btn);
                group.add(&sel_row);

                let bounds_row = adw::ActionRow::builder()
                    .title("Bounds")
                    .subtitle(format!(
                        "x:{:.0} y:{:.0} · {:.0}×{:.0}",
                        node.x, node.y, node.width, node.height
                    ))
                    .build();
                let nudge_box = gtk::Box::new(gtk::Orientation::Horizontal, 2);
                for (lbl, dx, dy, dw, dh) in [
                    ("←", -10.0, 0.0, 0.0, 0.0),
                    ("→", 10.0, 0.0, 0.0, 0.0),
                    ("↑", 0.0, -10.0, 0.0, 0.0),
                    ("↓", 0.0, 10.0, 0.0, 0.0),
                    ("+W", 0.0, 0.0, 16.0, 0.0),
                ] {
                    let b = gtk::Button::with_label(lbl);
                    b.add_css_class("flat");
                    let fig = self.clone();
                    let on_change = Rc::clone(&on_change);
                    b.connect_clicked(move |_| {
                        fig.nudge_selected(dx, dy, dw, dh, 0.0);
                        on_change();
                    });
                    nudge_box.append(&b);
                }
                bounds_row.add_suffix(&nudge_box);
                group.add(&bounds_row);

                let fill_row = adw::ActionRow::builder()
                    .title("Fill &amp; Radius")
                    .subtitle(format!("{} · r={:.0}px", node.fill_hex, node.corner_radius))
                    .build();
                let rad_box = gtk::Box::new(gtk::Orientation::Horizontal, 2);
                let color_btn = gtk::Button::with_label("Color");
                color_btn.add_css_class("flat");
                {
                    let fig = self.clone();
                    let on_change = Rc::clone(&on_change);
                    color_btn.connect_clicked(move |_| {
                        fig.cycle_selected_color();
                        on_change();
                    });
                }
                rad_box.append(&color_btn);
                for (lbl, dr) in [("-R", -4.0), ("+R", 4.0)] {
                    let b = gtk::Button::with_label(lbl);
                    b.add_css_class("flat");
                    let fig = self.clone();
                    let on_change = Rc::clone(&on_change);
                    b.connect_clicked(move |_| {
                        fig.nudge_selected(0.0, 0.0, 0.0, 0.0, dr);
                        on_change();
                    });
                    rad_box.append(&b);
                }
                fill_row.add_suffix(&rad_box);
                group.add(&fill_row);
            }
        }

        group
    }
}
