// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dan Hart
//! Sync with nearby devices over the local network (LibreSync transport, see docs/P2P.md).
//! The transport itself is `momentum_core::p2p`; this file supplies the keyring-backed
//! secret store, marshals the engine's events to the GTK main loop, and draws the Nearby
//! Devices dialog for linking with a pairing code.
use adw::prelude::*;
use adw::subclass::prelude::*;
use gettextrs::gettext;
use gtk::glib;
use momentum_core::p2p::{nearby_addresses, NearbyDevice, P2pDelegate, P2pEvent, SecretStore};
use momentum_core::Message;
use std::rc::Rc;
use std::sync::Arc;

use crate::window::MomentumWindow;

fn nearby_devices_dialog(page: &adw::PreferencesPage) -> adw::Dialog {
    let tv = adw::ToolbarView::new();
    tv.add_top_bar(&adw::HeaderBar::new());
    tv.set_content(Some(page));
    let dialog = adw::Dialog::builder()
        .title(gettext("Nearby Devices"))
        .content_width(480)
        .content_height(640)
        .child(&tv)
        .build();
    crate::typography::register_interface_root(&dialog);
    dialog
}

#[cfg(test)]
pub fn nearby_devices_dialog_for_test() -> adw::Dialog {
    nearby_devices_dialog(&adw::PreferencesPage::new())
}

/// Engine secrets (app key, device certificate and key) live in the keyring next to the
/// Nextcloud password. Values are already base64 text; the core encodes and decodes them.
struct KeyringSecrets;
impl SecretStore for KeyringSecrets {
    fn get(&self, name: String) -> Option<String> {
        crate::keyring::get_named(&format!("p2p-{name}"))
    }
    fn set(&self, name: String, value: String) -> bool {
        crate::keyring::set_named(&format!("p2p-{name}"), &value).is_ok()
    }
    fn delete(&self, name: String) {
        crate::keyring::delete_named(&format!("p2p-{name}"));
    }
}

/// Marshals engine events (raised from a background thread) to the GTK main loop.
struct WindowDelegate(glib::SendWeakRef<MomentumWindow>);
impl P2pDelegate for WindowDelegate {
    fn on_event(&self, event: P2pEvent) {
        let w = self.0.clone();
        glib::idle_add_once(move || {
            let Some(win) = w.upgrade() else { return };
            match event {
                P2pEvent::Started { port } => tracing::info!("p2p: listening on port {port}"),
                P2pEvent::StoreChanged => win.refresh(),
                P2pEvent::StatusChanged => win.update_sync_button(),
                P2pEvent::SyncStarted { .. } if win.p2p_enabled() => {
                    win.imp().nearby_syncing.set(true);
                    win.imp().nearby_waiting_since.set(None);
                    win.update_sync_button();
                }
                P2pEvent::SyncWaiting { .. } if win.p2p_enabled() => {
                    win.imp().nearby_syncing.set(false);
                    win.imp()
                        .nearby_waiting_since
                        .set(Some(win.engine().sync_status().last_nearby_ms));
                    win.set_sync_error(None);
                    win.update_background_status();
                }
                P2pEvent::SyncCompleted { error, .. } if win.p2p_enabled() => {
                    win.imp().nearby_syncing.set(false);
                    win.imp().nearby_waiting_since.set(None);
                    win.set_sync_error(error);
                    win.update_background_status();
                }
                P2pEvent::SyncStarted { .. } | P2pEvent::SyncWaiting { .. } | P2pEvent::SyncCompleted { .. } => {}
                P2pEvent::DevicesChanged | P2pEvent::DiscoveryUpdated => win.p2p_dialog_refresh(),
                P2pEvent::Notice { message } => win.toast(&crate::messages::text(&message)),
            }
        });
    }
}

impl MomentumWindow {
    pub fn p2p_enabled(&self) -> bool {
        std::env::var_os("MOMENTUM_DEMO").is_none() && crate::prefs::sync_method(&self.imp().settings) == "libresync"
    }

    /// Starts or stops the engine to match the preference.
    pub fn p2p_apply_setting(&self) {
        self.p2p_apply_setting_for(false);
    }

    /// The transport runs while LibreSync is selected and, when background sync is off,
    /// only while the window is showing. `manual` is Sync Now: it may start the transport
    /// for one exchange even while automatic sync is paused.
    pub fn p2p_apply_setting_for(&self, manual: bool) {
        let s = &self.imp().settings;
        let wanted = self.p2p_enabled() && (manual || self.is_visible() || s.boolean("background-sync"));
        match (wanted, self.engine().p2p_running()) {
            (true, false) if !self.imp().syncing.get() => self.p2p_start(),
            (false, true) => self.engine().p2p_stop(),
            _ => {}
        }
        self.update_sync_button();
    }
    fn p2p_start(&self) {
        let engine = self.engine();
        let delegate: Arc<dyn P2pDelegate> = Arc::new(WindowDelegate(glib::SendWeakRef::from(self.downgrade())));
        let secrets: Arc<dyn SecretStore> = Arc::new(KeyringSecrets);
        let name = glib::host_name().to_string();
        match engine.p2p_start(delegate, secrets, name.clone(), None) {
            Ok(info) => {
                tracing::info!(
                    "p2p: started as {} ({name}), listening on {}",
                    info.device_id,
                    info.port
                );
                if let Some(code) = std::env::var("MOMENTUM_P2P_CODE")
                    .ok()
                    .filter(|_| *crate::config::PROFILE == "Devel")
                {
                    self.engine().p2p_begin_pairing_with(code);
                    tracing::info!("p2p: pairing window open with a fixed code (MOMENTUM_P2P_CODE)");
                }
            }
            Err(e) => {
                tracing::warn!("p2p: could not start: {e}");
                self.set_sync_error(Some(crate::messages::text(&Message::NearbyStartFailed {
                    error: e.to_string(),
                })));
            }
        }
    }
    pub(crate) fn p2p_visible_catch_up(&self) {
        if self.is_visible() && self.p2p_enabled() && !self.imp().nearby_syncing.get() {
            self.engine().p2p_foreground();
        }
    }

    /// Discover linked devices and exchange ops with each; results arrive as events.
    pub fn p2p_sync_now(&self) {
        if !self.p2p_enabled() || self.imp().syncing.get() || self.imp().nearby_syncing.get() {
            return;
        }
        if !self.engine().p2p_running() {
            self.p2p_apply_setting();
        }
        if let Err(error) = self.engine().p2p_sync_now() {
            self.set_sync_error(Some(error.to_string()));
        }
    }
    // ---- Nearby Devices dialog ---------------------------------------------

    fn p2p_dialog_refresh(&self) {
        if let Some(f) = self.imp().p2p_dialog.borrow().clone() {
            f();
        }
    }
    pub fn show_devices_dialog(&self) {
        if !self.p2p_enabled() {
            self.toast(&gettext("Select LibreSync in Preferences first."));
            return;
        }
        let engine = self.engine();
        if !engine.p2p_running() {
            return;
        }
        let imp = self.imp();
        let Some(code) = engine.p2p_begin_pairing() else {
            return;
        };
        let Some(info) = engine.p2p_info() else { return };
        let page = adw::PreferencesPage::new();

        let me = adw::PreferencesGroup::builder().title(gettext("This Device")).build();
        let me_row = adw::ActionRow::builder()
            .title(glib::markup_escape_text(&info.device_name))
            .subtitle(nearby_addresses(info.port).join("\n"))
            .build();
        me_row.add_prefix(&gtk::Image::from_icon_name("computer-symbolic"));
        me.add(&me_row);
        let code_row = adw::ActionRow::builder()
            .title(gettext("Pairing code"))
            .subtitle(gettext("Enter it on the other device within five minutes"))
            .build();
        let code_label = gtk::Label::builder()
            .label(format!("{} {}", &code[..3], &code[3..]))
            .css_classes(["title-2", "numeric"])
            .selectable(true)
            .build();
        code_label.update_property(&[gtk::accessible::Property::Label(&format!(
            "{} {}",
            gettext("Pairing code"),
            code
        ))]);
        code_row.add_suffix(&code_label);
        me.add(&code_row);
        let renew = adw::ActionRow::builder()
            .title(gettext("Show a new code"))
            .activatable(true)
            .build();
        let expiry = Rc::new(std::cell::Cell::new(std::time::Instant::now()));
        renew.connect_activated(glib::clone!(
            #[weak(rename_to = w)]
            self,
            #[weak]
            code_row,
            #[weak]
            code_label,
            #[strong]
            expiry,
            move |_| {
                if let Some(code) = w.engine().p2p_begin_pairing() {
                    code_label.set_text(&format!("{} {}", &code[..3], &code[3..]));
                    code_label.update_property(&[gtk::accessible::Property::Label(&format!(
                        "{} {}",
                        gettext("Pairing code"),
                        code
                    ))]);
                    code_row.set_visible(true);
                    expiry.set(std::time::Instant::now());
                }
            }
        ));
        me.add(&renew);
        glib::timeout_add_seconds_local(
            1,
            glib::clone!(
                #[weak]
                code_row,
                #[upgrade_or]
                glib::ControlFlow::Break,
                move || {
                    if expiry.get().elapsed().as_secs() >= 300 {
                        code_row.set_visible(false);
                    }
                    glib::ControlFlow::Continue
                }
            ),
        );
        let tailscale = adw::SwitchRow::builder()
            .title(gettext("Prefer Tailscale"))
            .subtitle(gettext(
                "Share this device’s Tailscale-range IP and port with linked devices. Try shared addresses before LAN.",
            ))
            .active(engine.p2p_prefer_tailscale())
            .build();
        tailscale.connect_active_notify(glib::clone!(
            #[weak(rename_to = w)]
            self,
            move |row| {
                let engine = w.engine();
                if row.is_active() != engine.p2p_prefer_tailscale()
                    && engine.p2p_set_prefer_tailscale(row.is_active()).is_err()
                {
                    row.set_active(engine.p2p_prefer_tailscale());
                    w.toast(&gettext("Couldn’t update the Tailscale preference."));
                }
            }
        ));
        me.add(&tailscale);
        page.add(&me);

        let nearby = adw::PreferencesGroup::builder()
            .title(gettext("Nearby"))
            .description(gettext(
                "Devices running Momentum on this network. Link with the code shown on the other device.",
            ))
            .build();
        let nearby_list = gtk::ListBox::builder()
            .selection_mode(gtk::SelectionMode::None)
            .css_classes(["boxed-list"])
            .build();
        nearby.add(&nearby_list);
        let manual = adw::ActionRow::builder()
            .title(gettext("Link by IP address"))
            .activatable(true)
            .build();
        manual.add_prefix(&gtk::Image::from_icon_name("network-wired-symbolic"));
        manual.connect_activated(glib::clone!(
            #[weak(rename_to = w)]
            self,
            move |_| w.p2p_ask_code(None)
        ));
        nearby.add(&manual);
        page.add(&nearby);

        let linked = adw::PreferencesGroup::builder()
            .title(gettext("Linked Devices"))
            .build();
        let linked_list = gtk::ListBox::builder()
            .selection_mode(gtk::SelectionMode::None)
            .css_classes(["boxed-list"])
            .build();
        linked.add(&linked_list);
        page.add(&linked);

        let rebuild = {
            let w = self.downgrade();
            let nearby_list = nearby_list.clone();
            let linked_list = linked_list.clone();
            let linked_ids = std::cell::RefCell::new(
                engine
                    .p2p_devices()
                    .into_iter()
                    .map(|d| d.device_id)
                    .collect::<Vec<_>>(),
            );
            Rc::new(move || {
                let Some(w) = w.upgrade() else { return };
                while let Some(c) = nearby_list.first_child() {
                    nearby_list.remove(&c);
                }
                while let Some(c) = linked_list.first_child() {
                    linked_list.remove(&c);
                }
                let engine = w.engine();
                let devices = engine.p2p_devices();
                if devices.iter().any(|d| !linked_ids.borrow().contains(&d.device_id)) {
                    code_row.set_visible(false);
                }
                *linked_ids.borrow_mut() = devices.iter().map(|d| d.device_id.clone()).collect();
                let discovered = engine.p2p_discovered();
                if discovered.is_empty() {
                    let row = adw::ActionRow::builder()
                        .title(gettext("Searching…"))
                        .subtitle(gettext("Open this dialog on the other device too"))
                        .build();
                    row.add_prefix(&adw::Spinner::new());
                    nearby_list.append(&row);
                }
                for d in discovered {
                    let row = adw::ActionRow::builder()
                        .title(glib::markup_escape_text(&d.name))
                        .subtitle(d.address.clone().unwrap_or_default())
                        .build();
                    let link = gtk::Button::builder()
                        .label(gettext("Link…"))
                        .valign(gtk::Align::Center)
                        .css_classes(["suggested-action"])
                        .build();
                    link.connect_clicked(glib::clone!(
                        #[weak]
                        w,
                        move |_| w.p2p_ask_code(Some(&d))
                    ));
                    row.add_suffix(&link);
                    nearby_list.append(&row);
                }
                if devices.is_empty() {
                    linked_list.append(
                        &adw::ActionRow::builder()
                            .title(gettext("None yet"))
                            .css_classes(["dim-label"])
                            .build(),
                    );
                }
                for d in devices {
                    let seen = d
                        .last_seen_ms
                        .map(|t| format!("{} {}", gettext("Last synced"), crate::window::ago_text(t)))
                        .unwrap_or_else(|| gettext("Not synced yet"));
                    let seen = match &d.last_sync_ip {
                        Some(ip) => format!("{}\n{}: {}", seen, gettext("Last sync IP"), ip),
                        None => seen,
                    };
                    let row = adw::ActionRow::builder()
                        .title(glib::markup_escape_text(&d.name))
                        .subtitle(seen)
                        .build();
                    row.add_prefix(&gtk::Image::from_icon_name("computer-symbolic"));
                    let edit = gtk::Button::builder()
                        .icon_name("document-edit-symbolic")
                        .tooltip_text(gettext("Edit device"))
                        .valign(gtk::Align::Center)
                        .css_classes(["flat"])
                        .build();
                    edit.connect_clicked(glib::clone!(
                        #[weak]
                        w,
                        #[strong]
                        d,
                        move |_| w.p2p_edit_device(&d)
                    ));
                    row.add_suffix(&edit);
                    let unlink = gtk::Button::builder()
                        .label(gettext("Unlink"))
                        .valign(gtk::Align::Center)
                        .css_classes(["flat", "destructive-action"])
                        .build();
                    unlink.connect_clicked(glib::clone!(
                        #[weak]
                        w,
                        #[strong]
                        d,
                        move |_| {
                            w.engine().p2p_unlink(d.device_id.clone());
                            w.p2p_dialog_refresh();
                            w.update_sync_button();
                        }
                    ));
                    row.add_suffix(&unlink);
                    linked_list.append(&row);
                }
            })
        };
        rebuild();
        *imp.p2p_dialog.borrow_mut() = Some(rebuild.clone() as Rc<dyn Fn()>);

        let dialog = nearby_devices_dialog(&page);
        // `p2p_begin_pairing` already started discovery on a timer; it stops in `p2p_end_pairing`.
        dialog.connect_closed(glib::clone!(
            #[weak(rename_to = w)]
            self,
            move |_| {
                w.engine().p2p_end_pairing();
                w.imp().p2p_dialog.borrow_mut().take();
                w.update_sync_button();
            }
        ));
        dialog.present(Some(self));
    }
    fn p2p_edit_device(&self, device: &NearbyDevice) {
        let fields = gtk::Box::new(gtk::Orientation::Vertical, 8);
        let name = adw::EntryRow::builder().title(gettext("Local name")).build();
        name.set_text(&device.name);
        let address = adw::EntryRow::builder()
            .title(gettext("IP address and optional port"))
            .build();
        address.set_text(device.manual_address.as_deref().unwrap_or_default());
        fields.append(&name);
        fields.append(&address);
        if let Some(current) = &device.address {
            fields.append(&gtk::Label::new(Some(current)));
        }
        let dlg = adw::AlertDialog::builder()
            .heading(gettext("Edit device"))
            .body(gettext(
                "Leave the address blank for automatic routing. Clear the name to restore the original.",
            ))
            .extra_child(&fields)
            .default_response("save")
            .build();
        crate::typography::register_interface_root(&dlg);
        dlg.add_responses(&[("cancel", &gettext("Cancel")), ("save", &gettext("Save"))]);
        dlg.set_response_appearance("save", adw::ResponseAppearance::Suggested);
        let id = device.device_id.clone();
        dlg.connect_response(
            None,
            glib::clone!(
                #[weak(rename_to = w)]
                self,
                move |_, response| {
                    if response == "save"
                        && w.engine()
                            .p2p_edit_device(id.clone(), name.text().to_string(), address.text().to_string())
                            .is_err()
                    {
                        w.toast(&gettext("Couldn’t save. Check the name and IP address and try again."));
                    }
                }
            ),
        );
        dlg.present(Some(self));
    }

    fn p2p_ask_code(&self, device: Option<&NearbyDevice>) {
        let fields = gtk::Box::new(gtk::Orientation::Vertical, 8);
        let address = gtk::Entry::builder().placeholder_text(gettext("IP address")).build();
        address.update_property(&[gtk::accessible::Property::Label(&gettext("IP address"))]);
        address.set_visible(device.is_none());
        if let Some(addr) = device.and_then(|d| d.address.as_ref()) {
            address.set_text(addr);
        }
        fields.append(&address);
        let entry = gtk::Entry::builder()
            .placeholder_text("000 000")
            .input_purpose(gtk::InputPurpose::Digits)
            .activates_default(true)
            .build();
        entry.update_property(&[gtk::accessible::Property::Label(&gettext("Pairing code"))]);
        fields.append(&entry);
        let dlg = adw::AlertDialog::builder()
            .heading(
                device
                    .map(|d| format!("{} {}", gettext("Link with"), d.name))
                    .unwrap_or_else(|| gettext("Link by IP address")),
            )
            .body(if device.is_some() {
                gettext("Type the pairing code shown in Nearby Devices on that device.")
            } else {
                gettext("Use the other device’s LAN or Tailscale address. Include the port if shown.")
            })
            .extra_child(&fields)
            .default_response("link")
            .build();
        crate::typography::register_interface_root(&dlg);
        dlg.add_responses(&[("cancel", &gettext("Cancel")), ("link", &gettext("Link"))]);
        dlg.set_response_appearance("link", adw::ResponseAppearance::Suggested);
        dlg.set_response_enabled("link", false);
        for field in [&address, &entry] {
            field.connect_changed(glib::clone!(
                #[weak]
                dlg,
                #[weak]
                entry,
                #[weak]
                address,
                move |_| {
                    let digits: String = entry.text().split_whitespace().collect();
                    dlg.set_response_enabled(
                        "link",
                        !address.text().trim().is_empty()
                            && digits.len() == 6
                            && digits.bytes().all(|b| b.is_ascii_digit()),
                    );
                }
            ));
        }
        dlg.connect_response(
            None,
            glib::clone!(
                #[weak(rename_to = w)]
                self,
                #[strong]
                entry,
                #[strong]
                address,
                move |_, r| {
                    if r == "link" {
                        let code = entry.text().to_string();
                        match w.engine().p2p_link(address.text().to_string(), code) {
                            Ok(()) => w.toast(&crate::messages::text(&Message::Linking)),
                            Err(_) => w.toast(&gettext(
                                "Check the address and the other device’s code, then try again.",
                            )),
                        }
                    }
                }
            ),
        );
        dlg.present(Some(self));
    }
}

#[test]
fn manual_pairing_links_two_gtk_windows_and_delivers_a_task() {
    use crate::tests::support::{descendants, empty_window, on_gtk, pump_ms};
    struct NoKeyring;
    impl SecretStore for NoKeyring {
        fn get(&self, _: String) -> Option<String> {
            unreachable!("file-backed test keys")
        }
        fn set(&self, _: String, _: String) -> bool {
            unreachable!("file-backed test keys")
        }
        fn delete(&self, _: String) {
            unreachable!("file-backed test keys")
        }
    }
    on_gtk(|| {
        let (left, left_dir) = empty_window();
        let (right, right_dir) = empty_window();
        left.present();
        right.present();
        pump_ms(50);
        let start = |window: &MomentumWindow, dir: &std::path::Path, name: &str| {
            window
                .engine()
                .p2p_start(
                    Arc::new(WindowDelegate(glib::SendWeakRef::from(window.downgrade()))),
                    Arc::new(NoKeyring),
                    name.into(),
                    Some(dir.join("test-keys").to_string_lossy().into_owned()),
                )
                .unwrap()
        };
        start(&left, &left_dir, "left");
        let other = start(&right, &right_dir, "right");
        let code = right.engine().p2p_begin_pairing().unwrap();
        left.p2p_ask_code(None);
        pump_ms(80);
        let dialog = descendants(left.upcast_ref())
            .into_iter()
            .find_map(|widget| widget.downcast::<adw::AlertDialog>().ok())
            .unwrap();
        let fields = dialog.extra_child().unwrap();
        let address = fields.first_child().unwrap().downcast::<gtk::Entry>().unwrap();
        let digits = fields.last_child().unwrap().downcast::<gtk::Entry>().unwrap();
        assert!(gtk::prelude::WidgetExt::is_visible(&address));
        digits.set_text(&code);
        assert!(!dialog.is_response_enabled("link"));
        address.set_text(&format!("127.0.0.1:{}", other.port));
        digits.set_text("12345x");
        assert!(!dialog.is_response_enabled("link"));
        digits.set_text(&format!("{} {}", &code[..3], &code[3..]));
        assert!(dialog.is_response_enabled("link"));
        dialog.emit_by_name::<()>("response", &[&"link"]);
        for _ in 0..250 {
            if left.engine().p2p_devices().len() == 1 {
                break;
            }
            pump_ms(20);
        }
        assert_eq!(left.engine().p2p_devices()[0].name, "right");
        assert_eq!(right.engine().p2p_devices()[0].name, "left");
        dialog.close();
        pump_ms(300);
        left.p2p_edit_device(&left.engine().p2p_devices()[0]);
        pump_ms(80);
        let editor = descendants(left.upcast_ref())
            .into_iter()
            .filter_map(|widget| widget.downcast::<adw::AlertDialog>().ok())
            .find(|dlg| dlg.has_response("save"))
            .unwrap();
        let fields = editor.extra_child().unwrap();
        let alias = fields.first_child().unwrap().downcast::<adw::EntryRow>().unwrap();
        let ip = alias.next_sibling().unwrap().downcast::<adw::EntryRow>().unwrap();
        alias.set_text("Office");
        let route = format!("127.0.0.1:{}", other.port);
        ip.set_text(&route);
        editor.emit_by_name::<()>("response", &[&"save"]);
        let saved = &left.engine().p2p_devices()[0];
        assert_eq!(saved.name, "Office");
        assert_eq!(saved.manual_address.as_deref(), Some(route.as_str()));
        editor.close();
        assert!(
            left.engine()
                .add_task("GTK peer delivery".into(), momentum_core::View::Today)
                .changed
        );
        for _ in 0..250 {
            if !right.engine().all_tasks().is_empty() {
                break;
            }
            pump_ms(20);
        }
        assert_eq!(right.engine().all_tasks()[0].title, "GTK peer delivery");
        for _ in 0..100 {
            if [left.engine(), right.engine()]
                .iter()
                .all(|e| e.p2p_devices()[0].last_sync_ip.is_some())
            {
                break;
            }
            pump_ms(20);
        }
        for engine in [left.engine(), right.engine()] {
            assert_eq!(engine.p2p_devices()[0].last_sync_ip.as_deref(), Some("127.0.0.1"));
        }
        left.engine().p2p_stop();
        right.engine().p2p_stop();
        left.close();
        right.close();
    });
}
