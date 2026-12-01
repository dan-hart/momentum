// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dan Hart

use adw::prelude::*;
use gettextrs::{gettext, ngettext};
use gtk::{gio, glib, pango};
use momentum_core::{AccomplishmentBucket, AccomplishmentPeriod as Period, Accomplishments, Engine};
use momentum_model::{day_from_days, day_number};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

mod parade;
use parade::Parade;

#[derive(Clone, Copy, PartialEq, Eq)]
struct Query {
    period: Period,
    offset: i32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Chart {
    Time,
    Project,
}

pub(crate) struct Page {
    root: gtk::Overlay,
    previous: gtk::Button,
    next: gtk::Button,
    range: gtk::Label,
    chart_group: gtk::Box,
    plot: gtk::Box,
    detail: gtk::Label,
    history: gtk::Expander,
    history_content: gtk::Box,
    history_limit: Cell<usize>,
    engine: Arc<Engine>,
    query: Cell<Query>,
    pending: Cell<Option<Query>>,
    refresh_pending: Cell<bool>,
    revision: Cell<u64>,
    data: RefCell<Option<Accomplishments>>,
    chart: Cell<Chart>,
    selected: Cell<Option<usize>>,
    choices: RefCell<Vec<gtk::ToggleButton>>,
}

impl Page {
    pub(crate) fn new(engine: Arc<Engine>) -> Rc<Self> {
        let root = gtk::Overlay::new();
        root.set_widget_name("accomplishments-page");
        crate::typography::register_content_root(&root);
        let content = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(12)
            .margin_top(12)
            .margin_bottom(12)
            .build();
        root.set_child(Some(&content));

        let periods = gtk::Box::builder().homogeneous(true).css_classes(["linked"]).build();
        periods.set_accessible_role(gtk::AccessibleRole::Group);
        periods.update_property(&[gtk::accessible::Property::Label(&gettext("Period"))]);
        content.append(&periods);
        let range_row = gtk::Box::builder().spacing(6).build();
        let range = gtk::Label::builder()
            .hexpand(true)
            .xalign(0.0)
            .wrap(true)
            .wrap_mode(pango::WrapMode::WordChar)
            .css_classes(["heading"])
            .build();
        range_row.append(&range);
        let previous = icon_button("go-previous-symbolic", &gettext("Previous period"));
        let next = icon_button("go-next-symbolic", &gettext("Next period"));
        range_row.append(&previous);
        range_row.append(&next);
        content.append(&range_row);

        let chart_group = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(8)
            .css_classes(["accomplishments-chart", "card"])
            .build();
        content.append(&chart_group);
        let plot = gtk::Box::builder().orientation(gtk::Orientation::Vertical).build();
        let detail = gtk::Label::builder()
            .wrap(true)
            .wrap_mode(pango::WrapMode::WordChar)
            .xalign(0.0)
            .css_classes(["caption", "dim-label"])
            .build();
        let history_content = gtk::Box::new(gtk::Orientation::Vertical, 12);
        let history = gtk::Expander::builder()
            .label(gettext("Completed tasks"))
            .expanded(true)
            .visible(false)
            .child(&history_content)
            .build();
        content.append(&history);

        let page = Rc::new(Self {
            root,
            previous,
            next,
            range,
            chart_group,
            plot,
            detail,
            history,
            history_content,
            history_limit: Cell::new(100),
            engine,
            query: Cell::new(Query {
                period: Period::Day,
                offset: 0,
            }),
            pending: Cell::new(None),
            refresh_pending: Cell::new(false),
            revision: Cell::new(0),
            data: RefCell::new(None),
            chart: Cell::new(Chart::Time),
            selected: Cell::new(None),
            choices: RefCell::new(Vec::new()),
        });

        let mut first: Option<gtk::ToggleButton> = None;
        for (period, title, name) in [
            (Period::Day, gettext("Day"), "day"),
            (Period::Week, gettext("Week"), "week"),
            (Period::Month, gettext("Month"), "month"),
            (Period::Year, gettext("Year"), "year"),
            (Period::AllTime, gettext("All time"), "all-time"),
        ] {
            let button = gtk::ToggleButton::with_label(&title);
            button.set_widget_name(&format!("accomplishments-period-{name}"));
            button.add_css_class("accomplishments-period");
            if let Some(label) = button.child().and_downcast::<gtk::Label>() {
                label.set_wrap(true);
                label.set_wrap_mode(pango::WrapMode::WordChar);
                label.set_justify(gtk::Justification::Center);
            }
            if let Some(first) = &first {
                button.set_group(Some(first));
            } else {
                button.set_active(true);
                first = Some(button.clone());
            }
            let weak = Rc::downgrade(&page);
            button.connect_toggled(move |button| {
                if button.is_active() {
                    if let Some(page) = weak.upgrade() {
                        page.set_query(Query { period, offset: 0 });
                    }
                }
            });
            periods.append(&button);
        }
        for (button, direction) in [(&page.previous, -1), (&page.next, 1)] {
            let weak = Rc::downgrade(&page);
            button.connect_clicked(move |_| {
                if let Some(page) = weak.upgrade() {
                    let Query { period, offset } = page.query.get();
                    page.set_query(Query {
                        period,
                        offset: offset.saturating_add(direction).min(0),
                    });
                }
            });
        }

        let chart_controls = gtk::Box::builder().spacing(6).build();
        let modes = gtk::Box::builder()
            .hexpand(true)
            .halign(gtk::Align::Start)
            .css_classes(["linked"])
            .build();
        modes.set_accessible_role(gtk::AccessibleRole::Group);
        modes.update_property(&[gtk::accessible::Property::Label(&gettext("Chart view"))]);
        let by_time = gtk::ToggleButton::with_label(&gettext("By time"));
        let by_project = gtk::ToggleButton::with_label(&gettext("By project"));
        by_time.set_active(true);
        by_project.set_group(Some(&by_time));
        for (mode, button) in [(Chart::Time, by_time), (Chart::Project, by_project)] {
            button.add_css_class("accomplishments-period");
            let weak = Rc::downgrade(&page);
            button.connect_toggled(move |button| {
                if button.is_active() {
                    if let Some(page) = weak.upgrade() {
                        page.chart.set(mode);
                        page.selected.set(None);
                        page.history_limit.set(100);
                        page.render();
                    }
                }
            });
            modes.append(&button);
        }
        chart_controls.append(&modes);
        let celebrate = gtk::Button::with_label(&gettext("Celebrate"));
        celebrate.add_css_class("suggested-action");
        celebrate.add_css_class("pill");
        celebrate.set_widget_name("accomplishments-celebrate");
        crate::celebration_colors::apply(&celebrate);
        let parade = Parade::new(&page.root);
        let weak = Rc::downgrade(&page);
        celebrate.connect_clicked(move |button| {
            if weak.upgrade().is_some() {
                button.announce(
                    &gettext("Marching band celebration"),
                    gtk::AccessibleAnnouncementPriority::Medium,
                );
                parade.play();
            }
        });
        page.detail.set_widget_name("accomplishments-chart-detail");
        page.chart_group.append(&chart_controls);
        page.chart_group.append(&page.plot);
        page.chart_group.append(&page.detail);
        chart_controls.append(&celebrate);
        // Loading and empty states use the same card without chart controls.
        chart_controls.set_widget_name("accomplishments-chart-controls");
        page.set_empty(&gettext("Loading completed tasks…"));
        page.update_navigation();
        page
    }

    pub(crate) fn widget(&self) -> &gtk::Overlay {
        &self.root
    }

    pub(crate) fn refresh(self: &Rc<Self>) {
        let query = self.query.get();
        if self.pending.get() == Some(query) {
            self.refresh_pending.set(true);
            return;
        }
        self.pending.set(Some(query));
        self.refresh_pending.set(false);
        let revision = self.revision.get().wrapping_add(1);
        self.revision.set(revision);
        let weak = Rc::downgrade(self);
        let engine = Arc::clone(&self.engine);
        glib::spawn_future_local(async move {
            let week_start = locale_week_start();
            let result =
                gio::spawn_blocking(move || engine.accomplishments(query.period, query.offset, week_start)).await;
            let Some(page) = weak.upgrade() else { return };
            if page.revision.get() != revision {
                return;
            }
            page.pending.set(None);
            match result {
                Ok(data) if page.data.borrow().as_ref() != Some(&data) => {
                    if page.selected.get().is_some_and(|idx| match page.chart.get() {
                        Chart::Time => idx >= data.time_buckets.len(),
                        Chart::Project => page
                            .data
                            .borrow()
                            .as_ref()
                            .and_then(|old| old.projects.get(idx))
                            .zip(data.projects.get(idx))
                            .is_none_or(|(old, new)| old.id != new.id),
                    }) {
                        page.selected.set(None);
                    }
                    *page.data.borrow_mut() = Some(data);
                    page.render();
                }
                Ok(_) => {}
                Err(_) => {
                    page.data.borrow_mut().take();
                    page.set_empty(&gettext("Could not load completed tasks."));
                }
            }
            if page.refresh_pending.replace(false) {
                page.refresh();
            }
        });
    }

    fn set_query(self: &Rc<Self>, query: Query) {
        if self.query.replace(query) == query {
            return;
        }
        self.selected.set(None);
        self.history_limit.set(100);
        self.data.borrow_mut().take();
        self.range.set_label("");
        self.update_navigation();
        self.set_empty(&gettext("Loading completed tasks…"));
        self.refresh();
    }

    fn update_navigation(&self) {
        let query = self.query.get();
        self.previous.set_visible(query.period != Period::AllTime);
        self.next.set_visible(query.period != Period::AllTime);
        self.next.set_sensitive(query.offset < 0);
    }

    fn set_empty(&self, text: &str) {
        if let Some(controls) = self.chart_group.first_child() {
            controls.set_visible(false);
        }
        clear(&self.plot);
        clear(&self.history_content);
        self.history.set_visible(false);
        self.detail.set_label(text);
        self.choices.borrow_mut().clear();
    }

    fn render(self: &Rc<Self>) {
        let data = self.data.borrow();
        let Some(data) = data.as_ref() else { return };
        let query = self.query.get();
        self.range.set_label(&period_label(query, data));
        if data.tasks.is_empty() {
            self.set_empty(&gettext("No completed tasks recorded for this period."));
            return;
        }
        if let Some(controls) = self.chart_group.first_child() {
            controls.set_visible(true);
        }
        let focused = self.choices.borrow().iter().position(|choice| choice.has_focus());
        clear(&self.plot);
        self.choices.borrow_mut().clear();
        match self.chart.get() {
            Chart::Time => self.draw_time(data),
            Chart::Project => self.draw_projects(data),
        }
        self.present_selection(data);
        if let Some(choice) = focused.and_then(|index| self.choices.borrow().get(index).cloned()) {
            choice.grab_focus();
        }
    }

    fn add_choice(self: &Rc<Self>, button: &gtk::ToggleButton, index: usize, label: &str) {
        button.update_property(&[gtk::accessible::Property::Label(label)]);
        button.set_tooltip_text(Some(label));
        button.set_active(self.selected.get() == Some(index));
        let weak = Rc::downgrade(self);
        button.connect_clicked(move |_| {
            let Some(page) = weak.upgrade() else { return };
            let selected = (page.selected.get() != Some(index)).then_some(index);
            page.selected.set(selected);
            page.history_limit.set(100);
            page.history.set_expanded(true);
            for (index, button) in page.choices.borrow().iter().enumerate() {
                button.set_active(selected == Some(index));
            }
            if let Some(data) = page.data.borrow().as_ref() {
                page.present_selection(data);
            };
        });
        self.choices.borrow_mut().push(button.clone());
    }

    fn draw_time(self: &Rc<Self>, data: &Accomplishments) {
        let period = self.query.get().period;
        let maximum = data
            .time_buckets
            .iter()
            .map(|bucket| bucket.count)
            .max()
            .unwrap_or(1)
            .max(1);
        let tick = maximum.div_ceil(3);
        let steps = maximum.div_ceil(tick);
        let scale = u64::from(steps) * u64::from(tick);
        let plot = gtk::Box::builder().spacing(5).build();
        plot.set_accessible_role(gtk::AccessibleRole::Group);
        plot.update_property(&[gtk::accessible::Property::Label(&gettext("Completed tasks by time"))]);
        let axis = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .homogeneous(true)
            .build();
        for index in (0..=steps).rev() {
            let label = gtk::Label::builder()
                .label((u64::from(index) * u64::from(tick)).to_string())
                .xalign(1.0)
                .css_classes(["dim-label", "caption", "numeric"])
                .build();
            axis.append(&label);
        }
        let axis_bottom_pad = gtk::Box::builder().height_request(20).build();
        let axis_wrap = gtk::Box::new(gtk::Orientation::Vertical, 0);
        axis.set_vexpand(true);
        axis_wrap.append(&axis);
        axis_wrap.append(&axis_bottom_pad);
        plot.append(&axis_wrap);
        let scroll = gtk::ScrolledWindow::builder()
            .hexpand(true)
            .hscrollbar_policy(gtk::PolicyType::Automatic)
            .vscrollbar_policy(gtk::PolicyType::Never)
            .build();
        let cols = gtk::Box::builder().homogeneous(true).spacing(2).build();
        scroll.set_child(Some(&cols));
        plot.append(&scroll);
        self.plot.append(&plot);
        for (index, bucket) in data.time_buckets.iter().enumerate() {
            let color_bar = gtk::Box::builder()
                .height_request(((u64::from(bucket.count) * 94).div_ceil(scale)) as i32)
                .hexpand(true)
                .valign(gtk::Align::End)
                .halign(if data.time_buckets.len() > 12 {
                    gtk::Align::Fill
                } else {
                    gtk::Align::Center
                })
                .css_classes(["accomplishments-bar-fill"])
                .visible(bucket.count > 0)
                .build();
            // Fill approximately two thirds of a normal slot while leaving room for
            // the date labels and GTK focus ring in very narrow windows.
            color_bar.set_width_request(match period {
                Period::Day => 30,
                Period::Week | Period::Month => 19,
                Period::Year | Period::AllTime => 9,
            });
            let area = gtk::Box::builder()
                .height_request(94)
                .css_classes(["accomplishments-plot-slot"])
                .build();
            area.append(&color_bar);
            let label = gtk::Label::builder()
                .label(short_bucket(period, bucket, index))
                .max_width_chars(5)
                .ellipsize(pango::EllipsizeMode::End)
                .height_request(20)
                .css_classes(["caption", "dim-label"])
                .build();
            let col = gtk::Box::new(gtk::Orientation::Vertical, 0);
            col.append(&area);
            col.append(&label);
            let button = gtk::ToggleButton::builder()
                .child(&col)
                .css_classes(["flat", "accomplishments-bar"])
                .build();
            if bucket.count > 0 {
                button.set_widget_name("accomplishments-bar-with-completions");
            }
            let summary = count_label(&full_bucket(period, bucket), bucket.count);
            self.add_choice(&button, index, &summary);
            cols.append(&button);
        }
    }

    fn draw_projects(self: &Rc<Self>, data: &Accomplishments) {
        let projects = gtk::Box::builder()
            .orientation(gtk::Orientation::Vertical)
            .spacing(2)
            .build();
        projects.set_accessible_role(gtk::AccessibleRole::Group);
        projects.update_property(&[gtk::accessible::Property::Label(&gettext("Completed tasks by project"))]);
        let wheel = gtk::DrawingArea::builder()
            .content_width(112)
            .content_height(112)
            .build();
        // Tie Cairo's style-aware drawing to GTK's native accent invalidation.
        wheel.add_css_class("accent");
        wheel.set_accessible_role(gtk::AccessibleRole::Presentation);
        let counts: Vec<u32> = data.projects.iter().map(|project| project.count).collect();
        wheel.set_draw_func(move |_, context, width, height| {
            let total: f64 = counts.iter().map(|&count| f64::from(count)).sum();
            if total == 0.0 {
                return;
            }
            let center_x = f64::from(width) / 2.0;
            let center_y = f64::from(height) / 2.0;
            let radius = (center_x.min(center_y) - 12.0).max(1.0);
            let mut angle = -std::f64::consts::FRAC_PI_2;
            context.set_line_width(15.0);
            for (index, count) in counts.iter().enumerate() {
                let portion = f64::from(*count) / total;
                let end = angle + portion * std::f64::consts::TAU;
                let gap = (end - angle).mul_add(0.2, 0.0).min(0.028);
                let (r, g, b) = series_color(index);
                context.set_source_rgb(r, g, b);
                context.arc(center_x, center_y, radius, angle + gap, end - gap);
                context.stroke().ok();
                angle = end;
            }
        });
        self.plot.append(&wheel);
        self.plot.append(&projects);
        for (index, project) in data.projects.iter().enumerate() {
            let title = project_label(&project.id, &project.name);
            let line = gtk::Box::builder().spacing(8).build();
            let mark = gtk::DrawingArea::builder().content_width(9).content_height(9).build();
            mark.add_css_class("accent");
            mark.set_accessible_role(gtk::AccessibleRole::Presentation);
            mark.set_draw_func(move |_, context, width, height| {
                let (r, g, b) = series_color(index);
                context.set_source_rgb(r, g, b);
                context.arc(
                    f64::from(width) / 2.0,
                    f64::from(height) / 2.0,
                    4.0,
                    0.0,
                    std::f64::consts::TAU,
                );
                context.fill().ok();
            });
            line.append(&mark);
            line.append(
                &gtk::Label::builder()
                    .label(&title)
                    .hexpand(true)
                    .xalign(0.0)
                    .wrap(true)
                    .wrap_mode(pango::WrapMode::WordChar)
                    .build(),
            );
            let count = gtk::Label::new(Some(&project.count.to_string()));
            count.add_css_class("numeric");
            line.append(&count);
            let button = gtk::ToggleButton::builder().child(&line).css_classes(["flat"]).build();
            self.add_choice(&button, index, &count_label(&title, project.count));
            projects.append(&button);
        }
    }

    fn present_selection(self: &Rc<Self>, data: &Accomplishments) {
        let selected = self.selected.get();
        let project = if self.chart.get() == Chart::Project {
            selected.and_then(|index| data.projects.get(index))
        } else {
            None
        };
        let bucket = if self.chart.get() == Chart::Time {
            selected.and_then(|index| data.time_buckets.get(index))
        } else {
            None
        };
        let detail = if let Some(project) = project {
            count_label(&project_label(&project.id, &project.name), project.count)
        } else if let Some(bucket) = bucket {
            count_label(&full_bucket(self.query.get().period, bucket), bucket.count)
        } else if self.chart.get() == Chart::Time {
            gettext("Select a bar to revisit what you finished.")
        } else {
            gettext("Select a project to revisit what you finished.")
        };
        self.detail.set_label(&detail);
        self.history.set_visible(true);
        clear(&self.history_content);
        let mut section: Option<(String, gtk::ListBox)> = None;
        let mut tasks = data
            .tasks
            .iter()
            .filter(|task| {
                project.is_none_or(|group| task.project_id == group.id)
                    && bucket.is_none_or(|_| selected == Some(task.bucket_index as usize))
            })
            .peekable();
        for task in tasks.by_ref().take(self.history_limit.get()) {
            if section.as_ref().is_none_or(|(day, _)| day != &task.finished_day) {
                let heading = gtk::Label::builder()
                    .label(format_date(&task.finished_day, "%A, %x"))
                    .xalign(0.0)
                    .wrap(true)
                    .css_classes(["heading"])
                    .build();
                self.history_content.append(&heading);
                let list = gtk::ListBox::builder()
                    .selection_mode(gtk::SelectionMode::None)
                    .css_classes(["boxed-list"])
                    .build();
                self.history_content.append(&list);
                section = Some((task.finished_day.clone(), list));
            }
            let title = if task.title.is_empty() {
                gettext("Untitled task")
            } else {
                task.title.clone()
            };
            let row = adw::ActionRow::builder()
                .title(title)
                .use_markup(false)
                .selectable(false)
                .activatable(false)
                .build();
            let icon = gtk::Image::from_icon_name("object-select-symbolic");
            icon.set_accessible_role(gtk::AccessibleRole::Presentation);
            if task.parent_id.is_some() {
                icon.set_margin_start(16);
            }
            row.add_prefix(&icon);
            section.as_ref().unwrap().1.append(&row);
        }
        if tasks.peek().is_some() {
            let button = gtk::Button::with_label(&gettext("Show more"));
            button.set_halign(gtk::Align::Center);
            let weak = Rc::downgrade(self);
            button.connect_clicked(move |_| {
                let Some(page) = weak.upgrade() else { return };
                page.history_limit.set(page.history_limit.get().saturating_add(100));
                if let Some(data) = page.data.borrow().as_ref() {
                    page.present_selection(data);
                };
            });
            self.history_content.append(&button);
        }
        if section.is_none() {
            let label = gtk::Label::builder()
                .label(gettext("No completed tasks recorded here."))
                .xalign(0.0)
                .wrap(true)
                .css_classes(["dim-label"])
                .build();
            self.history_content.append(&label);
        }
    }
}

fn clear(container: &gtk::Box) {
    while let Some(child) = container.first_child() {
        container.remove(&child);
    }
}

fn icon_button(icon: &str, label: &str) -> gtk::Button {
    let button = gtk::Button::builder()
        .icon_name(icon)
        .tooltip_text(label)
        .css_classes(["flat"])
        .build();
    button.update_property(&[gtk::accessible::Property::Label(label)]);
    button
}

fn locale_week_start() -> u8 {
    // The GTK calendar's translated convention uses Sunday = 0.
    const GTK_WEEK_START: &str = "calendar:week_start:0";
    glib::dgettext(Some("gtk40"), GTK_WEEK_START)
        .strip_prefix("calendar:week_start:")
        .and_then(|day| day.parse::<u8>().ok())
        .map(|day| match day {
            0 => 7,
            1..=6 => day,
            _ => 1,
        })
        .unwrap_or(1)
}

fn format_date(day: &str, format: &str) -> String {
    day_number(day)
        .and_then(|number| {
            let (year, month, day) = day_from_days(number);
            glib::DateTime::from_local(year as i32, month as i32, day as i32, 12, 0, 0.0).ok()
        })
        .and_then(|date| date.format(format).ok())
        .map_or_else(|| day.to_string(), |date| date.to_string())
}

fn range_label(start: &str, end: &str) -> String {
    if start == end {
        return format_date(start, "%x");
    }
    gettext("{} – {}")
        .replacen("{}", &format_date(start, "%x"), 1)
        .replacen("{}", &format_date(end, "%x"), 1)
}

fn period_label(query: Query, data: &Accomplishments) -> String {
    if query.period == Period::AllTime {
        return gettext("All time");
    }
    if query.offset == 0 {
        let title = match query.period {
            Period::Day => gettext("Today"),
            Period::Week => gettext("This week"),
            Period::Month => gettext("This month"),
            Period::Year => gettext("This year"),
            Period::AllTime => unreachable!(),
        };
        return format!("{title}  ·  {}", range_label(&data.start_day, &data.end_day));
    }
    range_label(&data.start_day, &data.end_day)
}

fn short_bucket(period: Period, bucket: &AccomplishmentBucket, index: usize) -> String {
    if let Some(hour) = bucket.start_hour {
        return format!("{hour:02}:00");
    }
    let format = match period {
        Period::Week => "%a",
        Period::Month | Period::Day => "%e",
        Period::Year if index % 2 != 0 => return String::new(),
        Period::Year => "%b",
        Period::AllTime => "%Y",
    };
    format_date(&bucket.start_day, format).trim().to_owned()
}

fn full_bucket(period: Period, bucket: &AccomplishmentBucket) -> String {
    if let Some(hour) = bucket.start_hour {
        return format!("{hour:02}:00 – {:02}:00", hour + 6);
    }
    match period {
        Period::Year => format_date(&bucket.start_day, "%B"),
        Period::AllTime => format_date(&bucket.start_day, "%Y"),
        _ => range_label(&bucket.start_day, &bucket.end_day),
    }
}

fn count_label(label: &str, count: u32) -> String {
    let count = ngettext("{} task completed", "{} tasks completed", count).replace("{}", &count.to_string());
    format!("{label} · {count}")
}

fn project_label(id: &str, name: &str) -> String {
    if id == momentum_model::INBOX_PROJECT_ID {
        gettext("Inbox")
    } else if name.is_empty() {
        gettext("No Project")
    } else {
        name.to_owned()
    }
}

fn series_color(index: usize) -> (f64, f64, f64) {
    let style = adw::StyleManager::default();
    if index % 5 == 0 || style.is_high_contrast() {
        let accent = style.accent_color_rgba();
        return (
            f64::from(accent.red()),
            f64::from(accent.green()),
            f64::from(accent.blue()),
        );
    }
    // Adwaita's blue, teal, purple, and green chart accents. The legend retains
    // project names and counts alongside the swatches.
    let colors = if style.is_dark() {
        [
            (0.51, 0.82, 1.0),
            (0.48, 0.87, 0.96),
            (0.98, 0.65, 1.0),
            (0.55, 0.90, 0.60),
        ]
    } else {
        [
            (0.02, 0.38, 0.75),
            (0.0, 0.44, 0.52),
            (0.54, 0.22, 0.64),
            (0.08, 0.47, 0.18),
        ]
    };
    colors[index % 5 - 1]
}
