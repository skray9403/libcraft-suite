import GLib from 'gi://GLib';
import Gio from 'gi://Gio';
import St from 'gi://St';
import Clutter from 'gi://Clutter';

import * as Main from 'resource:///org/gnome/shell/ui/main.js';
import * as PanelMenu from 'resource:///org/gnome/shell/ui/panelMenu.js';
import * as PopupMenu from 'resource:///org/gnome/shell/ui/popupMenu.js';
import {Extension} from 'resource:///org/gnome/shell/extensions/extension.js';

const GTK_MENUS_IFACE = 'org.gtk.Menus';
const GTK_ACTIONS_IFACE = 'org.gtk.Actions';

function stripMnemonic(label) {
    if (!label)
        return '';
    return label.replace(/__|_([^_])/g, (_, ch) => (ch ? ch : '_'));
}

export default class LibCraftGlobalMenuExtension extends Extension {
    enable() {
        this._buttons = [];
        this._activeSession = null;
        this._focusChangedId = global.display.connect(
            'notify::focus-window',
            () => this._onFocusChanged()
        );
        this._onFocusChanged();
    }

    disable() {
        if (this._focusChangedId) {
            global.display.disconnect(this._focusChangedId);
            this._focusChangedId = 0;
        }
        this._clearMenu();
    }

    _clearMenu() {
        if (this._activeSession) {
            this._activeSession.cancelled = true;
            const {busName, menubarPath, subscribedIds} = this._activeSession;
            if (subscribedIds.length > 0) {
                Gio.DBus.session.call(
                    busName,
                    menubarPath,
                    GTK_MENUS_IFACE,
                    'End',
                    new GLib.Variant('(au)', [subscribedIds]),
                    null,
                    Gio.DBusCallFlags.NONE,
                    -1,
                    null,
                    null
                );
            }
            this._activeSession = null;
        }

        for (const btn of this._buttons)
            btn.destroy();
        this._buttons = [];
    }

    _onFocusChanged() {
        const win = global.display.focus_window;
        if (!win) {
            this._clearMenu();
            return;
        }

        const busName = win.get_gtk_unique_bus_name?.();
        const menubarPath = win.get_gtk_menubar_object_path?.();
        const windowPath = win.get_gtk_window_object_path?.();
        const appPath = win.get_gtk_application_object_path?.();

        if (!busName || !menubarPath) {
            this._clearMenu();
            return;
        }

        if (
            this._activeSession &&
            this._activeSession.busName === busName &&
            this._activeSession.menubarPath === menubarPath &&
            this._activeSession.windowPath === windowPath
        ) {
            return;
        }

        this._clearMenu();
        const session = {
            busName,
            menubarPath,
            windowPath,
            appPath,
            subscribedIds: [],
            groups: new Map(),
            cancelled: false,
        };
        this._activeSession = session;
        this._fetchMenuGroup(session, 0, () => {
            if (!session.cancelled && this._activeSession === session)
                this._renderTopBar(session);
        });
    }

    _fetchMenuGroup(session, groupId, onDone) {
        if (session.cancelled || session.groups.has(groupId)) {
            onDone();
            return;
        }

        Gio.DBus.session.call(
            session.busName,
            session.menubarPath,
            GTK_MENUS_IFACE,
            'Start',
            new GLib.Variant('(au)', [[groupId]]),
            new GLib.VariantType('(a(uuaa{sv}))'),
            Gio.DBusCallFlags.NONE,
            -1,
            null,
            (conn, res) => {
                if (session.cancelled)
                    return;

                let reply;
                try {
                    reply = conn.call_finish(res);
                } catch (_e) {
                    onDone();
                    return;
                }

                session.subscribedIds.push(groupId);
                const [entries] = reply.deepUnpack();
                const pendingSubGroups = new Set();

                for (const [subId, menuId, items] of entries) {
                    if (!session.groups.has(subId))
                        session.groups.set(subId, new Map());
                    session.groups.get(subId).set(menuId, items);

                    for (const item of items) {
                        for (const linkKey of [':section', ':submenu']) {
                            if (item[linkKey]) {
                                const [targetSubId] = item[linkKey].deepUnpack();
                                if (!session.groups.has(targetSubId))
                                    pendingSubGroups.add(targetSubId);
                            }
                        }
                    }
                }

                if (pendingSubGroups.size === 0) {
                    onDone();
                    return;
                }

                let remaining = pendingSubGroups.size;
                for (const subId of pendingSubGroups) {
                    this._fetchMenuGroup(session, subId, () => {
                        remaining -= 1;
                        if (remaining === 0)
                            onDone();
                    });
                }
            }
        );
    }

    _getMenuItems(session, subId, menuId) {
        return session.groups.get(subId)?.get(menuId) ?? [];
    }

    _renderTopBar(session) {
        const rootItems = this._getMenuItems(session, 0, 0);
        let position = 1;

        for (const item of rootItems) {
            const rawLabel = item.label?.deepUnpack?.() ?? '';
            const labelText = stripMnemonic(rawLabel);
            if (!labelText)
                continue;

            const button = new PanelMenu.Button(0.0, `libcraft-menu-${labelText}`, false);
            button.add_style_class_name('libcraft-global-menu-btn');

            const label = new St.Label({
                text: labelText,
                y_align: Clutter.ActorAlign.CENTER,
                style_class: 'libcraft-global-menu-label',
            });
            button.add_child(label);

            if (item[':submenu']) {
                const [subId, menuId] = item[':submenu'].deepUnpack();
                this._populatePopupMenu(session, button.menu, subId, menuId);
            }

            Main.panel.addToStatusArea(
                `libcraft-global-menu-${position}-${labelText}`,
                button,
                position,
                'left'
            );
            this._buttons.push(button);
            position += 1;
        }
    }

    _populatePopupMenu(session, popupMenu, subId, menuId) {
        const items = this._getMenuItems(session, subId, menuId);
        let addedAny = false;

        for (const item of items) {
            if (item[':section']) {
                const [secSubId, secMenuId] = item[':section'].deepUnpack();
                if (addedAny)
                    popupMenu.addMenuItem(new PopupMenu.PopupSeparatorMenuItem());
                this._populatePopupMenu(session, popupMenu, secSubId, secMenuId);
                addedAny = true;
                continue;
            }

            const rawLabel = item.label?.deepUnpack?.() ?? '';
            const labelText = stripMnemonic(rawLabel);
            if (!labelText)
                continue;

            if (item[':submenu']) {
                const [childSubId, childMenuId] = item[':submenu'].deepUnpack();
                const subItem = new PopupMenu.PopupSubMenuMenuItem(labelText);
                this._populatePopupMenu(session, subItem.menu, childSubId, childMenuId);
                popupMenu.addMenuItem(subItem);
                addedAny = true;
                continue;
            }

            const actionName = item.action?.deepUnpack?.() ?? '';
            const menuItem = new PopupMenu.PopupMenuItem(labelText);
            if (actionName) {
                menuItem.connect('activate', () => {
                    this._activateAction(session, actionName);
                });
            } else {
                menuItem.setSensitive(false);
            }
            popupMenu.addMenuItem(menuItem);
            addedAny = true;
        }
    }

    _activateAction(session, fullAction) {
        let objectPath = session.windowPath || session.appPath;
        let actionName = fullAction;

        if (fullAction.startsWith('app.')) {
            objectPath = session.appPath;
            actionName = fullAction.slice(4);
        } else if (fullAction.startsWith('win.')) {
            objectPath = session.windowPath;
            actionName = fullAction.slice(4);
        }

        if (!objectPath || !actionName)
            return;

        Gio.DBus.session.call(
            session.busName,
            objectPath,
            GTK_ACTIONS_IFACE,
            'Activate',
            new GLib.Variant('(sava{sv})', [actionName, [], {}]),
            null,
            Gio.DBusCallFlags.NONE,
            -1,
            null,
            null
        );
    }
}
