//! Unified `LibCraftShell`: single CSD `AdwHeaderBar`, optional in-window `GtkPopoverMenuBar`,
//! dual adaptive `AdwOverlaySplitView` sidebars, `AdwTabView`, and `AdwToastOverlay`.

use adw::prelude::*;
use gtk::gio;

use crate::icons::symbolic_for_command;
use crate::menubar::{MenuPlacement, TopMenu, build_menu_model, export_global_menubar};

/// Configuration for building a `LibCraftShell` window.
pub struct ShellConfig {
    pub app_name: String,
    pub title: String,
    pub subtitle: String,
    pub default_width: i32,
    pub default_height: i32,
    pub menu_placement: MenuPlacement,
    pub menus: Vec<TopMenu>,
}

/// Native GNOME 47+ / libadwaita 1.5+ application window shell shared by all LibCraft apps.
pub struct LibCraftShell {
    pub window: adw::ApplicationWindow,
    pub toolbar_view: adw::ToolbarView,
    pub header_bar: adw::HeaderBar,
    pub window_title: adw::WindowTitle,
    pub tab_view: adw::TabView,
    pub tab_bar: adw::TabBar,
    pub left_split: adw::OverlaySplitView,
    pub right_split: adw::OverlaySplitView,
    pub toast_overlay: adw::ToastOverlay,
    pub menu_model: gio::Menu,
}

impl LibCraftShell {
    pub fn new(app: &adw::Application, config: ShellConfig) -> Self {
        let menu_model = build_menu_model(&config.menus);
        export_global_menubar(app, &menu_model);

        let window_title = adw::WindowTitle::new(&config.title, &config.subtitle);
        let header_bar = adw::HeaderBar::builder()
            .title_widget(&window_title)
            .build();

        // Left sidebar toggle button.
        let left_btn = gtk::ToggleButton::builder()
            .icon_name(symbolic_for_command("view.sidebarLeft"))
            .tooltip_text("Toggle Sidebar (F9)")
            .active(true)
            .build();
        header_bar.pack_start(&left_btn);

        // Right controls: Command Palette + Inspector toggle + Primary Menu.
        let search_btn = gtk::Button::builder()
            .icon_name(symbolic_for_command("app.commandPalette"))
            .tooltip_text("Command Palette (Ctrl+K)")
            .action_name("win.command-palette")
            .build();
        let right_btn = gtk::ToggleButton::builder()
            .icon_name(symbolic_for_command("view.sidebarRight"))
            .tooltip_text("Toggle Inspector")
            .active(true)
            .build();
        let primary_menu = gtk::MenuButton::builder()
            .icon_name(symbolic_for_command("app.menu"))
            .tooltip_text("Main Menu")
            .menu_model(&menu_model)
            .build();
        header_bar.pack_end(&primary_menu);
        header_bar.pack_end(&right_btn);
        header_bar.pack_end(&search_btn);

        let tab_view = adw::TabView::new();
        let tab_bar = adw::TabBar::builder()
            .view(&tab_view)
            .autohide(true)
            .build();

        let toast_overlay = adw::ToastOverlay::new();
        toast_overlay.set_child(Some(&tab_view));

        // Nested dual OverlaySplitView: left sidebar (outline/layers) + right inspector.
        let right_split = adw::OverlaySplitView::builder()
            .sidebar_position(gtk::PackType::End)
            .show_sidebar(true)
            .min_sidebar_width(220.0)
            .max_sidebar_width(320.0)
            .content(&toast_overlay)
            .build();

        let left_split = adw::OverlaySplitView::builder()
            .sidebar_position(gtk::PackType::Start)
            .show_sidebar(true)
            .min_sidebar_width(200.0)
            .max_sidebar_width(300.0)
            .content(&right_split)
            .build();

        left_btn
            .bind_property("active", &left_split, "show-sidebar")
            .bidirectional()
            .sync_create()
            .build();
        right_btn
            .bind_property("active", &right_split, "show-sidebar")
            .bidirectional()
            .sync_create()
            .build();

        let toolbar_view = adw::ToolbarView::new();
        toolbar_view.add_top_bar(&header_bar);
        if config.menu_placement == MenuPlacement::GlobalAndInWindow {
            let popover_bar = gtk::PopoverMenuBar::from_model(Some(&menu_model));
            toolbar_view.add_top_bar(&popover_bar);
        }
        toolbar_view.add_top_bar(&tab_bar);
        toolbar_view.set_content(Some(&left_split));

        let window = adw::ApplicationWindow::builder()
            .application(app)
            .title(&config.app_name)
            .default_width(config.default_width)
            .default_height(config.default_height)
            .width_request(360)
            .height_request(294)
            .content(&toolbar_view)
            .build();

        // Adaptive breakpoint: collapse sidebars to slide-over overlays on narrow screens.
        let narrow = adw::Breakpoint::new(adw::BreakpointCondition::new_length(
            adw::BreakpointConditionLengthType::MaxWidth,
            860.0,
            adw::LengthUnit::Sp,
        ));
        narrow.add_setter(&left_split, "collapsed", Some(&true.to_value()));
        narrow.add_setter(&right_split, "collapsed", Some(&true.to_value()));
        window.add_breakpoint(narrow);

        Self {
            window,
            toolbar_view,
            header_bar,
            window_title,
            tab_view,
            tab_bar,
            left_split,
            right_split,
            toast_overlay,
            menu_model,
        }
    }

    /// Shows a non-intrusive bottom toast notification.
    pub fn show_toast(&self, title: &str) {
        let toast = adw::Toast::builder().title(title).timeout(3).build();
        self.toast_overlay.add_toast(toast);
    }

    /// Adds a flat single-row contextual toolbar below the headerbar (e.g. LibWord formatting bar).
    pub fn add_top_toolbar(&self, widget: &impl IsA<gtk::Widget>) {
        self.toolbar_view.add_top_bar(widget);
    }
}
