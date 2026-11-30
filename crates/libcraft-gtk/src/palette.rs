//! Unified `Ctrl+K` Command Palette (`AdwDialog`) wired to engine command registries.

use std::rc::Rc;

use adw::prelude::*;

/// Single command exposed in the command palette.
#[derive(Clone, Debug)]
pub struct CommandEntry {
    pub id: String,
    pub title: String,
    pub category: String,
    pub shortcut: Option<String>,
}

impl CommandEntry {
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        category: impl Into<String>,
        shortcut: Option<&str>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            category: category.into(),
            shortcut: shortcut.map(str::to_owned),
        }
    }
}

/// Presents a searchable `AdwDialog` command palette and invokes `on_run` with the chosen command ID.
pub fn present_command_palette(
    parent: &adw::ApplicationWindow,
    commands: Vec<CommandEntry>,
    on_run: impl Fn(&str) + 'static,
) {
    let dialog = adw::Dialog::builder()
        .title("Command Palette")
        .content_width(520)
        .content_height(420)
        .build();

    let toolbar_view = adw::ToolbarView::new();
    let header = adw::HeaderBar::new();
    let search_entry = gtk::SearchEntry::builder()
        .placeholder_text("Search commands…")
        .hexpand(true)
        .build();
    header.set_title_widget(Some(&search_entry));
    toolbar_view.add_top_bar(&header);

    let list = gtk::ListBox::builder()
        .selection_mode(gtk::SelectionMode::Single)
        .build();
    list.add_css_class("boxed-list");

    let on_run = Rc::new(on_run);
    let populate = {
        let list = list.clone();
        let commands = commands.clone();
        let dialog = dialog.clone();
        let on_run = Rc::clone(&on_run);
        move |query: &str| {
            while let Some(child) = list.first_child() {
                list.remove(&child);
            }
            let q = query.trim().to_ascii_lowercase();
            for cmd in commands.iter().filter(|c| {
                q.is_empty()
                    || c.title.to_ascii_lowercase().contains(&q)
                    || c.category.to_ascii_lowercase().contains(&q)
                    || c.id.to_ascii_lowercase().contains(&q)
            }) {
                let row = adw::ActionRow::builder()
                    .title(&cmd.title)
                    .subtitle(&cmd.category)
                    .activatable(true)
                    .build();
                if let Some(sc) = &cmd.shortcut {
                    let lbl = gtk::Label::new(Some(sc));
                    lbl.add_css_class("dim-label");
                    lbl.add_css_class("caption");
                    row.add_suffix(&lbl);
                }
                let cmd_id = cmd.id.clone();
                let dialog = dialog.clone();
                let on_run = Rc::clone(&on_run);
                row.connect_activated(move |_| {
                    dialog.close();
                    on_run(&cmd_id);
                });
                list.append(&row);
            }
        }
    };

    populate("");
    search_entry.connect_search_changed(move |entry| {
        populate(&entry.text());
    });

    let clamp = adw::Clamp::builder()
        .maximum_size(500)
        .margin_top(12)
        .margin_bottom(12)
        .margin_start(12)
        .margin_end(12)
        .child(&list)
        .build();
    let scroller = gtk::ScrolledWindow::builder()
        .vexpand(true)
        .child(&clamp)
        .build();
    toolbar_view.set_content(Some(&scroller));

    dialog.set_child(Some(&toolbar_view));
    dialog.present(Some(parent));
    search_entry.grab_focus();
}
