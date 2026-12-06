// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dan Hart
//! Shared form for creating and editing a task: title, project, due day, estimate, tags, notes.
//! Builds and reads a [`momentum_core::TaskDraft`]; the engine does everything else (creating
//! or saving the task, ensuring new tags).
use adw::prelude::*;
use gettextrs::gettext;
use gtk::{gio, glib};
use momentum_core::{ClockTime, TaskDetail, TaskDraft, TaskLinkSource};
use std::cell::RefCell;
use std::rc::Rc;

use crate::window::MomentumWindow;

pub struct TaskForm {
    pub page: adw::PreferencesPage,
    pub group: adw::PreferencesGroup,
    pub title: adw::EntryRow,
    project: adw::ComboRow,
    project_ids: Vec<String>,
    due: Rc<RefCell<Option<String>>>,
    due_row: adw::ActionRow,
    pub(crate) time: adw::EntryRow,
    pub(crate) reminder: adw::ComboRow,
    /// Minutes before the scheduled time for each Reminder choice; `None` = no reminder.
    pub(crate) reminder_offsets: Vec<Option<u32>>,
    pub(crate) estimate: adw::EntryRow,
    tag_buttons: Vec<(String, gtk::ToggleButton)>,
    pub(crate) new_tags: adw::EntryRow,
    notes: gtk::TextView,
}

fn tomorrow() -> String {
    momentum_core::day_offset(momentum_core::today(), 1)
}

impl TaskForm {
    pub fn new(
        win: &MomentumWindow,
        task: Option<&TaskDetail>,
        default_project: &str,
        default_due: Option<String>,
    ) -> Self {
        let engine = win.engine();
        let colorful = win.colorful();
        let page = adw::PreferencesPage::new();
        let group = adw::PreferencesGroup::new();
        let title = adw::EntryRow::builder()
            .title(gettext("Title"))
            .text(task.map(|t| t.title.as_str()).unwrap_or(""))
            .build();
        crate::typography::register_content_root(&title);
        group.add(&title);

        // Project
        let projects = engine.projects();
        let project_ids: Vec<String> = projects.iter().map(|p| p.id.clone()).collect();
        let names = gtk::StringList::new(&projects.iter().map(|p| p.title.as_str()).collect::<Vec<_>>());
        let project = adw::ComboRow::builder().title(gettext("Project")).model(&names).build();
        // Colour-coded rows: folder icon in the project's colour, both in the button and the list.
        let classes: Rc<Vec<Option<String>>> = Rc::new(
            projects
                .iter()
                .map(|p| p.color.as_deref().filter(|_| colorful).and_then(|c| win.color_class(c)))
                .collect(),
        );
        let make_factory = || {
            let f = gtk::SignalListItemFactory::new();
            f.connect_setup(|_, item| {
                let item = item.downcast_ref::<gtk::ListItem>().unwrap();
                let b = gtk::Box::builder().spacing(8).build();
                b.append(&gtk::Image::from_icon_name("folder-symbolic"));
                b.append(&gtk::Label::builder().xalign(0.0).build());
                item.set_child(Some(&b));
            });
            f.connect_bind(glib::clone!(
                #[strong]
                classes,
                #[strong]
                names,
                move |_, item| {
                    let item = item.downcast_ref::<gtk::ListItem>().unwrap();
                    let b = item.child().and_downcast::<gtk::Box>().unwrap();
                    let (icon, label) = (
                        b.first_child().and_downcast::<gtk::Image>().unwrap(),
                        b.last_child().and_downcast::<gtk::Label>().unwrap(),
                    );
                    // ComboRow displays the selection through a one-item filtered
                    // model. Its presentation position is not the project index.
                    let object = item.item();
                    let index = object.as_ref().and_then(|selected| {
                        (0..names.n_items()).find(|&index| names.item(index).as_ref() == Some(selected))
                    });
                    let title = object.and_downcast::<gtk::StringObject>().map(|item| item.string());
                    label.set_label(title.as_deref().unwrap_or(""));
                    icon.set_css_classes(&[]);
                    if let Some(Some(c)) = index.and_then(|index| classes.get(index as usize)) {
                        icon.add_css_class(c);
                    }
                }
            ));
            f
        };
        project.set_factory(Some(&make_factory()));
        project.set_list_factory(Some(&make_factory()));
        let want = task.map(|t| t.project_id.as_str()).unwrap_or(default_project);
        project.set_selected(project_ids.iter().position(|i| i == want).unwrap_or(0) as u32);
        if task.is_some_and(|t| t.parent_id.is_some()) {
            project.set_visible(false);
        }
        group.add(&project);

        // Due day: calendar popover with quick choices
        let due = Rc::new(RefCell::new(task.and_then(|t| t.due_day.clone()).or(default_due)));
        let due_row = adw::ActionRow::builder().title(gettext("Due")).build();
        let pick = gtk::MenuButton::builder()
            .icon_name("x-office-calendar-symbolic")
            .valign(gtk::Align::Center)
            .css_classes(["flat"])
            .tooltip_text(gettext("Pick a day"))
            .build();
        pick.update_property(&[gtk::accessible::Property::Label(&gettext("Pick a day"))]);
        let cal = gtk::Calendar::new();
        let quick = gtk::Box::builder()
            .orientation(gtk::Orientation::Horizontal)
            .spacing(6)
            .homogeneous(true)
            .margin_top(6)
            .build();
        let pop_box = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
        pop_box.append(&cal);
        pop_box.append(&quick);
        let popover = gtk::Popover::builder().child(&pop_box).build();
        pick.set_popover(Some(&popover));
        let set_due = {
            let due = due.clone();
            let row = due_row.clone();
            move |v: Option<String>| {
                row.set_subtitle(
                    &v.as_deref()
                        .map(momentum_core::text::day_label)
                        .map(|l| crate::window::fmt_day(&l))
                        .unwrap_or_else(|| gettext("Not scheduled")),
                );
                *due.borrow_mut() = v;
            }
        };
        for (label, value) in [
            (gettext("Today"), Some(momentum_core::today())),
            (gettext("Tomorrow"), Some(tomorrow())),
            (gettext("None"), None),
        ] {
            let b = gtk::Button::builder().label(label).css_classes(["flat"]).build();
            b.connect_clicked(glib::clone!(
                #[strong]
                set_due,
                #[weak]
                popover,
                move |_| {
                    set_due(value.clone());
                    popover.popdown();
                }
            ));
            quick.append(&b);
        }
        cal.connect_day_selected(glib::clone!(
            #[strong]
            set_due,
            move |c| set_due(Some(c.date().format("%Y-%m-%d").unwrap().to_string()))
        ));
        let initial = due.borrow().clone();
        set_due(initial);
        due_row.add_suffix(&pick);
        group.add(&due_row);

        // Time of day: free text so "2pm" works; a time also pins the day (today if unset).
        let time = adw::EntryRow::builder()
            .title(gettext("Time, e.g. 14:30"))
            .text(
                task.and_then(|t| t.time)
                    .map(|t| crate::window::fmt_clock(&t))
                    .unwrap_or_default(),
            )
            .build();
        group.add(&time);
        let reminder_offsets: Vec<Option<u32>> = vec![
            None,
            Some(0),
            Some(5),
            Some(10),
            Some(15),
            Some(30),
            Some(60),
            Some(1440),
        ];
        let labels = [
            gettext("None"),
            gettext("At the scheduled time"),
            gettext("5 minutes before"),
            gettext("10 minutes before"),
            gettext("15 minutes before"),
            gettext("30 minutes before"),
            gettext("1 hour before"),
            gettext("1 day before"),
        ];
        let reminder = adw::ComboRow::builder()
            .title(gettext("Reminder"))
            .subtitle(gettext("Needs a time"))
            .model(&gtk::StringList::new(
                &labels.iter().map(String::as_str).collect::<Vec<_>>(),
            ))
            .sensitive(!time.text().is_empty())
            .build();
        if let Some(t) = task {
            if t.time.is_some() {
                let idx = reminder_offsets
                    .iter()
                    .position(|o| *o == t.reminder_minutes_before)
                    .unwrap_or(1);
                reminder.set_selected(idx as u32);
            }
        }
        group.add(&reminder);
        time.connect_changed(glib::clone!(
            #[weak]
            reminder,
            #[strong]
            due,
            #[strong]
            set_due,
            move |e| {
                let parsed = momentum_core::parse_time(e.text().to_string());
                reminder.set_sensitive(parsed.is_some());
                if parsed.is_some() && due.borrow().is_none() {
                    set_due(Some(momentum_core::today()));
                }
                if e.text().trim().is_empty() || parsed.is_some() {
                    e.remove_css_class("error");
                } else {
                    e.add_css_class("error");
                }
            }
        ));

        let estimate = adw::EntryRow::builder()
            .title(gettext("Estimate, e.g. 1h 30m"))
            .text(
                task.filter(|t| t.estimate_ms > 0.0)
                    .map(|t| crate::window::fmt_ms(t.estimate_ms))
                    .unwrap_or_default(),
            )
            .build();
        group.add(&estimate);

        // Tags: toggle chips for existing tags, entry for new ones
        let tags_group = adw::PreferencesGroup::builder().title(gettext("Tags")).build();
        let flow = gtk::FlowBox::builder()
            .selection_mode(gtk::SelectionMode::None)
            .column_spacing(6)
            .row_spacing(6)
            .margin_bottom(6)
            .build();
        let mut tag_buttons = vec![];
        for g in engine.tags() {
            let content = gtk::Box::builder().spacing(6).build();
            let icon = gtk::Image::from_icon_name("tag-symbolic");
            if let Some(c) = g.color.as_deref().filter(|_| colorful).and_then(|c| win.color_class(c)) {
                icon.add_css_class(&c);
            }
            content.append(&icon);
            content.append(&gtk::Label::new(Some(&g.title)));
            let b = gtk::ToggleButton::builder()
                .child(&content)
                .active(task.is_some_and(|t| t.tag_ids.contains(&g.id)))
                .css_classes(["pill"])
                .tooltip_text(&g.title)
                .build();
            b.update_property(&[gtk::accessible::Property::Label(&g.title)]);
            flow.insert(&b, -1);
            tag_buttons.push((g.id.clone(), b));
        }
        if !tag_buttons.is_empty() {
            tags_group.add(&flow);
        }
        let new_tags = adw::EntryRow::builder()
            .title(gettext("New tags, comma separated"))
            .build();
        tags_group.add(&new_tags);

        let notes_group = adw::PreferencesGroup::builder().title(gettext("Notes")).build();
        // Header-suffix copy button, the AdwPreferencesGroup pattern for group-level actions.
        let copy = gtk::Button::builder()
            .icon_name("edit-copy-symbolic")
            .tooltip_text(gettext("Copy Notes"))
            .valign(gtk::Align::Center)
            .css_classes(["flat"])
            .build();
        copy.update_property(&[gtk::accessible::Property::Label(&gettext("Copy Notes"))]);
        notes_group.set_header_suffix(Some(&copy));
        let notes = gtk::TextView::builder()
            .wrap_mode(gtk::WrapMode::WordChar)
            .top_margin(12)
            .bottom_margin(12)
            .left_margin(12)
            .right_margin(12)
            .height_request(420)
            .build();
        crate::typography::register_content_root(&notes);
        let copy_feedback: Rc<RefCell<Option<adw::Toast>>> = Rc::new(RefCell::new(None));
        copy.connect_clicked(glib::clone!(
            #[weak]
            notes,
            #[strong]
            copy_feedback,
            move |b| {
                let buf = notes.buffer();
                let text = buf.text(&buf.start_iter(), &buf.end_iter(), false);
                b.clipboard().set_text(&text);
                if let Some(overlay) = b
                    .ancestor(adw::ToastOverlay::static_type())
                    .and_downcast::<adw::ToastOverlay>()
                {
                    if let Some(previous) = copy_feedback.borrow_mut().take() {
                        previous.dismiss();
                    }
                    let toast = adw::Toast::builder().title(gettext("Notes copied")).timeout(2).build();
                    overlay.add_toast(toast.clone());
                    *copy_feedback.borrow_mut() = Some(toast);
                }
            }
        ));
        notes.buffer().set_text(task.map(|t| t.notes.as_str()).unwrap_or(""));
        notes.update_property(&[gtk::accessible::Property::Label(&gettext("Notes"))]);
        notes_group.add(
            &gtk::Frame::builder()
                .child(
                    &gtk::ScrolledWindow::builder()
                        .child(&notes)
                        .min_content_height(420)
                        .propagate_natural_height(true)
                        .build(),
                )
                .build(),
        );

        if let Some(task) = task {
            let links = momentum_core::task_links(task.title.clone(), task.notes.clone());
            if !links.is_empty() {
                let link_group = adw::PreferencesGroup::new();
                let buttons = gtk::Box::new(gtk::Orientation::Vertical, 6);
                for link in links {
                    let title = match link.source {
                        TaskLinkSource::Title => gettext("Open link in title"),
                        TaskLinkSource::Notes => gettext("Open link in notes"),
                    };
                    let content = gtk::Box::new(gtk::Orientation::Horizontal, 12);
                    content.append(&gtk::Image::from_icon_name("web-browser-symbolic"));
                    let labels = gtk::Box::new(gtk::Orientation::Vertical, 2);
                    let caption = gtk::Label::builder().label(&title).xalign(0.0).wrap(true).build();
                    let destination = gtk::Label::builder()
                        .label(&link.url)
                        .xalign(0.0)
                        .ellipsize(gtk::pango::EllipsizeMode::Middle)
                        .css_classes(["dim-label", "caption"])
                        .build();
                    labels.append(&caption);
                    labels.append(&destination);
                    content.append(&labels);
                    let button = gtk::LinkButton::builder()
                        .uri(&link.url)
                        .child(&content)
                        .height_request(48)
                        .tooltip_text(&link.url)
                        .build();
                    button.update_property(&[
                        gtk::accessible::Property::Label(&title),
                        gtk::accessible::Property::Description(&link.url),
                    ]);
                    button.connect_activate_link(|button| {
                        gtk::UriLauncher::new(&button.uri()).launch(
                            button.root().and_downcast::<gtk::Window>().as_ref(),
                            gio::Cancellable::NONE,
                            glib::clone!(
                                #[weak]
                                button,
                                move |result| {
                                    if result.is_err() {
                                        let alert = adw::AlertDialog::builder()
                                            .heading(gettext("Could not open link"))
                                            .build();
                                        alert.add_response("close", &gettext("Close"));
                                        alert.set_close_response("close");
                                        alert.present(Some(&button));
                                    }
                                }
                            ),
                        );
                        glib::Propagation::Stop
                    });
                    buttons.append(&button);
                }
                link_group.add(&buttons);
                page.add(&link_group);
            }
        }
        page.add(&group);
        page.add(&tags_group);
        page.add(&notes_group);
        Self {
            page,
            group,
            title,
            project,
            project_ids,
            due,
            due_row,
            time,
            reminder,
            reminder_offsets,
            estimate,
            tag_buttons,
            new_tags,
            notes,
        }
    }

    pub fn title_text(&self) -> String {
        self.title.text().trim().to_string()
    }
    pub fn project_id(&self) -> String {
        self.project_ids
            .get(self.project.selected() as usize)
            .cloned()
            .unwrap_or_default()
    }
    pub fn due_day(&self) -> Option<String> {
        self.due.borrow().clone()
    }
    /// The time typed in the form, when it parses.
    pub fn time_value(&self) -> Option<ClockTime> {
        momentum_core::parse_time(self.time.text().to_string())
    }
    pub fn reminder_minutes_before(&self) -> Option<u32> {
        self.time_value()?;
        self.reminder_offsets
            .get(self.reminder.selected() as usize)
            .copied()
            .flatten()
    }
    pub fn estimate_ms(&self) -> f64 {
        crate::window::parse_ms(&self.estimate.text()).unwrap_or(0.0)
    }
    pub fn notes_text(&self) -> String {
        let b = self.notes.buffer();
        b.text(&b.start_iter(), &b.end_iter(), false).to_string()
    }
    /// Existing tags toggled on.
    pub fn tag_ids(&self) -> Vec<String> {
        self.tag_buttons
            .iter()
            .filter(|(_, b)| b.is_active())
            .map(|(id, _)| id.clone())
            .collect()
    }
    /// New tag names typed in, comma separated; the engine creates or reuses each one.
    pub fn new_tag_names(&self) -> Vec<String> {
        self.new_tags
            .text()
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    }
    /// What the form has to hand the engine, to create or save a task.
    #[allow(clippy::wrong_self_convention)] // the form stays alive; window.rs reads it after
    pub fn into_draft(&self) -> TaskDraft {
        TaskDraft {
            title: self.title_text(),
            project_id: self.project_id(),
            due_day: self.due_day(),
            time: self.time_value(),
            reminder_minutes_before: self.reminder_minutes_before(),
            estimate_ms: self.estimate_ms(),
            notes: self.notes_text(),
            tag_ids: self.tag_ids(),
            new_tags: self.new_tag_names(),
        }
    }
    #[allow(dead_code)]
    pub fn due_row(&self) -> &adw::ActionRow {
        &self.due_row
    }
}
