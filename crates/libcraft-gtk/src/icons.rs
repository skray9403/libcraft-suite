//! Maps Craft engine command IDs to native GNOME Adwaita symbolic icon names.

/// Resolves a Craft command ID (e.g. `"file.save"`, `"format.bold"`) to a standard
/// GNOME Adwaita symbolic icon name so icons match the user's Fedora theme automatically.
pub fn symbolic_for_command(command_id: &str) -> &'static str {
    match command_id {
        "file.new" => "document-new-symbolic",
        "file.open" => "document-open-symbolic",
        "file.save" => "document-save-symbolic",
        "file.saveAs" => "document-save-as-symbolic",
        "file.exportPdf" => "document-export-symbolic",
        "file.print" => "document-print-symbolic",
        "edit.undo" => "edit-undo-symbolic",
        "edit.redo" => "edit-redo-symbolic",
        "edit.cut" => "edit-cut-symbolic",
        "edit.copy" => "edit-copy-symbolic",
        "edit.paste" => "edit-paste-symbolic",
        "edit.find" => "edit-find-symbolic",
        "edit.replace" => "edit-find-replace-symbolic",
        "format.bold" => "format-text-bold-symbolic",
        "format.italic" => "format-text-italic-symbolic",
        "format.underline" => "format-text-underline-symbolic",
        "format.strikethrough" => "format-text-strikethrough-symbolic",
        "format.alignLeft" => "format-justify-left-symbolic",
        "format.alignCenter" => "format-justify-center-symbolic",
        "format.alignRight" => "format-justify-right-symbolic",
        "format.alignJustify" => "format-justify-fill-symbolic",
        "view.zoomIn" => "zoom-in-symbolic",
        "view.zoomOut" => "zoom-out-symbolic",
        "view.zoomReset" => "zoom-original-symbolic",
        "view.sidebarLeft" => "sidebar-show-symbolic",
        "view.sidebarRight" => "sidebar-show-right-symbolic",
        "app.commandPalette" => "system-search-symbolic",
        "app.preferences" => "preferences-system-symbolic",
        "app.menu" => "open-menu-symbolic",
        _ => "application-x-executable-symbolic",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_core_commands_to_symbolic_icons() {
        assert_eq!(symbolic_for_command("file.save"), "document-save-symbolic");
        assert_eq!(symbolic_for_command("format.bold"), "format-text-bold-symbolic");
        assert!(symbolic_for_command("unknown.cmd").ends_with("-symbolic"));
    }
}
