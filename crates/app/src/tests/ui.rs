// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dan Hart
//! Window tests: every feature driven the way the UI drives it, on a headless display.
//! This file is a child module of `window` (see the `#[path]` there), so private methods
//! are in reach. Each test gets its own window over its own data directory. Store state is
//! read and written through `win.engine().with_store[_mut]`, since the window itself only
//! holds `Arc<momentum_core::Engine>` now.
use super::*;
use crate::tests::support::*;
use momentum_model::*;
use serde_json::json;

fn today_n() -> i64 {
    day_number(&today_str()).unwrap()
}

fn reset_typography_settings() {
    let settings = settings();
    for key in [
        "typography-font",
        "typography-content-scale",
        "typography-interface-scale",
    ] {
        settings.reset(key);
    }
}

#[test]
fn today_view_shows_only_today_morning_evening_groups() {
    on_gtk(|| {
        let (win, _dir) = demo_window();
        let h = headings(&win);
        assert_eq!(h, ["Morning", "Today", "Evening"]);
        let rows = row_ids(&win);
        let morning = id_of(&win, "Stretch and plan the day");
        let overdue = id_of(&win, "Renew library books");
        assert_eq!(rows[0], morning, "the morning comes first");
        assert_eq!(rows[1], overdue, "then what slipped, first within Today");
        let tonight = id_of(&win, "Read two chapters");
        let dentist = id_of(&win, "Dentist appointment");
        assert!(rows.iter().position(|r| *r == dentist) < rows.iter().position(|r| *r == tonight));
        assert!(!h.iter().any(|x| x.starts_with("Completed")), "nothing done yet");
        assert!(!shown(&*win.imp().empty) && shown(&*win.imp().task_box));
    });
}

#[test]
fn unchanged_refresh_keeps_the_existing_task_widgets() {
    on_gtk(|| {
        let (win, _dir) = demo_window();
        let section = win.imp().task_box.first_child().unwrap();
        win.refresh();
        assert_eq!(win.imp().task_box.first_child(), Some(section.clone()));

        win.add_task("Changed task projection");
        assert_ne!(win.imp().task_box.first_child(), Some(section));
        assert!(row_ids(&win).contains(&id_of(&win, "Changed task projection")));
    });
}

#[test]
fn inbox_cleanup_previews_selected_edits_and_undoes_the_batch() {
    on_gtk(|| {
        let (win, _dir) = empty_window();
        let engine = win.engine();
        let inbox = View::project(INBOX_PROJECT_ID);
        let title = "review travel itinerary https://example.invalid/itinerary";
        let skipped_title = "read https://example.invalid/article";
        let tag = engine.add_tag("travel".into()).expect("fixture tag");
        engine.add_task(title.into(), inbox.clone());
        engine.add_task(skipped_title.into(), inbox.clone());
        let edited = id_of(&win, title);
        let skipped = id_of(&win, skipped_title);

        assert!(!shown(&*win.imp().inbox_cleanup_clamp));
        win.go_to(inbox);
        assert!(shown(&*win.imp().inbox_cleanup_clamp));
        win.set_selecting(true);
        assert!(!shown(&*win.imp().inbox_cleanup_clamp));
        win.set_selecting(false);
        win.present();

        assert!(gtk::prelude::WidgetExt::activate_action(&win, "win.clean-up-inbox", None).is_ok());
        pump();
        let dialog = win.visible_dialog().expect("Inbox cleanup preview");
        assert_eq!(dialog.title().as_str(), "Clean Up Inbox");
        let widgets = descendants(dialog.upcast_ref());
        let choice = |name: &str| {
            widgets
                .iter()
                .filter_map(|widget| widget.downcast_ref::<gtk::CheckButton>())
                .find(|button| button.widget_name() == name)
                .unwrap_or_else(|| panic!("missing cleanup selection for {name}"))
        };
        choice(&skipped).set_active(false);
        choice(&format!("inbox-cleanup-tag-{tag}")).set_active(false);
        assert_eq!(engine.task_title(edited.clone()).as_deref(), Some(title));

        widgets
            .into_iter()
            .filter_map(|widget| widget.downcast::<gtk::Button>().ok())
            .find(|button| button.label().as_deref() == Some("Apply Changes"))
            .expect("Apply Changes")
            .emit_clicked();
        pump();

        let task = engine.task_detail(edited.clone()).expect("edited task");
        assert!(!task.title.contains("https://"));
        assert!(task.notes.contains("https://example.invalid/itinerary"));
        assert!(task.tag_ids.is_empty(), "unchecked tag is not added");
        assert_eq!(engine.task_title(skipped).as_deref(), Some(skipped_title));

        assert!(gtk::prelude::WidgetExt::activate_action(&win, "win.undo", None).is_ok());
        let task = engine.task_detail(edited).expect("restored task");
        assert_eq!(task.title, title);
        assert!(task.notes.is_empty());
        win.close();
    });
}

#[test]
fn quick_add_parses_tags_and_estimate_and_plans_for_the_current_view() {
    on_gtk(|| {
        let (win, _dir) = demo_window();
        win.add_task("Buy milk #home 30m");
        pump();
        let id = id_of(&win, "Buy milk");
        let (due_day, estimate, tag_ids) = win.engine().with_store(|s| {
            let t = &s.state.task.entities[&id];
            (t.due_day.clone(), t.time_estimate, t.tag_ids.clone())
        });
        assert_eq!(due_day.as_deref(), Some(today_str().as_str()), "added from Today");
        assert_eq!(estimate, 1_800_000.0);
        let tag_id = win
            .engine()
            .with_store(|s| s.state.tag.iter().find(|g| g.title == "home").map(|g| g.id.clone()))
            .expect("tag created on the fly");
        assert_eq!(tag_ids, vec![tag_id]);
        assert!(row_ids(&win).contains(&id));
        win.add_task("   ");
        assert!(win
            .engine()
            .with_store(|s| s.state.task.iter().all(|t| !t.title.is_empty())));
    });
}
#[test]
fn adding_from_tonight_tags_evening_and_from_a_tag_view_applies_that_tag() {
    on_gtk(|| {
        let (win, _dir) = demo_window();
        win.go_to(View::Tonight);
        win.add_task("Wind down");
        let id = id_of(&win, "Wind down");
        assert!(row_ids(&win).contains(&id));
        let (has_evening, urgent) = win.engine().with_store(|s| {
            let evening = s.state.tag.iter().find(|g| g.title == "Evening").unwrap().id.clone();
            let has_evening = s.state.task.entities[&id].tag_ids.contains(&evening);
            let urgent = s.state.tag.iter().find(|g| g.title == "urgent").unwrap().id.clone();
            (has_evening, urgent)
        });
        assert!(has_evening);
        win.go_to(View::tag(&urgent));
        win.add_task("Fire drill");
        let id = id_of(&win, "Fire drill");
        assert!(win
            .engine()
            .with_store(|s| s.state.task.entities[&id].tag_ids.contains(&urgent)));
        assert!(row_ids(&win).contains(&id));
    });
}
#[test]
fn completing_moves_to_completed_section_and_undo_reverts() {
    on_gtk(|| {
        let (win, _dir) = demo_window();
        let id = id_of(&win, "Write release notes for 0.1");
        win.set_done(&id, true);
        pump();
        assert!(win.engine().with_store(|s| s.state.task.entities[&id].is_done));
        assert!(headings(&win).contains(&"Completed (1)".to_string()));
        assert_eq!(row_ids(&win).last(), Some(&id), "completed tasks sink to the bottom");
        win.undo_last();
        pump();
        assert!(!win.engine().with_store(|s| s.state.task.entities[&id].is_done));
        assert!(!headings(&win).iter().any(|h| h.starts_with("Completed")));
    });
}
#[test]
fn all_done_panel_appears_when_every_task_is_complete() {
    on_gtk(|| {
        let (win, _dir) = empty_window();
        win.add_task("only one");
        let id = id_of(&win, "only one");
        win.set_done(&id, true);
        pump();
        let labels: Vec<String> = descendants(win.imp().task_box.upcast_ref())
            .into_iter()
            .filter_map(|w| w.downcast::<gtk::Label>().ok())
            .map(|l| l.label().to_string())
            .collect();
        assert!(labels.iter().any(|l| l.starts_with("All done")), "{labels:?}");
        assert!(win
            .lookup_action("archive-done")
            .and_downcast::<gio::SimpleAction>()
            .unwrap()
            .is_enabled());
    });
}
#[test]
fn archive_completed_moves_tasks_and_archive_view_lists_them() {
    on_gtk(|| {
        let (win, _dir) = demo_window();
        let a = id_of(&win, "Write release notes for 0.1");
        let b = id_of(&win, "Read two chapters");
        win.set_done(&a, true);
        win.set_done(&b, true);
        win.archive_done();
        pump();
        let (has_a, has_b, archived_len) = win.engine().with_store(|s| {
            (
                s.state.task.entities.contains_key(&a),
                s.state.task.entities.contains_key(&b),
                s.state.rest["archiveYoung"]["task"]["ids"].as_array().unwrap().len(),
            )
        });
        assert!(!has_a && !has_b);
        assert_eq!(archived_len, 2);
        win.go_to(View::Archive);
        let rows = row_ids(&win);
        assert!(rows.contains(&a) && rows.contains(&b));
        win.undo_last();
        pump();
        assert!(
            win.engine().with_store(|s| s.state.task.entities.contains_key(&a)),
            "restore brings it back"
        );
        assert!(!win.engine().with_store(|s| s.state.task.entities[&a].is_done));
    });
}
#[test]
fn archive_view_pages_in_batches() {
    on_gtk(|| {
        let (win, _dir) = empty_window();
        let mut tasks = vec![];
        for i in 0..230 {
            let mut t = Task::new(&format!("old {i}"), INBOX_PROJECT_ID);
            t.is_done = true;
            t.done_on = Some(now_ms() - i);
            tasks.push(t);
        }
        win.dispatch(Action::MoveToArchive {
            tasks,
            sub_tasks: vec![],
        });
        win.go_to(View::Archive);
        let shown = row_ids(&win).len();
        assert!(shown < 230 && shown >= 100, "first page only: {shown}");
        let more = descendants(win.imp().task_box.upcast_ref())
            .into_iter()
            .filter_map(|w| w.downcast::<gtk::Button>().ok())
            .find(|b| b.label().is_some_and(|l| l.starts_with("Show More")))
            .expect("Show More button");
        more.emit_clicked();
        pump();
        assert_eq!(row_ids(&win).len(), 230);
        win.refresh();
        assert_eq!(
            row_ids(&win).len(),
            230,
            "refreshing must retain the expanded archive page"
        );
    });
}
#[test]
fn selection_mode_bulk_done_today_and_delete_with_undo() {
    on_gtk(|| {
        let (win, _dir) = demo_window();
        assert!(
            !shown(&*win.imp().select_bar),
            "inactive bulk controls do not reserve layout width"
        );
        let a = id_of(&win, "Plan weekend hike");
        let (home, b) = win.engine().with_store(|s| {
            let home = s.state.task.entities[&a].project_id.clone();
            let b = s
                .state
                .task
                .iter()
                .find(|t| t.project_id == home && t.due_day.as_deref() > Some(today_str().as_str()))
                .map(|t| t.id.clone())
                .expect("an upcoming Home task");
            (home, b)
        });
        // Bulk actions apply to selected rows of the current view.
        win.go_to(View::project(&home));
        win.set_selecting(true);
        assert!(
            shown(&*win.imp().select_bar),
            "selection controls remain visible while active"
        );
        win.toggle_selected(&a);
        win.toggle_selected(&b);
        assert_eq!(win.imp().selected.borrow().len(), 2);
        assert!(win.imp().content_page.title().starts_with('2'));
        win.bulk_today();
        pump();
        assert!(win
            .engine()
            .with_store(|s| s.state.today_ids().contains(&a) && s.state.today_ids().contains(&b)));
        assert!(!win.imp().selecting.get(), "bulk actions leave selection mode");
        assert!(
            !shown(&*win.imp().select_bar),
            "completed bulk action releases layout width"
        );
        win.set_selecting(true);
        win.toggle_selected(&a);
        win.bulk_done();
        pump();
        assert!(win.engine().with_store(|s| s.state.task.entities[&a].is_done));
        win.set_selecting(true);
        win.toggle_selected(&b);
        win.bulk_delete();
        pump();
        assert!(!win.engine().with_store(|s| s.state.task.entities.contains_key(&b)));
        win.undo_last();
        pump();
        assert!(
            win.engine().with_store(|s| s.state.task.entities.contains_key(&b)),
            "bulk delete is undoable"
        );
        win.set_selecting(true);
        assert!(shown(&*win.imp().select_bar));
        win.set_selecting(false);
        assert!(
            !shown(&*win.imp().select_bar),
            "explicit cancellation hides bulk controls"
        );
        win.set_selecting(true);
        win.toggle_selected(&a);
        win.go_to(View::Upcoming);
        assert!(!win.imp().selecting.get());
        assert!(win.imp().selected.borrow().is_empty());
        assert!(!shown(&*win.imp().select_bar), "route change hides bulk controls");
    });
}

#[test]
fn selection_mode_bulk_actions_fit_the_compact_large_text_window() {
    on_gtk(|| {
        reset_typography_settings();
        let (win, _dir) = empty_window();
        win.set_default_size(360, 560);
        settings().set_int("typography-content-scale", 250).unwrap();
        settings().set_int("typography-interface-scale", 250).unwrap();
        win.present();
        pump_ms(300);
        assert!(win.imp().split_view.is_collapsed());
        let inbox = View::project(INBOX_PROJECT_ID);
        win.go_to(inbox);
        win.add_task("Select this fixture");
        pump_ms(300);
        win.set_selecting(true);
        win.toggle_selected(&id_of(&win, "Select this fixture"));
        pump_ms(300);

        let actions = descendants(win.imp().select_bar.upcast_ref())
            .into_iter()
            .filter_map(|widget| widget.downcast::<gtk::Button>().ok())
            .filter(|button| button.action_name().is_some())
            .collect::<Vec<_>>();
        let width = win.width();
        let height = win.height();
        let minimum = win.imp().split_view.measure(gtk::Orientation::Horizontal, -1).0;
        let mapped = win.imp().select_bar.is_mapped();
        let laid_out = win.imp().select_bar.width() > 0;
        let controls_mapped = actions.iter().all(gtk::prelude::WidgetExt::is_mapped);
        let allocations = actions
            .iter()
            .map(|button| {
                (
                    button.action_name().expect("bulk action"),
                    button.compute_bounds(&win).expect("bulk action bounds"),
                )
            })
            .collect::<Vec<_>>();
        reset_typography_settings();
        win.close();

        assert_eq!(actions.len(), 6);
        assert!(mapped, "bulk selection must mount the action bar");
        assert!(controls_mapped, "bulk selection must show all six actions");
        assert!(width <= 360, "bulk selection widened the 360 pt window to {width}");
        assert!(
            minimum <= width,
            "selection layout requires {minimum} px inside {width} px"
        );
        if !laid_out && std::env::var("GDK_BACKEND").as_deref() == Ok("broadway") {
            // Broadway can defer a second frame without a connected browser.
            // Its size request above still detects a clipped compact layout.
            return;
        }
        for (name, bounds) in &allocations {
            assert!(
                bounds.width() > 0.0
                    && bounds.height() > 0.0
                    && bounds.x() >= 0.0
                    && bounds.x() + bounds.width() <= width as f32
                    && bounds.y() >= 0.0
                    && bounds.y() + bounds.height() <= height as f32,
                "{name} must remain reachable: {bounds:?} in {width}x{height}"
            );
        }
        for (index, (name, bounds)) in allocations.iter().enumerate() {
            for (other, next) in &allocations[index + 1..] {
                assert!(
                    !bounds
                        .intersection(next)
                        .is_some_and(|area| area.width() > 0.0 && area.height() > 0.0),
                    "{name} overlaps {other}: {bounds:?}, {next:?}"
                );
            }
        }
    });
}
#[test]
fn day_moves_tomorrow_next_week_tonight_and_plan_today() {
    on_gtk(|| {
        let (win, _dir) = demo_window();
        let id = id_of(&win, "Write release notes for 0.1");
        let due = |w: &MomentumWindow| w.engine().with_store(|s| s.state.task.entities[&id].due_day.clone());
        let original_day = due(&win);
        win.move_to_tomorrow(&[id.clone()]);
        pump();
        assert_eq!(due(&win).as_deref(), Some(day_str(today_n() + 1).as_str()));
        assert!(!row_ids(&win).contains(&id), "no longer in Today");
        win.undo_last();
        pump();
        assert_eq!(due(&win), original_day, "undo restores the day before Tomorrow");
        // On Sunday, Tomorrow and Next Week both mean Monday. Test each real move
        // independently so a no-op cannot accidentally undo the preceding move.
        win.move_to_next_week(&[id.clone()]);
        pump();
        let monday = day_number(&due(&win).unwrap()).unwrap();
        assert_eq!(weekday(monday), 1);
        assert!(monday > today_n() && monday <= today_n() + 7);
        win.undo_last();
        pump();
        assert_eq!(due(&win), original_day, "undo restores the day before Next Week");
        win.move_to_tomorrow(&[id.clone()]);
        pump();
        win.dispatch(Action::PlanForToday {
            task_ids: vec![id.clone()],
            today: today_str(),
        });
        assert!(row_ids(&win).contains(&id));
        win.toggle_tonight(&[id.clone()]);
        pump();
        let evening = win
            .engine()
            .with_store(|s| s.state.tag.iter().find(|g| g.title == "Evening").unwrap().id.clone());
        assert!(win
            .engine()
            .with_store(|s| s.state.task.entities[&id].tag_ids.contains(&evening)));
        win.go_to(View::Tonight);
        assert!(row_ids(&win).contains(&id));
        win.toggle_tonight(&[id.clone()]);
        pump();
        assert!(!win
            .engine()
            .with_store(|s| s.state.task.entities[&id].tag_ids.contains(&evening)));
    });
}
#[test]
fn drop_targets_move_between_projects_tags_and_today() {
    on_gtk(|| {
        let (win, _dir) = demo_window();
        let id = id_of(&win, "Plan weekend hike");
        let (home, work, urgent) = win.engine().with_store(|s| {
            let home = s.state.project.iter().find(|p| p.title == "Home").unwrap().id.clone();
            let work = s
                .state
                .project
                .iter()
                .find(|p| p.title == "Momentum")
                .unwrap()
                .id
                .clone();
            let urgent = s.state.tag.iter().find(|g| g.title == "urgent").unwrap().id.clone();
            (home, work, urgent)
        });
        assert!(win.drop_task(&id, &View::project(&work)));
        assert!(!win.drop_task(&id, &View::project(&work)), "already there");
        win.engine().with_store(|s| {
            assert_eq!(s.state.task.entities[&id].project_id, work);
            assert!(!s.state.project.entities[&home].task_ids.contains(&id));
            assert!(s.state.project.entities[&work].task_ids.contains(&id));
        });
        assert!(win.drop_task(&id, &View::tag(&urgent)));
        assert!(win
            .engine()
            .with_store(|s| s.state.tag.entities[&urgent].task_ids.contains(&id)));
        assert!(win.drop_task(&id, &View::Today));
        assert!(win.engine().with_store(|s| s.state.today_ids().contains(&id)));
        assert!(win.drop_task(&id, &View::Tonight));
        let evening = win
            .engine()
            .with_store(|s| s.state.tag.iter().find(|g| g.title == "Evening").unwrap().id.clone());
        assert!(win
            .engine()
            .with_store(|s| s.state.task.entities[&id].tag_ids.contains(&evening)));
    });
}
#[test]
fn manual_reorder_and_nudge_change_the_stored_order() {
    on_gtk(|| {
        let (win, _dir) = empty_window();
        reset_settings();
        for t in ["one", "two", "three"] {
            win.add_task(t);
        }
        let (a, b, c) = (id_of(&win, "one"), id_of(&win, "two"), id_of(&win, "three"));
        assert_eq!(row_ids(&win), vec![a.clone(), b.clone(), c.clone()]);
        assert!(win.reorder(&c, &a));
        pump();
        assert_eq!(row_ids(&win), vec![c.clone(), a.clone(), b.clone()]);
        assert!(!win.reorder(&c, &c), "dropping on itself is a no-op");
        win.undo_last();
        pump();
        assert_eq!(
            row_ids(&win),
            vec![a.clone(), b.clone(), c.clone()],
            "a drag reorder is undoable"
        );
        settings().set_string("task-sort", "title").unwrap();
        assert!(!win.reorder(&c, &a), "manual order only");
        reset_settings();
    });
}
#[test]
fn sorting_by_title_estimate_and_direction() {
    on_gtk(|| {
        let (win, _dir) = demo_window();
        let s = settings();
        reset_settings();
        s.set_string("task-sort", "title").unwrap();
        pump();
        // The plain Today section: due today, open, in neither the Morning nor the Tonight slot.
        let (evening, morning) = win.engine().with_store(|s| {
            let find = |name: &str| s.state.tag.iter().find(|g| g.title == name).unwrap().id.clone();
            (find("Evening"), find("Morning"))
        });
        let section = |w: &MomentumWindow| -> Vec<Task> {
            let ids = row_ids(w);
            w.engine().with_store(|s| {
                ids.iter()
                    .filter_map(|i| s.state.task.entities.get(i))
                    .filter(|t| {
                        t.plan_day().as_deref() == Some(today_str().as_str())
                            && !t.is_done
                            && !t.tag_ids.contains(&evening)
                            && !t.tag_ids.contains(&morning)
                    })
                    .cloned()
                    .collect()
            })
        };
        let titles: Vec<String> = section(&win).iter().map(|t| t.title.to_lowercase()).collect();
        let mut sorted = titles.clone();
        sorted.sort();
        assert!(titles.len() >= 3 && titles == sorted, "{titles:?}");
        s.set_string("sort-direction", "descending").unwrap();
        pump();
        let titles: Vec<String> = section(&win).iter().map(|t| t.title.to_lowercase()).collect();
        let mut desc = titles.clone();
        desc.sort_by(|a, b| b.cmp(a));
        assert_eq!(titles, desc);
        s.set_string("task-sort", "estimate").unwrap();
        s.set_string("sort-direction", "ascending").unwrap();
        pump();
        let ests: Vec<f64> = section(&win).iter().map(|t| t.time_estimate).collect();
        assert!(ests.windows(2).all(|w| w[0] <= w[1]), "{ests:?}");
        reset_settings();
    });
}

#[test]
fn coming_up_groups_by_day_and_honours_the_range() {
    on_gtk(|| {
        let (win, _dir) = demo_window();
        reset_settings();
        let far = {
            let mut t = Task::new("far away", INBOX_PROJECT_ID);
            t.due_day = Some(day_str(today_n() + 20));
            t
        };
        let far_id = far.id.clone();
        win.dispatch(Action::AddTask {
            task: far,
            bottom: true,
        });
        let group_by = win
            .lookup_action("group-by")
            .and_downcast::<gio::SimpleAction>()
            .unwrap();
        assert!(group_by.is_enabled(), "Today offers Group By");
        win.go_to(View::Upcoming);
        let rows = row_ids(&win);
        assert!(!rows.is_empty() && !rows.contains(&far_id), "7-day window");
        let h = headings(&win);
        assert_eq!(h.first().map(String::as_str), Some("Tomorrow"), "{h:?}");
        assert!(!group_by.is_enabled(), "Coming Up is always grouped by day");
        settings().set_string("group-by", "project").unwrap();
        pump();
        assert_eq!(headings(&win), h, "the grouping preference does not touch Coming Up");
        assert!(win
            .engine()
            .listing(View::Upcoming, 100)
            .sections
            .iter()
            .all(|s| matches!(s.kind, SectionKind::Day { .. }) && s.group.is_none()));
        settings().set_string("upcoming-range", "30").unwrap();
        pump();
        assert!(row_ids(&win).contains(&far_id));
        win.go_to(View::Today);
        assert!(group_by.is_enabled(), "leaving Coming Up re-enables Group By");
        reset_settings();
    });
}

#[test]
fn upcoming_recurring_previews_offer_schedule_editing_without_task_controls() {
    on_gtk(|| {
        let (win, _dir) = empty_window();
        let mut configuration = RepeatCfg::for_task(&Task::new("Future repeat", INBOX_PROJECT_ID));
        configuration.id = "native-preview".into();
        configuration.repeat_cycle = "DAILY".into();
        configuration.start_date = Some(day_str(today_n() + 1));
        win.engine()
            .with_store_mut(|store| store.state.task_repeat_cfg.insert("native-preview", configuration));
        let before = win
            .engine()
            .with_store(|store| serde_json::to_value(&store.state).unwrap());
        win.go_to(View::Upcoming);
        let previews = win
            .engine()
            .listing(View::Upcoming, 100)
            .sections
            .into_iter()
            .flat_map(|section| section.rows)
            .filter_map(|row| match row {
                Row::Task { row } if row.occurrence.is_some() => Some(row),
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(previews.len(), 7);
        let widgets = descendants(win.imp().task_box.upcast_ref());
        let first = widgets
            .iter()
            .find(|widget| widget.widget_name() == previews[0].id)
            .unwrap();
        let controls = descendants(first);
        assert!(!first.downcast_ref::<adw::ActionRow>().unwrap().is_activatable());
        assert!(!controls.iter().any(|widget| widget.is::<gtk::CheckButton>()));
        let edit = controls
            .iter()
            .filter_map(|widget| widget.downcast_ref::<gtk::Button>())
            .find(|button| button.tooltip_text().as_deref() == Some("Edit repeat schedule"))
            .expect("named schedule action");
        assert_eq!(edit.icon_name().as_deref(), Some("document-edit-symbolic"));
        assert!(gtk::test_accessible_has_property(edit, gtk::AccessibleProperty::Label));
        // GTK's varargs test helper is not wrapped by gtk-rs. It returns an owned
        // mismatch string, or null when the native accessible value matches.
        let expected = std::ffi::CString::new("Edit repeat schedule").unwrap();
        let mismatch: Option<glib::GString> = unsafe {
            use glib::translate::{from_glib_full, IntoGlib, ToGlibPtr};
            from_glib_full(gtk::ffi::gtk_test_accessible_check_property(
                edit.upcast_ref::<gtk::Accessible>().to_glib_none().0,
                gtk::AccessibleProperty::Label.into_glib(),
                expected.as_ptr(),
            ))
        };
        assert!(mismatch.is_none(), "schedule action accessible label: {mismatch:?}");
        win.select_all();
        assert!(
            win.imp().selected.borrow().is_empty(),
            "previews cannot enter a bulk task command"
        );
        assert_eq!(
            win.engine()
                .with_store(|store| serde_json::to_value(&store.state).unwrap()),
            before
        );
    });
}

#[test]
fn upcoming_preview_and_task_share_title_and_metadata_columns() {
    on_gtk(|| {
        reset_settings();
        reset_typography_settings();
        let (win, _dir) = empty_window();
        let tomorrow = day_str(today_n() + 1);
        let ordinary_title = "An ordinary task";
        let preview_title = "A recurring preview";
        win.add_task_with_notes(ordinary_title, None, Some(&tomorrow));
        let mut configuration = RepeatCfg::for_task(&Task::new(preview_title, INBOX_PROJECT_ID));
        configuration.id = "geometry-preview".into();
        configuration.repeat_cycle = "DAILY".into();
        configuration.start_date = Some(tomorrow);
        win.engine()
            .with_store_mut(|store| store.state.task_repeat_cfg.insert("geometry-preview", configuration));
        win.go_to(View::Upcoming);
        win.present();

        let columns = |title: &str, compact: bool| {
            let row = descendants(win.imp().task_box.upcast_ref())
                .into_iter()
                .filter_map(|widget| widget.downcast::<adw::ActionRow>().ok())
                .find(|row| row.title() == title && row.is_mapped())
                .expect("mapped upcoming row");
            assert_eq!(row.has_css_class("compact-row"), compact);
            let label_start = |class: &str| {
                let label = descendants(row.upcast_ref())
                    .into_iter()
                    .find(|label| label.is::<gtk::Label>() && label.has_css_class(class))
                    .expect("native title or subtitle label");
                label.compute_bounds(&row).expect("allocated label").x()
            };
            (label_start("title"), label_start("subtitle"))
        };
        for density in ["regular", "compact"] {
            settings().set_string("row-density", density).unwrap();
            pump_ms(250);
            let ordinary = columns(ordinary_title, density == "compact");
            let preview = columns(preview_title, density == "compact");
            assert!(
                (ordinary.0 - preview.0).abs() <= 1.0,
                "{density}: title {ordinary:?} vs {preview:?}"
            );
            assert!(
                (ordinary.1 - preview.1).abs() <= 1.0,
                "{density}: metadata {ordinary:?} vs {preview:?}"
            );
        }
        settings().reset("row-density");
        win.close();
    });
}

#[test]
fn upcoming_recurring_preview_stays_readable_and_reachable_at_250_percent() {
    on_gtk(|| {
        reset_settings();
        reset_typography_settings();
        settings().set_int("typography-content-scale", 250).unwrap();
        settings().set_int("typography-interface-scale", 250).unwrap();
        let (win, directory) = empty_window();
        win.set_default_size(450, 720);
        win.add_css_class("solid-csd");
        let title = "Future repeat with a longer descriptive title";
        let mut configuration = RepeatCfg::for_task(&Task::new(title, INBOX_PROJECT_ID));
        configuration.id = "large-text-preview".into();
        configuration.repeat_cycle = "DAILY".into();
        configuration.start_date = Some(day_str(today_n() + 1));
        win.engine().with_store_mut(|store| {
            store.state.task_repeat_cfg.insert("large-text-preview", configuration);
            store.save().unwrap();
        });
        let before = win
            .engine()
            .with_store(|store| serde_json::to_value(&store.state).unwrap());
        let files = ["state.json", "pending.json", "meta.json"];
        let bytes: Vec<_> = files
            .iter()
            .map(|file| std::fs::read(directory.join(file)).unwrap())
            .collect();
        win.go_to(View::Upcoming);
        win.present();
        pump_ms(500);
        let preview = win
            .engine()
            .listing(View::Upcoming, 100)
            .sections
            .into_iter()
            .flat_map(|section| section.rows)
            .find_map(|row| match row {
                Row::Task { row } if row.occurrence.is_some() => Some(row),
                _ => None,
            })
            .expect("future recurring preview");
        let row = descendants(win.imp().task_box.upcast_ref())
            .into_iter()
            .find(|widget| widget.widget_name() == preview.id)
            .expect("rendered preview row");
        let list = row.ancestor(gtk::ListBox::static_type()).expect("preview list");
        let width = win.width() as f32;
        let height = win.height() as f32;
        assert!((400.0..=450.0).contains(&width), "compact native width: {width}");
        for widget in [&list, &row] {
            let bounds = widget.compute_bounds(&win).expect("mapped preview bounds");
            assert!(
                bounds.x() >= 0.0 && bounds.x() + bounds.width() <= width,
                "{} must fit compact viewport: {bounds:?}, window {width}x{height}",
                widget.type_().name()
            );
        }
        let controls = descendants(&row);
        let edit = controls
            .iter()
            .filter_map(|widget| widget.downcast_ref::<gtk::Button>())
            .next()
            .expect("schedule action");
        let bounds = edit.compute_bounds(&win).expect("mapped action bounds");
        assert!(
            bounds.x() >= 0.0
                && bounds.y() >= 0.0
                && bounds.x() + bounds.width() <= width
                && bounds.y() + bounds.height() <= height,
            "first schedule action must be reachable in compact viewport: {bounds:?}, window {width}x{height}"
        );
        let labels: Vec<_> = controls
            .iter()
            .filter_map(|widget| widget.downcast_ref::<gtk::Label>())
            .collect();
        let title_label = labels
            .iter()
            .find(|label| label.text() == title)
            .expect("visible long title");
        let callout = labels
            .iter()
            .find(|label| label.text().contains("Recurring preview"))
            .expect("visible preview callout");
        for label in [title_label, callout] {
            let bounds = label.compute_bounds(&win).expect("mapped preview label bounds");
            assert!(
                bounds.x() >= 0.0
                    && bounds.y() >= 0.0
                    && bounds.x() + bounds.width() <= width
                    && bounds.y() + bounds.height() <= height,
                "preview text must stay readable on screen: {bounds:?}"
            );
            assert!(
                !label.layout().is_ellipsized(),
                "preview title and identity must not be truncated"
            );
            assert!(
                label.layout().pixel_size().1 <= label.height(),
                "complete wrapped preview text fits its label"
            );
        }
        assert!(!row.downcast_ref::<adw::ActionRow>().unwrap().is_activatable());
        assert!(!controls.iter().any(|widget| widget.is::<gtk::CheckButton>()));
        assert!(edit.grab_focus(), "schedule action is keyboard reachable");
        edit.emit_clicked();
        pump();
        let dialog = descendants(win.upcast_ref())
            .into_iter()
            .filter_map(|widget| widget.downcast::<adw::Dialog>().ok())
            .find(|dialog| dialog.title() == "Repeat")
            .expect("actual schedule editor opens");
        dialog.close();
        pump_ms(250);
        assert_eq!(
            win.engine()
                .with_store(|store| serde_json::to_value(&store.state).unwrap()),
            before,
            "projection and editor cancellation preserve tasks and recurrence cursor"
        );
        for (file, before) in files.iter().zip(bytes) {
            assert_eq!(
                std::fs::read(directory.join(file)).unwrap(),
                before,
                "projection and editor cancellation preserve {file} bytes"
            );
        }
        win.close();
        pump();
        reset_settings();
        reset_typography_settings();
    });
}

#[test]
fn overdue_rows_show_a_warning_and_explicit_label_without_changing_grouping() {
    on_gtk(|| {
        let (win, _dir) = demo_window();
        let overdue = id_of(&win, "Renew library books");
        win.engine().with_store_mut(|store| {
            let task = store.state.task.entities.get_mut(&overdue).unwrap();
            task.due_day = Some(day_str(today_n() - 1));
            task.due_with_time = None;
        });
        win.refresh();
        let groups = headings(&win);
        let widgets = descendants(win.imp().task_box.upcast_ref());
        let row = widgets.iter().find(|widget| widget.widget_name() == overdue).unwrap();
        let row = row.downcast_ref::<adw::ActionRow>().unwrap();
        let subtitle = row.subtitle().unwrap_or_default();
        assert!(subtitle.contains("Overdue"));
        assert!(subtitle.contains("Yesterday"));
        assert!(descendants(row.upcast_ref()).iter().any(|widget| widget
            .downcast_ref::<gtk::Image>()
            .is_some_and(|image| image.icon_name().as_deref() == Some("dialog-warning-symbolic"))));
        assert_eq!(headings(&win), groups);
    });
}
#[test]
fn search_finds_tasks_notes_projects_and_tags_after_the_debounce() {
    on_gtk(|| {
        let (win, _dir) = demo_window();
        win.add_task_with_notes("Quiet title", Some("Earlier detail\nneedle in the notes"), None);
        let noted = id_of(&win, "Quiet title");
        win.go_to(View::Search);
        win.set_search_query("orca");
        pump_ms(700); // GtkSearchEntry's own delay plus the 120 ms debounce
        assert!(row_ids(&win).contains(&id_of(&win, "Test with Orca and high contrast")));
        win.set_search_query("needle");
        pump_ms(700);
        assert!(row_ids(&win).contains(&noted), "notes are searched");
        let row = descendants(win.imp().task_box.upcast_ref())
            .into_iter()
            .find(|widget| widget.widget_name() == noted)
            .unwrap()
            .downcast::<adw::ActionRow>()
            .unwrap();
        let subtitle = row.subtitle().unwrap_or_default();
        assert!(subtitle.starts_with("Notes match: ") && subtitle.contains("needle in the notes"));
        win.set_search_query("gnome");
        pump_ms(700);
        let all: Vec<String> = win.imp().rows.borrow().clone();
        assert!(
            all.iter().any(|r| r.starts_with("tag:")),
            "tag results are listed: {all:?}"
        );
        win.set_search_query("zzz-nothing");
        pump_ms(700);
        assert!(row_ids(&win).is_empty());
    });
}

#[test]
fn exact_task_reveal_uses_its_project_focuses_the_stable_id_and_opens_the_editor() {
    on_gtk(|| {
        let (win, _dir) = demo_window();
        let id = id_of(&win, "Plan weekend hike");
        let project_id = win.engine().task_detail(id.clone()).expect("current task").project_id;

        assert!(win.reveal_and_open_task(&id));
        pump();

        assert_eq!(*win.imp().view.borrow(), View::project(&project_id));
        assert!(row_ids(&win).contains(&id));
        assert!(descendants(win.imp().task_box.upcast_ref())
            .into_iter()
            .any(|widget| widget.widget_name() == id && widget.state_flags().contains(gtk::StateFlags::SELECTED)));
        let dialog = win.visible_dialog().expect("task editor dialog");
        assert_eq!(dialog.title().as_str(), "Task", "the task editor is presented");
    });
}

#[test]
fn exact_task_reveal_falls_back_to_title_search_but_focuses_the_stable_id() {
    on_gtk(|| {
        let (win, _dir) = demo_window();
        let id = id_of(&win, "Plan weekend hike");
        let (project_id, title) = win.engine().with_store(|store| {
            let task = &store.state.task.entities[&id];
            (task.project_id.clone(), task.title.clone())
        });
        win.engine().with_store_mut(|store| {
            store.state.project.entities.remove(&project_id);
            store.state.project.ids.retain(|candidate| candidate != &project_id);
        });

        assert!(win.reveal_and_open_task(&id));
        pump();

        assert_eq!(*win.imp().view.borrow(), View::Search);
        assert_eq!(win.imp().filter.borrow().as_str(), title);
        assert!(row_ids(&win).contains(&id));
        assert!(descendants(win.imp().task_box.upcast_ref())
            .into_iter()
            .any(|widget| widget.widget_name() == id && widget.state_flags().contains(gtk::StateFlags::SELECTED)));
    });
}

#[test]
fn open_task_action_and_uri_are_parameterized_and_invalid_requests_are_non_mutating() {
    on_gtk(|| {
        let app = app();
        let win = app.main_window();
        let id = win.engine().with_store(|store| store.state.task.ids[0].clone());
        let before = win
            .engine()
            .with_store(|store| serde_json::to_vec(&store.state).unwrap());
        let action = app.lookup_action("open-task").expect("app.open-task action");
        assert_eq!(
            action.parameter_type().as_deref(),
            Some(String::static_variant_type().as_ref())
        );

        app.activate_action("open-task", Some(&id.to_variant()));
        pump();
        assert!(win.visible_dialog().is_some(), "the action opens the task editor");

        let uri = format!("momentum://open-task?id={}", glib::Uri::escape_string(&id, None, false));
        app.open(&[gio::File::for_uri(&uri)], "");
        app.activate_action("open-task", Some(&"missing-task".to_variant()));
        app.open(&[gio::File::for_uri("momentum://open-task")], "");
        app.open(&[gio::File::for_uri("momentum://open-task?id=%ZZ")], "");
        pump();

        let after = win
            .engine()
            .with_store(|store| serde_json::to_vec(&store.state).unwrap());
        assert_eq!(after, before);
    });
}

#[test]
fn invalid_open_task_requests_cover_archived_deleted_and_stale_ids_without_mutation() {
    on_gtk(|| {
        let (win, _dir) = empty_window();
        let mut archived = Task::new("Archived target", INBOX_PROJECT_ID);
        archived.id = "archived-target-id".into();
        let mut deleted = Task::new("Deleted target", INBOX_PROJECT_ID);
        deleted.id = "deleted-target-id".into();
        win.dispatch(Action::AddTask {
            task: archived.clone(),
            bottom: true,
        });
        win.dispatch(Action::AddTask {
            task: deleted.clone(),
            bottom: true,
        });
        win.dispatch(Action::MoveToArchive {
            tasks: vec![archived],
            sub_tasks: vec![],
        });
        win.dispatch(Action::DeleteTask {
            task: deleted,
            sub_tasks: vec![],
        });
        let before = win
            .engine()
            .with_store(|store| serde_json::to_vec(&store.state).unwrap());

        for id in ["archived-target-id", "deleted-target-id", "stale-target-id"] {
            assert!(!win.reveal_and_open_task(id));
        }

        let after = win
            .engine()
            .with_store(|store| serde_json::to_vec(&store.state).unwrap());
        assert_eq!(after, before);
        assert!(win.visible_dialog().is_none());
    });
}

#[test]
fn retired_and_unrelated_uri_schemes_do_not_create_or_complete_tasks() {
    on_gtk(|| {
        let app = app();
        let win = app.main_window();
        let retired = ["super", "productivity"].join("");
        let before = win.engine().with_store(|store| store.state.task.ids.clone());
        for scheme in [&retired, "https"] {
            app.open(
                &[gio::File::for_uri(&format!("{scheme}://add?title=Retired+capture"))],
                "",
            );
            pump();
            assert_eq!(win.engine().with_store(|store| store.state.task.ids.clone()), before);
        }
        app.open(&[gio::File::for_uri("momentum://add?title=Owned+URI+capture")], "");
        pump();
        app.open(
            &[gio::File::for_uri(&format!(
                "{retired}://complete-task?title=Owned+URI+capture"
            ))],
            "",
        );
        pump();
        assert!(win.engine().with_store(|store| store
            .state
            .task
            .iter()
            .any(|task| task.title == "Owned URI capture" && !task.is_done)));
    });
}

#[test]
fn open_task_uri_decodes_opaque_ids_once_and_preserves_add_uri_forms() {
    on_gtk(|| {
        let app = app();
        let win = app.main_window();
        for (id, encoded) in [("a&b", "a%26b"), ("a+b", "a%2Bb"), ("a%2Fb", "a%252Fb")] {
            let mut task = Task::new(&format!("Opaque {id}"), INBOX_PROJECT_ID);
            task.id = id.into();
            win.dispatch(Action::AddTask { task, bottom: true });
            app.open(&[gio::File::for_uri(&format!("momentum://open-task?id={encoded}"))], "");
            pump();
            assert!(
                row_ids(&win).contains(&id.to_string()),
                "URI failed to reveal opaque id {id:?}"
            );
            assert!(win.visible_dialog().is_some(), "URI failed to open opaque id {id:?}");
            win.visible_dialog().expect("opaque-id task editor").close();
            pump();
        }

        app.open(
            &[gio::File::for_uri(
                "momentum://add?title=URI+created&notes=Some%20notes&tags=one%2Ctwo",
            )],
            "",
        );
        pump();
        let created = win
            .engine()
            .with_store(|store| {
                store
                    .state
                    .task
                    .iter()
                    .find(|task| task.title == "URI created")
                    .cloned()
            })
            .expect("existing add URI form still creates a task");
        assert_eq!(created.notes.as_deref(), Some("Some notes"));
        assert_eq!(created.tag_ids.len(), 2);
    });
}

#[test]
fn missing_project_fallback_reveals_exact_id_beyond_the_normal_search_cap() {
    on_gtk(|| {
        let (win, _dir) = empty_window();
        let missing_project = "missing-project";
        let target_id = "duplicate-64";
        win.engine().with_store_mut(|store| {
            for index in 0..65 {
                let mut task = Task::new("Same duplicate title", missing_project);
                task.id = format!("duplicate-{index:02}");
                store.dispatch(Action::AddTask { task, bottom: true });
            }
        });

        assert!(win.reveal_and_open_task(target_id));
        pump();

        assert_eq!(*win.imp().view.borrow(), View::Search);
        assert!(row_ids(&win).contains(&target_id.to_string()));
        assert!(descendants(win.imp().task_box.upcast_ref()).into_iter().any(|widget| {
            widget.widget_name() == target_id && widget.state_flags().contains(gtk::StateFlags::SELECTED)
        }));
        assert_eq!(
            win.visible_dialog().expect("exact capped task editor").title().as_str(),
            "Task"
        );
    });
}
/// Every label in a menu model, walking sections and submenus, in display order.
fn menu_labels(menu: &gio::Menu) -> Vec<String> {
    fn walk(m: &gio::MenuModel, out: &mut Vec<String>) {
        for i in 0..m.n_items() {
            if let Some(l) = m
                .item_attribute_value(i, "label", None)
                .and_then(|v| v.str().map(String::from))
            {
                out.push(l);
            }
            for link in ["section", "submenu"] {
                if let Some(sub) = m.item_link(i, link) {
                    walk(&sub, out);
                }
            }
        }
    }
    let mut out = vec![];
    walk(menu.upcast_ref(), &mut out);
    out
}

/// The labels directly inside the "Move To" submenu of a task menu.
fn move_to_labels(menu: &gio::Menu) -> Vec<String> {
    fn find(m: &gio::MenuModel) -> Option<gio::MenuModel> {
        for i in 0..m.n_items() {
            let label = m
                .item_attribute_value(i, "label", None)
                .and_then(|v| v.str().map(String::from));
            if label.as_deref() == Some("Move To") {
                return m.item_link(i, "submenu");
            }
            if let Some(sub) = m.item_link(i, "section") {
                if let Some(found) = find(&sub) {
                    return Some(found);
                }
            }
        }
        None
    }
    let mut out = vec![];
    if let Some(sub) = find(menu.upcast_ref()) {
        for i in 0..sub.n_items() {
            if let Some(section) = sub.item_link(i, "section") {
                for j in 0..section.n_items() {
                    if let Some(l) = section.item_attribute_value(j, "label", None) {
                        out.push(l.str().unwrap_or_default().to_string());
                    }
                }
            }
        }
    }
    out
}

#[test]
fn context_menu_offers_the_right_moves_for_a_task() {
    on_gtk(|| {
        let (win, _dir) = demo_window();
        let today_task = id_of(&win, "Write release notes for 0.1");
        let later = id_of(&win, "Plan weekend hike");
        let labels = menu_labels;
        let l = labels(&win.context_menu_model(&MenuKind::Task, &today_task));
        assert!(l.iter().any(|x| x.contains("Remove from Today")), "{l:?}");
        assert!(l.iter().any(|x| x.contains("Tonight")) && l.iter().any(|x| x.contains("Tomorrow")));
        assert!(l.iter().any(|x| x.contains("Next Week")) && l.iter().any(|x| x.contains("Delete")));
        // Every "Move to" destination sits inside one submenu, in this order; the
        // top level keeps Open, Done, Plan for Today, Repeat and Delete.
        let today_n = day_number(&today_str()).unwrap_or(0);
        let in_two = fmt_day(&momentum_core::text::day_label(&day_str(today_n + 2)));
        let in_three = fmt_day(&momentum_core::text::day_label(&day_str(today_n + 3)));
        assert!(
            in_two.chars().all(|c| !c.is_ascii_digit()),
            "a weekday name, not a date: {in_two}"
        );
        let submenu = move_to_labels(&win.context_menu_model(&MenuKind::Task, &today_task));
        assert_eq!(
            submenu,
            [
                "Morning",
                "Tonight",
                "Tomorrow",
                in_two.as_str(),
                in_three.as_str(),
                "Next Week",
                "Project…"
            ]
        );
        // The weekday item moves the task to that day; one undo brings it back.
        ActionGroupExt::activate_action(&win, "ctx-in-2-days", Some(&today_task.to_variant()));
        pump();
        assert_eq!(
            win.engine()
                .with_store(|s| s.state.task.entities[&today_task].plan_day()),
            Some(day_str(today_n + 2))
        );
        win.engine().undo();
        win.refresh();
        assert!(
            !l.iter().any(|x| x.starts_with("Move to ")),
            "no flat Move to items: {l:?}"
        );
        let top: Vec<&String> = l.iter().filter(|x| !submenu.contains(x)).collect();
        assert_eq!(
            top.len(),
            6,
            "Open, Done, Plan for Today, Move To, Repeat, Delete: {top:?}"
        );
        let l2 = labels(&win.context_menu_model(&MenuKind::Task, &later));
        assert!(l2.iter().any(|x| x.contains("Plan for Today")), "{l2:?}");
        let inbox = INBOX_PROJECT_ID.to_string();
        let home = win
            .engine()
            .with_store(|s| s.state.project.iter().find(|p| p.title == "Home").unwrap().id.clone());
        let p_inbox = labels(&win.context_menu_model(&MenuKind::Project, &inbox));
        let p_home = labels(&win.context_menu_model(&MenuKind::Project, &home));
        assert!(
            !p_inbox.iter().any(|x| x.contains("Delete")),
            "Inbox cannot be deleted: {p_inbox:?}"
        );
        assert!(p_home.iter().any(|x| x.contains("Delete")));
    });
}
#[test]
fn context_menu_acts_on_the_selection_and_hides_project_for_subtasks() {
    on_gtk(|| {
        let (win, _dir) = demo_window();
        reset_settings();
        let a = id_of(&win, "Write release notes for 0.1");
        let b = id_of(&win, "Test with Orca and high contrast");
        win.engine().add_subtask(a.clone(), "Check the changelog".into());
        win.refresh();
        pump();
        let child = id_of(&win, "Check the changelog");
        assert!(
            !move_to_labels(&win.context_menu_model(&MenuKind::Task, &child)).contains(&"Project…".to_string()),
            "subtasks move with their parent"
        );
        // Right-clicking a selected row acts on the whole selection: two rows done at once.
        win.set_selecting(true);
        win.toggle_selected(&a);
        win.toggle_selected(&b);
        ActionGroupExt::activate_action(&win, "ctx-done", Some(&a.to_variant()));
        pump();
        assert!(win
            .engine()
            .with_store(|s| s.state.task.entities[&a].is_done && s.state.task.entities[&b].is_done));
        assert!(!win.imp().selecting.get(), "a selection change ends selection mode");
        win.engine().undo();
        win.refresh();
        // An unselected row is acted on alone even while selecting.
        win.set_selecting(true);
        win.toggle_selected(&a);
        ActionGroupExt::activate_action(&win, "ctx-done", Some(&b.to_variant()));
        pump();
        assert!(win
            .engine()
            .with_store(|s| !s.state.task.entities[&a].is_done && s.state.task.entities[&b].is_done));
        win.set_selecting(false);
        reset_settings();
    });
}

#[test]
fn compact_layout_marks_every_task_row_and_reverts() {
    on_gtk(|| {
        let (win, _dir) = demo_window();
        reset_settings();
        let rows = |win: &MomentumWindow| -> Vec<bool> {
            descendants(win.imp().task_box.upcast_ref())
                .into_iter()
                .filter_map(|w| w.downcast::<adw::ActionRow>().ok())
                .map(|r| r.has_css_class("compact-row"))
                .collect()
        };
        assert!(!win.compact_rows());
        assert!(!rows(&win).is_empty() && rows(&win).iter().all(|c| !c));
        // The same settings-backed action the View Options radio items target.
        win.lookup_action("row-density")
            .unwrap()
            .change_state(&"compact".to_variant());
        pump();
        assert!(win.compact_rows());
        assert!(rows(&win).iter().all(|c| *c), "every task row is compact");
        settings().set_string("row-density", "regular").unwrap();
        pump();
        assert!(rows(&win).iter().all(|c| !c));
        reset_settings();
    });
}

#[test]
fn automatic_sync_pauses_while_hidden_unless_background_sync_is_on() {
    on_gtk(|| {
        let (win, _dir) = demo_window();
        reset_settings();
        assert!(!win.is_visible(), "test windows are never presented");
        assert!(
            win.automatic_sync_allowed(),
            "the default keeps syncing in the background"
        );
        settings().set_boolean("background-sync", false).unwrap();
        pump();
        assert!(!win.automatic_sync_allowed(), "hidden with background sync off: paused");
        win.set_visible(true);
        pump();
        assert!(win.automatic_sync_allowed(), "the window is back");
        settings().set_boolean("auto-sync", false).unwrap();
        assert!(!win.automatic_sync_allowed(), "automatic sync itself is off");
        settings().set_boolean("auto-sync", true).unwrap();
        win.set_visible(false);
        pump();
        assert!(!win.automatic_sync_allowed());
        settings().set_boolean("background-sync", true).unwrap();
        pump();
        assert!(win.automatic_sync_allowed());
        // The preference row is bound to the key.
        let prefs = crate::prefs::MomentumPrefs::default();
        assert!(prefs.imp().background_sync_row.is_active());
        prefs.imp().background_sync_row.set_active(false);
        assert!(!settings().boolean("background-sync"));
        reset_settings();
    });
}

#[test]
fn task_form_builds_a_task_with_time_reminder_estimate_and_tags() {
    on_gtk(|| {
        let (win, _dir) = demo_window();
        let form = crate::task_form::TaskForm::new(&win, None, INBOX_PROJECT_ID, Some(today_str()));
        form.title.set_text("Dentist follow-up");
        form.estimate.set_text("45m");
        form.time.set_text("14:30");
        form.reminder.set_selected(4); // 15 minutes before
        form.new_tags.set_text("health, urgent");
        let draft = form.into_draft();
        assert_eq!(draft.title, "Dentist follow-up");
        assert_eq!(draft.estimate_ms, 2_700_000.0);
        assert_eq!(draft.time, Some(momentum_core::ClockTime { hour: 14, minute: 30 }));
        assert_eq!(draft.reminder_minutes_before, Some(15));
        assert_eq!(draft.new_tags, vec!["health".to_string(), "urgent".to_string()]);
        let out = win.engine().create_task(draft, View::Today);
        assert!(out.changed);
        let id = win.engine().last_added_id().unwrap();
        let (due_day, due_with_time, remind_at, tag_names) = win.engine().with_store(|s| {
            let t = &s.state.task.entities[&id];
            let names: Vec<String> = t
                .tag_ids
                .iter()
                .map(|i| s.state.tag.entities[i].title.clone())
                .collect();
            (t.due_day.clone(), t.due_with_time, t.remind_at, names)
        });
        assert!(due_day.is_none(), "a time replaces the plain day");
        assert_eq!(due_with_time, local_ms(&today_str(), 14, 30));
        assert_eq!(remind_at, due_with_time.map(|d| d - 15 * 60_000));
        assert_eq!(
            tag_names,
            vec!["health", "urgent"],
            "existing tag reused, new one created"
        );

        form.time.set_text("25:99");
        assert!(form.time.has_css_class("error"));
        assert!(form.time_value().is_none() && form.reminder_minutes_before().is_none());
        form.time.set_text("");
        assert!(!form.time.has_css_class("error"));
        let plain = form.into_draft();
        assert_eq!(plain.due_day.as_deref(), Some(today_str().as_str()));
    });
}

#[test]
fn task_project_picker_displays_the_selected_model_item_and_saves_its_identity() {
    on_gtk(|| {
        let (win, _dir) = empty_window();
        let engine = win.engine();
        let first = engine.add_project("Matching names".into()).unwrap();
        let selected = engine.add_project("Matching names".into()).unwrap();
        engine.update_project(first, "Matching names".into(), Some("#ff4f00".into()));
        engine.update_project(selected.clone(), "Matching names".into(), Some("#28a745".into()));
        let expected_color = win.color_class("#28a745").unwrap();
        let form = crate::task_form::TaskForm::new(&win, None, INBOX_PROJECT_ID, None);
        let picker = descendants(form.page.upcast_ref())
            .into_iter()
            .filter_map(|widget| widget.downcast::<adw::ComboRow>().ok())
            .find(|row| row.title() == "Project")
            .unwrap();
        let index = engine
            .projects()
            .iter()
            .position(|project| project.id == selected)
            .unwrap();
        let dialog = win.dialog("Project fixture", &form, &adw::HeaderBar::new());
        win.present();
        dialog.present(Some(&win));
        pump_ms(1_000);
        picker.set_selected(index as u32);
        pump_ms(1_000);
        let displayed = descendants(picker.upcast_ref());
        assert!(
            displayed.iter().any(|widget| {
                widget
                    .downcast_ref::<gtk::Label>()
                    .is_some_and(|label| label.is_mapped() && label.label() == "Matching names")
            }),
            "the selected project's name must be visible instead of Inbox"
        );
        assert!(
            displayed.iter().any(|widget| {
                widget.downcast_ref::<gtk::Image>().is_some_and(|image| {
                    image.is_mapped()
                        && image.icon_name().as_deref() == Some("folder-symbolic")
                        && image.has_css_class(&expected_color)
                })
            }),
            "duplicate project titles must retain the selected project's color and identity"
        );
        form.title.set_text("Chosen project task");
        let result = engine.create_task_with_id(form.into_draft(), View::Today);
        let task = engine.task_detail(result.id.unwrap()).unwrap();
        assert_eq!(task.project_id, selected);
        dialog.close();
        win.close();
    });
}

#[test]
fn task_editor_puts_each_saved_link_before_the_title_field() {
    on_gtk(|| {
        let (win, _dir) = empty_window();
        let title = "Read https://example.org/title";
        win.add_task_with_notes(
            title,
            Some("https://example.org/notes?one=1&two=2 https://example.org/other"),
            None,
        );
        let id = id_of(&win, title);
        win.present();
        win.open_task(&id);
        pump();
        let dialog = win.visible_dialog().expect("task editor");
        let widgets = descendants(dialog.upcast_ref());
        let title_index = widgets
            .iter()
            .position(|widget| {
                widget
                    .downcast_ref::<adw::EntryRow>()
                    .is_some_and(|row| row.title() == "Title")
            })
            .expect("title field");
        let links: Vec<_> = widgets
            .iter()
            .enumerate()
            .filter_map(|(index, widget)| widget.downcast_ref::<gtk::LinkButton>().map(|button| (index, button)))
            .collect();
        assert_eq!(
            links
                .iter()
                .map(|(_, button)| button.uri().to_string())
                .collect::<Vec<_>>(),
            [
                "https://example.org/title",
                "https://example.org/notes?one=1&two=2",
                "https://example.org/other",
            ]
        );
        assert!(
            links.iter().all(|(index, _)| *index < title_index),
            "saved links should precede the title"
        );
        // The dialog presentation needs a frame from the display. Draining
        // only pending sources can stop before the display maps its children.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
        while links.iter().any(|(_, button)| !button.is_mapped()) && std::time::Instant::now() < deadline {
            pump_ms(10);
        }
        assert!(
            links.iter().all(|(_, button)| button.is_mapped()),
            "all saved links should map after the dialog is presented"
        );
        win.close();
    });
}

#[test]
fn copying_notes_shows_feedback_inside_the_open_editor_and_copies_complete_text() {
    on_gtk(|| {
        let (win, _dir) = empty_window();
        let form = crate::task_form::TaskForm::new(&win, None, INBOX_PROJECT_ID, None);
        let widgets = descendants(form.page.upcast_ref());
        let notes = widgets
            .iter()
            .find_map(|widget| widget.downcast_ref::<gtk::TextView>())
            .unwrap();
        let text = "Complete notes 📝\nSecond line — Grüße";
        notes.buffer().set_text(text);
        let copy = widgets
            .iter()
            .filter_map(|widget| widget.downcast_ref::<gtk::Button>())
            .find(|button| button.tooltip_text().as_deref() == Some("Copy Notes"))
            .unwrap();
        let dialog = win.dialog("Copy fixture", &form, &adw::HeaderBar::new());
        win.present();
        dialog.present(Some(&win));
        pump_ms(1_000);
        copy.emit_clicked();
        pump_ms(1_000);
        let copied = glib::MainContext::default()
            .block_on(copy.clipboard().read_text_future())
            .unwrap();
        assert_eq!(copied.as_deref(), Some(text));
        assert!(
            descendants(dialog.upcast_ref()).iter().any(|widget| {
                widget
                    .downcast_ref::<gtk::Label>()
                    .is_some_and(|label| label.is_mapped() && label.label() == "Notes copied")
            }),
            "copy success must be visible inside the active editor"
        );
        dialog.close();
        win.close();
    });
}

#[test]
fn preferences_on_a_short_desktop_window_have_a_useful_independent_height() {
    on_gtk(|| {
        for (requested_width, solid_decorations) in [(600, false), (600, true), (480, false), (480, true)] {
            let (win, _dir) = empty_window();
            win.set_default_size(requested_width, 400);
            // Solid native decorations consume five pixels on each side. GNOME
            // SDK Broadway uses them, so a 600×400 request has 590×390 content.
            if solid_decorations {
                win.add_css_class("solid-csd");
            }
            win.present();
            pump_ms(1_000);
            let parent_size = (win.width(), win.height());
            assert!(
                (requested_width - 20..=requested_width).contains(&parent_size.0),
                "parent width: {parent_size:?}"
            );
            assert!((380..=400).contains(&parent_size.1), "parent height: {parent_size:?}");
            let prefs = crate::prefs::MomentumPrefs::default();
            prefs.present(Some(&win));
            pump_ms(1_000);
            assert!(
                prefs.height() >= 600,
                "Preferences need usable desktop height, got {} with parent {parent_size:?} (solid decorations: {solid_decorations})",
                prefs.height()
            );
            assert!(
                prefs.width() >= 600,
                "Preferences need usable desktop width, got {}",
                prefs.width()
            );
            let window = prefs
                .root()
                .and_downcast::<gtk::Window>()
                .expect("native preferences window");
            assert_ne!(window, win.clone().upcast::<gtk::Window>());
            assert_eq!(window.transient_for(), Some(win.clone().upcast()));
            assert!(window.is_modal());
            assert!(window.is_resizable());
            assert_eq!(
                (win.width(), win.height()),
                parent_size,
                "opening Preferences preserves the parent allocation"
            );
            prefs.close();
            pump_ms(300);
            assert_eq!(
                (win.width(), win.height()),
                parent_size,
                "closing Preferences preserves the parent allocation"
            );
            win.close();
        }
    });
}

#[test]
fn preferences_keep_compact_windows_embedded_and_scrollable() {
    on_gtk(|| {
        for solid_decorations in [false, true] {
            let (win, _dir) = empty_window();
            win.set_default_size(450, 400);
            if solid_decorations {
                win.add_css_class("solid-csd");
            }
            win.present();
            pump_ms(1_000);
            let parent_size = (win.width(), win.height());
            let prefs = crate::prefs::MomentumPrefs::default();
            prefs.set_visible_page_name("appearance");
            prefs.present(Some(&win));
            pump_ms(1_000);
            assert!(prefs.is_mapped());
            assert_eq!(prefs.root(), win.root(), "compact Preferences stay in the task window");
            assert!(prefs.width() <= parent_size.0);
            assert!(prefs.height() <= parent_size.1);
            let scroll = prefs
                .imp()
                .reset_typography_row
                .ancestor(gtk::ScrolledWindow::static_type())
                .and_downcast::<gtk::ScrolledWindow>()
                .expect("Preferences controls remain in their native scroller");
            let adjustment = scroll.vadjustment();
            assert!(
                adjustment.upper() > adjustment.page_size(),
                "compact settings can scroll"
            );
            prefs.close();
            pump_ms(300);
            assert_eq!((win.width(), win.height()), parent_size);
            win.close();
        }
    });
}

#[test]
fn preferences_use_the_available_space_inside_a_large_desktop_window() {
    on_gtk(|| {
        let (win, _dir) = empty_window();
        win.set_default_size(960, 800);
        win.present();
        pump_ms(1_000);
        let prefs = crate::prefs::MomentumPrefs::default();
        prefs.present(Some(&win));
        pump_ms(1_000);
        assert_eq!(prefs.root(), win.root(), "large task windows host Preferences");
        assert!(prefs.width() >= 600);
        assert!(prefs.height() >= 600);
        prefs.close();
        win.close();
    });
}

#[test]
fn editing_an_existing_task_prefills_the_form() {
    on_gtk(|| {
        let (win, _dir) = demo_window();
        let id = id_of(&win, "Dentist appointment");
        let detail = win.engine().task_detail(id).unwrap();
        let form = crate::task_form::TaskForm::new(&win, Some(&detail), INBOX_PROJECT_ID, None);
        assert_eq!(form.title_text(), "Dentist appointment");
        assert_eq!(form.time.text(), "15:30");
        assert_eq!(form.reminder.selected(), 5, "30 minutes before");
        assert_eq!(form.estimate_ms(), 3_600_000.0);
        assert_eq!(form.due_day().as_deref(), Some(today_str().as_str()));
    });
}
#[test]
fn saving_a_repeat_configuration_does_not_invent_a_start_date() {
    on_gtk(|| {
        let (win, _dir) = empty_window();
        let mut cfg = RepeatCfg::for_task(&Task::new("Unanchored repeat", INBOX_PROJECT_ID));
        cfg.id = "unanchored-repeat".into();
        cfg.start_date = None;
        cfg.is_paused = true;
        win.engine().with_store_mut(|store| {
            store.state.task_repeat_cfg.insert(&cfg.id, cfg.clone());
            store.save().unwrap();
        });
        win.present();
        crate::repeat_dialog::open_configuration(&win, &cfg.id);
        pump_ms(300);
        let dialog = win.visible_dialog().expect("repeat editor");
        descendants(dialog.upcast_ref())
            .into_iter()
            .filter_map(|widget| widget.downcast::<gtk::Button>().ok())
            .find(|button| button.label().as_deref() == Some("Save"))
            .expect("Save schedule")
            .emit_clicked();
        pump_ms(300);
        win.engine()
            .with_store(|store| assert_eq!(store.state.task_repeat_cfg.entities[&cfg.id].start_date, None));
        assert!(!dialog.is_mapped(), "Save closes the native repeat editor");
        win.close();
    });
}

#[test]
fn repeat_instances_are_spawned_once_per_day() {
    on_gtk(|| {
        let (win, _dir) = demo_window();
        let today = today_str();
        let (newest, before) = win.engine().with_store(|s| {
            let cfg = s.state.task_repeat_cfg.entities["demo-weekly"].clone();
            (cfg.newest_due_day(&today), s.state.task.ids.len())
        });
        win.spawn_repeats();
        win.spawn_repeats();
        win.engine().with_store(|s| match &newest {
            Some(day) => {
                let t = &s.state.task.entities[&format!("rpt_demo-weekly_{day}")];
                assert_eq!(t.due_day.as_deref(), Some(day.as_str()));
                assert_eq!(t.repeat_cfg_id.as_deref(), Some("demo-weekly"));
                assert_eq!(s.state.task.ids.len(), before + 1, "never twice");
                assert_eq!(
                    s.state.task_repeat_cfg.entities["demo-weekly"]
                        .last_task_creation_day
                        .as_deref(),
                    Some(day.as_str())
                );
            }
            None => assert_eq!(s.state.task.ids.len(), before),
        });
    });
}
#[test]
fn repeat_catch_up_creates_the_missed_instance_dated_that_day() {
    on_gtk(|| {
        let (win, _dir) = empty_window();
        let missed = day_str(today_n() - 2);
        let mut cfg = RepeatCfg::for_task(&Task::new("Standup", INBOX_PROJECT_ID));
        cfg.id = "daily".into();
        cfg.repeat_cycle = "DAILY".into();
        cfg.start_date = Some(day_str(today_n() - 30));
        cfg.last_task_creation_day = Some(day_str(today_n() - 3));
        win.engine()
            .with_store_mut(|s| s.state.task_repeat_cfg.insert("daily", cfg));
        win.spawn_repeats();
        assert!(
            win.engine().with_store(|s| s
                .state
                .task
                .entities
                .contains_key(&format!("rpt_daily_{}", today_str()))),
            "daily: newest day is today"
        );
        let mut weekly = RepeatCfg::for_task(&Task::new("Weekly", INBOX_PROJECT_ID));
        weekly.id = "weekly".into();
        weekly.start_date = Some(day_str(today_n() - 60));
        weekly.last_task_creation_day = Some(day_str(today_n() - 9));
        let wd = weekday(today_n() - 2);
        weekly.monday = wd == 1;
        weekly.tuesday = wd == 2;
        weekly.wednesday = wd == 3;
        weekly.thursday = wd == 4;
        weekly.friday = wd == 5;
        weekly.saturday = wd == 6;
        weekly.sunday = wd == 0;
        win.engine()
            .with_store_mut(|s| s.state.task_repeat_cfg.insert("weekly", weekly));
        win.spawn_repeats();
        win.refresh(); // as the day-change timer and startup do after spawning
        let id = format!("rpt_weekly_{missed}");
        let (due_day, overdue) = win.engine().with_store(|s| {
            (
                s.state.task.entities[&id].due_day.clone(),
                s.state.overdue_ids().contains(&id),
            )
        });
        assert_eq!(due_day.as_deref(), Some(missed.as_str()));
        assert!(overdue);
        assert_eq!(headings(&win)[0], "Today");
        assert!(row_ids(&win).contains(&id));
    });
}
#[test]
fn undo_stack_reverses_several_changes_in_order() {
    on_gtk(|| {
        let (win, _dir) = empty_window();
        win.add_task("a");
        let a = id_of(&win, "a");
        win.set_done(&a, true);
        win.delete_task(&a);
        pump();
        assert!(!win.engine().with_store(|s| s.state.task.entities.contains_key(&a)));
        win.undo_last();
        pump();
        assert!(win.engine().with_store(|s| s.state.task.entities[&a].is_done));
        win.undo_last();
        pump();
        assert!(!win.engine().with_store(|s| s.state.task.entities[&a].is_done));
        win.undo_last(); // nothing left to undo: no panic, no change
        pump();
        assert!(win.engine().with_store(|s| s.state.task.entities.contains_key(&a)));
    });
}
#[test]
fn duplicate_copies_everything_but_identity() {
    on_gtk(|| {
        let (win, _dir) = demo_window();
        let id = id_of(&win, "Dentist appointment");
        win.duplicate_task(&id);
        pump();
        win.engine().with_store(|s| {
            let copies: Vec<&Task> = s
                .state
                .task
                .iter()
                .filter(|t| t.title.starts_with("Dentist appointment"))
                .collect();
            assert_eq!(copies.len(), 2);
            let copy = copies.iter().find(|t| t.id != id).unwrap();
            assert_eq!(copy.time_estimate, s.state.task.entities[&id].time_estimate);
            assert_eq!(copy.tag_ids, s.state.task.entities[&id].tag_ids);
            assert!(!copy.is_done);
        });
    });
}
#[test]
fn views_cycle_through_the_sidebar_and_titles_follow() {
    on_gtk(|| {
        let (win, _dir) = demo_window();
        let n = win.imp().views.borrow().iter().filter(|v| v.is_some()).count();
        assert!(n >= 5 + 3 + 3, "built-ins, projects, tags: {n}");
        let mut seen = vec![];
        for _ in 0..n {
            seen.push(win.imp().view.borrow().clone());
            gtk::prelude::WidgetExt::activate_action(&win, "win.next-view", None).unwrap();
        }
        assert_eq!(*win.imp().view.borrow(), View::Today, "wraps around");
        assert!(seen.contains(&View::Upcoming) && seen.contains(&View::Archive));
        win.go_to(View::Upcoming);
        assert_eq!(win.imp().content_page.title(), "Coming Up");
        gtk::prelude::WidgetExt::activate_action(&win, "win.prev-view", None).unwrap();
        assert_eq!(*win.imp().view.borrow(), View::Tonight);
        win.go_to(View::Today);
        assert_eq!(win.imp().content_page.title(), "Today");
    });
}
#[test]
fn empty_states_name_the_configured_modifier() {
    on_gtk(|| {
        let (win, _dir) = empty_window();
        reset_settings();
        let (_, _, desc) = win.empty_state();
        assert!(desc.contains("Ctrl+N"), "{desc}");
        assert!(shown(&*win.imp().empty) && !shown(&*win.imp().task_box));
        settings().set_string("modifier-key", "super").unwrap();
        let (_, _, desc) = win.empty_state();
        assert!(desc.contains("Super+N"), "{desc}");
        reset_settings();
    });
}
#[test]
fn modifier_setting_rewrites_accelerators_and_the_shortcuts_overlay() {
    on_gtk(|| {
        let (win, _dir) = demo_window();
        reset_settings();
        let app = app();
        assert_eq!(app.accels_for_action("win.archive-done"), vec!["<Control>e"]);
        settings().set_string("modifier-key", "super").unwrap();
        pump();
        assert_eq!(app.accels_for_action("win.archive-done"), vec!["<Super>e"]);
        assert_eq!(app.accels_for_action("win.toggle-sidebar"), vec!["F9"]);
        win.apply_modifier();
        #[allow(deprecated)]
        let accels: Vec<String> = descendants(win.help_overlay().expect("help overlay").upcast_ref())
            .into_iter()
            .filter_map(|w| w.downcast::<gtk::ShortcutsShortcut>().ok())
            .filter_map(|s| s.accelerator().map(|a| a.to_string()))
            .collect();
        assert!(accels.iter().any(|a| a == "<Super>e"), "{accels:?}");
        assert!(
            accels.iter().any(|a| a == "<Control><Alt>t"),
            "portal shortcuts stay Ctrl+Alt"
        );
        assert!(
            !accels
                .iter()
                .any(|a| a.starts_with("<Control>") && !a.contains("<Alt>")),
            "{accels:?}"
        );
        reset_settings();
        pump();
        assert_eq!(app.accels_for_action("win.archive-done"), vec!["<Control>e"]);
    });
}
#[test]
fn completion_sound_preferences_bind_choices_preview_and_fallback_without_playing_on_selection() {
    use crate::sound::{take_play_requests, CompletionSoundChoice};
    on_gtk(|| {
        reset_settings();
        take_play_requests();
        let s = settings();
        let prefs = crate::prefs::MomentumPrefs::default();
        let imp = prefs.imp();
        assert_eq!(
            imp.completion_sound_choice_row.selected(),
            CompletionSoundChoice::default().index()
        );
        assert_eq!(imp.completion_sound_choice_row.model().unwrap().n_items(), 20);
        assert!(imp.completion_sound_choice_row.is_sensitive());
        assert!(imp.completion_sound_preview_row.is_sensitive());
        assert!(gtk::test_accessible_has_property(
            imp.completion_sound_choice_row.upcast_ref::<gtk::Widget>(),
            gtk::AccessibleProperty::Label
        ));
        assert!(gtk::test_accessible_has_property(
            imp.completion_sound_preview_row.upcast_ref::<gtk::Widget>(),
            gtk::AccessibleProperty::Description
        ));
        imp.completion_sound_preview_row.emit_by_name::<()>("activated", &[]);
        assert_eq!(
            take_play_requests(),
            vec![CompletionSoundChoice::default()],
            "explicit preview works while automatic feedback is off"
        );
        imp.completion_sound_row.set_active(true);
        assert!(imp.completion_sound_choice_row.is_sensitive());
        assert!(imp.completion_sound_preview_row.is_sensitive());
        for choice in CompletionSoundChoice::ALL {
            imp.completion_sound_choice_row.set_selected(choice.index());
            assert_eq!(s.string("completion-sound-choice"), choice.slug());
            assert!(take_play_requests().is_empty(), "selection changes never preview");
            imp.completion_sound_preview_row.emit_by_name::<()>("activated", &[]);
            assert_eq!(take_play_requests(), vec![choice]);
        }
        imp.completion_sound_row.set_active(false);
        assert_eq!(s.string("completion-sound-choice"), "quiet-cheer");
        assert_eq!(
            crate::prefs::MomentumPrefs::default()
                .imp()
                .completion_sound_choice_row
                .selected(),
            19
        );
        s.set_string("completion-sound-choice", "future-sound").unwrap();
        pump();
        assert_eq!(imp.completion_sound_choice_row.selected(), 20);
        assert_eq!(
            s.string("completion-sound-choice"),
            "future-sound",
            "fallback must not rewrite an external value"
        );
        assert_eq!(
            crate::prefs::MomentumPrefs::default()
                .imp()
                .completion_sound_choice_row
                .selected(),
            20
        );
        assert_eq!(
            s.string("completion-sound-choice"),
            "future-sound",
            "opening preferences must not rewrite a future value"
        );
        assert!(take_play_requests().is_empty());
        s.set_string("completion-sound-choice", "wood-pop").unwrap();
        pump();
        assert_eq!(imp.completion_sound_choice_row.selected(), 0);
        assert!(take_play_requests().is_empty());
        reset_settings();
    });
}

#[test]
fn completion_sound_uses_current_choice_once_for_single_and_bulk_and_silences_undo_reopen() {
    use crate::sound::{take_play_requests, CompletionSoundChoice};
    on_gtk(|| {
        reset_settings();
        take_play_requests();
        let s = settings();
        let (win, _) = empty_window();
        win.add_task("Single sound test");
        let single = id_of(&win, "Single sound test");
        assert!(take_play_requests().is_empty());
        win.set_done(&single, true);
        assert!(take_play_requests().is_empty(), "off by default");
        win.undo_last();
        s.set_boolean("completion-sound", true).unwrap();
        for auto_archive in [false, true] {
            s.set_boolean("auto-archive", auto_archive).unwrap();
            s.set_string("completion-sound-choice", "harp-snap").unwrap();
            win.set_done(&single, true);
            assert_eq!(take_play_requests(), vec![CompletionSoundChoice::HarpSnap]);
            win.undo_last();
            assert!(take_play_requests().is_empty(), "undo completion is silent");
            if !auto_archive {
                win.set_done(&single, true);
                take_play_requests();
                win.set_done(&single, false);
                assert!(take_play_requests().is_empty(), "reopening is silent");
            }
            win.add_task("Second sound test");
            let second = id_of(&win, "Second sound test");
            s.set_string("completion-sound-choice", "tiny-ta-da").unwrap();
            win.set_selecting(true);
            win.toggle_selected(&single);
            win.toggle_selected(&second);
            win.bulk_done();
            assert_eq!(
                take_play_requests(),
                vec![CompletionSoundChoice::TinyTaDa],
                "bulk plays once using the latest choice"
            );
            win.undo_last();
            assert!(take_play_requests().is_empty(), "bulk undo is silent");
            win.delete_task(&second);
        }
        s.set_string("completion-sound-choice", "future-sound").unwrap();
        win.set_done(&single, true);
        assert_eq!(take_play_requests(), vec![CompletionSoundChoice::LittleLift]);
        assert_eq!(s.string("completion-sound-choice"), "future-sound");
        reset_settings();
    });
}

#[test]
fn preferences_rows_are_bound_to_settings() {
    on_gtk(|| {
        let _win = demo_window();
        reset_settings();
        let prefs = crate::prefs::MomentumPrefs::default();
        let imp = prefs.imp();
        assert!(imp.colorful_row.is_active());
        imp.colorful_row.set_active(false);
        assert!(!settings().boolean("colorful-labels"));
        assert!(!imp.server_row.is_sensitive(), "connection rows follow the sync switch");
        imp.method_row.set_selected(1);
        assert!(crate::prefs::sync_method(&settings()) == "nextcloud" && imp.server_row.is_sensitive());
        imp.method_row.set_selected(0);
        imp.auto_archive_row.set_active(true);
        assert!(settings().boolean("auto-archive"));
        imp.auto_archive_row.set_active(false);
        assert!(
            !imp.completion_sound_row.is_active(),
            "the completion sound is off until asked for"
        );
        imp.completion_sound_row.set_active(true);
        assert!(settings().boolean("completion-sound"));
        imp.completion_sound_row.set_active(false);
        let choices = crate::modifier::choices();
        let super_idx = choices.iter().position(|(k, _)| *k == "super").unwrap();
        imp.modifier_row.set_selected(super_idx as u32);
        assert_eq!(settings().string("modifier-key"), "super");
        reset_settings();
    });
}

#[test]
fn background_status_preference_is_accessible_bound_and_retained_while_disabled() {
    on_gtk(|| {
        reset_settings();
        let prefs = crate::prefs::MomentumPrefs::default();
        let imp = prefs.imp();

        assert_eq!(imp.background_count_row.selected(), 0);
        assert_eq!(imp.background_count_row.model().expect("count choices").n_items(), 4);
        assert!(gtk::test_accessible_has_property(
            imp.background_count_row.upcast_ref::<gtk::Widget>(),
            gtk::AccessibleProperty::Label
        ));
        assert!(gtk::test_accessible_has_property(
            imp.background_count_row.upcast_ref::<gtk::Widget>(),
            gtk::AccessibleProperty::Description
        ));

        imp.background_count_row.set_selected(1);
        assert_eq!(settings().string("background-count-mode"), "today-including-overdue");
        assert!(!imp.background_row.is_active());
        assert_eq!(imp.background_count_row.selected(), 1);
        assert_eq!(settings().string("background-count-mode"), "today-including-overdue");

        imp.background_count_row.set_selected(2);
        assert_eq!(settings().string("background-count-mode"), "off");
        imp.background_count_row.set_selected(3);
        assert_eq!(settings().string("background-count-mode"), "overdue-only");
        settings().set_string("background-count-mode", "due-today").unwrap();
        pump();
        assert_eq!(
            imp.background_count_row.selected(),
            0,
            "an external setting change is reflected by the open preferences dialog"
        );
        reset_settings();
    });
}

#[test]
fn background_status_mode_changes_refresh_the_window_immediately_without_a_portal() {
    on_gtk(|| {
        use crate::background_status::{format_status, BackgroundCountMode};

        reset_settings();
        settings().set_boolean("run-in-background", true).unwrap();
        let (win, _dir) = demo_window();
        pump();
        let due_count = win.engine().task_count(BackgroundCountMode::DueToday.task_count_mode());
        assert_eq!(
            win.imp().background_status.borrow().desired(),
            Some(format_status(BackgroundCountMode::DueToday, due_count).as_str())
        );

        win.add_task("Background refresh task");
        pump();
        assert_eq!(
            win.imp().background_status.borrow().desired(),
            Some(format_status(BackgroundCountMode::DueToday, due_count + 1).as_str()),
            "task-affecting operations request a fresh count"
        );

        settings()
            .set_string("background-count-mode", "today-including-overdue")
            .unwrap();
        pump();
        let today_count = win
            .engine()
            .task_count(BackgroundCountMode::TodayIncludingOverdue.task_count_mode());
        assert_eq!(
            win.imp().background_status.borrow().desired(),
            Some(format_status(BackgroundCountMode::TodayIncludingOverdue, today_count).as_str())
        );

        settings().set_string("background-count-mode", "overdue-only").unwrap();
        pump();
        let overdue_count = win
            .engine()
            .task_count(BackgroundCountMode::OverdueOnly.task_count_mode());
        assert_eq!(
            win.imp().background_status.borrow().desired(),
            Some(format_status(BackgroundCountMode::OverdueOnly, overdue_count).as_str())
        );

        settings().set_string("background-count-mode", "off").unwrap();
        pump();
        assert_eq!(
            win.imp().background_status.borrow().desired(),
            Some("Momentum is running")
        );

        settings().set_boolean("run-in-background", false).unwrap();
        settings().set_string("background-count-mode", "due-today").unwrap();
        pump();
        assert_eq!(
            win.imp().background_status.borrow().desired(),
            Some("Momentum is running"),
            "disabled background mode retains the choice but performs no refresh"
        );
        assert_eq!(settings().string("background-count-mode"), "due-today");
        reset_settings();
    });
}

#[test]
fn bundled_font_selection_preserves_scales_custom_picker_and_reset() {
    on_gtk(|| {
        reset_typography_settings();
        let (win, _) = demo_window();
        let prefs = crate::prefs::MomentumPrefs::default();
        prefs.present(Some(&win));
        pump();
        let imp = prefs.imp();
        let row = &imp.font_choice_row;
        let curated_model = row.model().unwrap();
        assert_eq!(row.selected(), 0);
        assert_eq!(row.model().unwrap().n_items(), 4);
        imp.content_scale_row.set_value(75.0);
        imp.interface_scale_row.set_value(250.0);
        let labels = curated_model.clone().downcast::<gtk::StringList>().unwrap();
        for (index, label, family) in [
            (1, "AH Mono", crate::font_choice::MONO_FAMILY),
            (2, "OpenDyslexic", crate::font_choice::DYSLEXIC_FAMILY),
            (3, "AH Next", crate::font_choice::NEXT_FAMILY),
        ] {
            assert_eq!(labels.string(index).as_deref(), Some(label));
            row.set_selected(index);
            // Selection notification must finish before any model replacement;
            // replacing it synchronously invalidates GTK's active selection.
            assert_eq!(row.model().unwrap(), curated_model);
            pump();
            assert_eq!(row.model().unwrap(), curated_model);
            assert_eq!(settings().string("typography-font"), family);
            assert_eq!(settings().int("typography-content-scale"), 75);
            assert_eq!(settings().int("typography-interface-scale"), 250);
            assert!(
                crate::typography::system_has_font(family),
                "packaged family missing: {family}"
            );
            let resolved = crate::typography::TypographyPreferences::from_persisted(
                family,
                75,
                250,
                crate::typography::system_has_font,
            );
            assert!(resolved.css().contains(&format!("font-family: \"{family}\";")));
            assert!(resolved.css().contains("font-size: 0.3000em;"));
            assert_eq!(imp.font_button.font_desc().unwrap().family().as_deref(), Some(family));
        }
        imp.font_button
            .set_font_desc(&gtk::pango::FontDescription::from_string("Cantarell Bold 18"));
        pump();
        assert_eq!(row.selected(), crate::font_choice::CUSTOM_INDEX);
        assert_eq!(row.model().unwrap().n_items(), 5);
        assert!(settings().string("typography-font").contains("Bold"));
        let custom_model = row.model().unwrap();
        row.set_selected(0);
        assert_eq!(row.model().unwrap(), custom_model);
        pump();
        assert!(settings().string("typography-font").is_empty());
        assert_eq!(row.model().unwrap().n_items(), 4);
        assert_eq!(settings().int("typography-content-scale"), 75);
        // Queued updates resolve the latest persisted choice rather than
        // replaying a stale selection captured by an earlier notification.
        settings()
            .set_string("typography-font", crate::font_choice::MONO_FAMILY)
            .unwrap();
        settings()
            .set_string("typography-font", crate::font_choice::DYSLEXIC_FAMILY)
            .unwrap();
        pump();
        assert_eq!(row.selected(), 2);
        row.set_selected(1);
        imp.reset_typography_row.emit_by_name::<()>("activated", &[]);
        pump();
        assert_eq!(row.selected(), 0);
        assert_eq!(settings().int("typography-content-scale"), 100);
        assert_eq!(settings().int("typography-interface-scale"), 100);
        reset_typography_settings();
    });
}

#[test]
fn about_explains_typography_and_links_to_the_braille_institute() {
    on_gtk(|| {
        let (win, _) = demo_window();
        win.present();
        let prefs = crate::prefs::MomentumPrefs::default();
        prefs.present(Some(&win));
        prefs.set_visible_page_name("about");
        pump();

        let about = prefs.visible_page().expect("About & Help page");
        let widgets = descendants(about.upcast_ref());
        let typography = widgets
            .iter()
            .filter_map(|widget| widget.downcast_ref::<adw::PreferencesGroup>())
            .find(|group| group.title() == "Typography")
            .expect("Typography in About & Help");
        let description = typography.description().expect("Typography description");
        for term in [
            "Atkinson Hyperlegible",
            "AH Mono",
            "fixed-width",
            "AH Next",
            "proportional",
        ] {
            assert!(description.contains(term), "{description}");
        }
        let link = descendants(typography.upcast_ref())
            .into_iter()
            .find_map(|widget| widget.downcast::<gtk::LinkButton>().ok())
            .expect("link to the Braille Institute");
        assert_eq!(link.uri(), "https://www.brailleinstitute.org/freefont/");
        assert!(link.is_focusable());
        assert_eq!(link.accessible_role(), gtk::AccessibleRole::Link);
        let label = link.child().and_downcast::<gtk::Label>().expect("native link label");
        assert_eq!(label.label(), "Free fonts from Braille Institute");
        assert!(label.property::<bool>("wrap"));
        assert!(gtk::test_accessible_has_relation(
            &link,
            gtk::AccessibleRelation::LabelledBy
        ));
        assert!(link.grab_focus());
        let activated = std::rc::Rc::new(std::cell::Cell::new(false));
        link.connect_activate_link({
            let activated = activated.clone();
            move |_| {
                activated.set(true);
                glib::Propagation::Stop
            }
        });
        link.emit_clicked();
        assert!(activated.get(), "native link activation");
        prefs.close();
        win.close();
        pump();
    });
}

#[test]
fn typography_preferences_bind_native_controls_and_reset_in_focus_order() {
    on_gtk(|| {
        reset_settings();
        reset_typography_settings();
        let (win, _) = demo_window();
        let prefs = crate::prefs::MomentumPrefs::default();
        prefs.present(Some(&win));
        pump_ms(300);
        let imp = prefs.imp();

        assert_eq!(imp.content_scale_row.value(), 100.0);
        assert_eq!(imp.interface_scale_row.value(), 100.0);
        let adjustment = imp.content_scale_row.adjustment();
        assert_eq!(
            (adjustment.lower(), adjustment.upper(), adjustment.step_increment()),
            (75.0, 250.0, 5.0)
        );

        imp.content_scale_row.set_value(125.0);
        imp.interface_scale_row.set_value(150.0);
        imp.font_button
            .set_font_desc(&gtk::pango::FontDescription::from_string("Cantarell Bold 19"));
        pump();
        assert_eq!(settings().int("typography-content-scale"), 125);
        assert_eq!(settings().int("typography-interface-scale"), 150);
        let saved_font = settings().string("typography-font");
        assert!(
            saved_font.contains("Cantarell") && saved_font.contains("Bold"),
            "{saved_font}"
        );
        assert!(!gtk::pango::FontDescription::from_string(&saved_font)
            .set_fields()
            .contains(gtk::pango::FontMask::SIZE));

        let focus_is_within = |target: &gtk::Widget| {
            gtk::prelude::RootExt::focus(&win).is_some_and(|focused| focused == *target || focused.is_ancestor(target))
        };
        let font_row = imp
            .font_button
            .ancestor(adw::ActionRow::static_type())
            .and_downcast::<adw::ActionRow>()
            .expect("font action row");
        let focus_targets = [
            imp.font_choice_row.upcast_ref::<gtk::Widget>(),
            font_row.upcast_ref::<gtk::Widget>(),
            imp.content_scale_row.upcast_ref::<gtk::Widget>(),
            imp.interface_scale_row.upcast_ref(),
            imp.reset_typography_row.upcast_ref(),
        ];
        let mut focus_scope = focus_targets[0].parent().expect("font control parent");
        let is_within_scope = |target: &gtk::Widget, scope: &gtk::Widget| {
            let mut current = Some(target.clone());
            while let Some(widget) = current {
                if widget == *scope {
                    return true;
                }
                current = widget.parent();
            }
            false
        };
        while !focus_targets.iter().all(|target| is_within_scope(target, &focus_scope)) {
            focus_scope = focus_scope.parent().expect("shared typography focus scope");
        }
        let focus_list = focus_scope
            .downcast_ref::<gtk::ListBox>()
            .expect("typography rows share a list box");
        gtk::prelude::GtkWindowExt::set_focus(&win, None::<&gtk::Widget>);
        for (target_index, target) in focus_targets.iter().enumerate() {
            let mut reached = false;
            for _ in 0..64 {
                if target_index == 0 {
                    assert!(focus_list.child_focus(gtk::DirectionType::TabForward));
                } else {
                    focus_list.emit_move_cursor(gtk::MovementStep::DisplayLines, 1, false, false);
                }
                pump();
                if focus_is_within(target) {
                    reached = true;
                    break;
                }
            }
            pump();
            assert!(
                reached,
                "forward keyboard traversal did not reach {} in order; got {:?}",
                target.type_().name(),
                gtk::prelude::RootExt::focus(&win).map(|focused| focused.type_().name())
            );
        }
        for widget in [
            imp.font_button.upcast_ref::<gtk::Widget>(),
            imp.content_scale_row.upcast_ref(),
            imp.interface_scale_row.upcast_ref(),
            imp.reset_typography_row.upcast_ref(),
        ] {
            assert!(gtk::test_accessible_has_property(
                widget,
                gtk::AccessibleProperty::Label
            ));
            assert!(gtk::test_accessible_has_property(
                widget,
                gtk::AccessibleProperty::Description
            ));
        }

        imp.reset_typography_row.emit_by_name::<()>("activated", &[]);
        pump();
        assert!(settings().string("typography-font").is_empty());
        assert_eq!(settings().int("typography-content-scale"), 100);
        assert_eq!(settings().int("typography-interface-scale"), 100);
        assert_eq!(imp.content_scale_row.value(), 100.0);
        assert_eq!(imp.interface_scale_row.value(), 100.0);
        settings().set_string("typography-font", "Cantarell Italic").unwrap();
        pump();
        let external_font = imp.font_button.font_desc().expect("external font reaches chooser");
        assert_eq!(external_font.family().as_deref(), Some("Cantarell"));
        assert_eq!(external_font.style(), gtk::pango::Style::Italic);
        reset_settings();
        reset_typography_settings();
    });
}

#[test]
fn a_verified_folder_copy_after_native_cancel_keeps_the_original_connection() {
    on_gtk(|| {
        reset_settings();
        let (win, _dir) = empty_window();
        settings().set_boolean("auto-sync", false).unwrap();
        settings().set_string("sync-method", "nextcloud").unwrap();
        settings()
            .set_string("nextcloud-server", "https://fixture.invalid")
            .unwrap();
        settings().set_string("nextcloud-user", "fixture-user").unwrap();
        settings().set_string("nextcloud-folder", "original-folder").unwrap();
        let source = win.nextcloud_settings();
        let report = momentum_core::NextcloudFolderMigrationReport {
            source_folder: source.folder.clone(),
            target_folder: "momentum".into(),
            copied_files: 1,
            target_files: vec!["sync-data.json".into()],
            verified: true,
        };
        win.present();
        let (progress, cancelled, handler) = win.folder_copy_progress(momentum_core::SyncCancellation::new());
        progress.present(Some(&win));
        pump_ms(300);
        descendants(progress.upcast_ref())
            .into_iter()
            .filter_map(|widget| widget.downcast::<gtk::Button>().ok())
            .find(|button| button.label().as_deref() == Some("Cancel"))
            .expect("native Cancel button")
            .emit_clicked();
        pump();
        assert!(cancelled.get());
        progress.disconnect(handler);
        assert!(!win.apply_folder_copy_report(&source, &report, cancelled.get()));
        assert_eq!(settings().string("nextcloud-folder"), "original-folder");
        assert!(
            win.apply_folder_copy_report(&source, &report, false),
            "an uncancelled retry can switch after verification"
        );
        assert_eq!(settings().string("nextcloud-folder"), "momentum");
        win.close();
        reset_settings();
    });
}

#[test]
fn preferences_settings_sync_is_an_independent_opt_in() {
    on_gtk(|| {
        reset_settings();
        let (win, _) = empty_window();
        let prefs = crate::prefs::MomentumPrefs::default();
        prefs.present(Some(&win));
        pump_ms(300);
        let row = descendants(prefs.upcast_ref())
            .into_iter()
            .filter_map(|widget| widget.downcast::<adw::SwitchRow>().ok())
            .find(|row| row.title() == "Sync app settings")
            .expect("Preferences offer app settings sync");
        assert!(!row.is_active());
        assert!(!win.engine().settings_sync_status().enabled);
        row.set_active(true);
        pump();
        assert!(win.engine().settings_sync_status().enabled);
        assert_eq!(
            crate::prefs::sync_method(&settings()),
            "off",
            "settings consent does not select a provider"
        );
        settings().set_string("task-sort", "title").unwrap();
        pump();
        let document: serde_json::Value =
            serde_json::from_str(&win.engine().portable_settings_json().unwrap()).unwrap();
        assert_eq!(document["values"]["sort"], "title");
        row.set_active(false);
        pump();
        assert!(!win.engine().settings_sync_status().enabled);
        assert_eq!(settings().string("task-sort"), "title");
        prefs.close();
        reset_settings();
    });
}

#[test]
fn a_local_native_setting_does_not_overwrite_an_unseen_synced_setting() {
    on_gtk(|| {
        reset_settings();
        let (win, _) = empty_window();
        win.engine()
            .stage_portable_settings(r#"{"version":1,"values":{"sort":"title"}}"#.into())
            .unwrap();
        assert_eq!(settings().string("task-sort"), "manual");
        settings().set_boolean("colorful-labels", false).unwrap();
        pump();
        assert_eq!(win.engine().preferences().sort, momentum_core::SortKey::Title);
        assert_eq!(settings().string("task-sort"), "title");
        assert!(!settings().boolean("colorful-labels"));
        reset_settings();
    });
}

#[test]
fn failed_initial_portable_seed_retries_all_values_on_edit_and_consent() {
    on_gtk(|| {
        // Each regression has one isolated store. Other fixture windows share the
        // process-wide native backend and must not react to this store's rollback.
        for window in app().windows() {
            window.destroy();
        }
        for recovery in ["edit", "consent", "export", "retry", "import"] {
            reset_settings();
            settings().set_string("row-density", "compact").unwrap();
            settings().set_string("task-sort", "title").unwrap();
            let directory = tempfile::tempdir().unwrap();
            let blocked = directory.path().join("portable-settings.json.tmp");
            std::fs::create_dir(&blocked).unwrap();
            set_test_data_dir(Some(directory.path().to_path_buf()));
            let win = MomentumWindow::new(&app());
            pump();
            win.refresh_app_settings();
            assert_eq!(settings().string("row-density"), "compact");
            assert_eq!(settings().string("task-sort"), "title");
            assert!(win.imp().portable_revision.get().is_none());
            win.present();
            pump();
            let prefs = crate::prefs::MomentumPrefs::default();
            prefs.present(Some(&win));
            pump_ms(300);
            let widgets = descendants(prefs.upcast_ref());
            let consent = widgets
                .iter()
                .filter_map(|widget| widget.clone().downcast::<adw::SwitchRow>().ok())
                .find(|row| row.title() == "Sync app settings")
                .unwrap();
            let status = widgets
                .iter()
                .filter_map(|widget| widget.clone().downcast::<adw::ActionRow>().ok())
                .find(|row| row.title() == "App settings sync")
                .unwrap();
            let retry = widgets
                .iter()
                .filter_map(|widget| widget.clone().downcast::<adw::ButtonRow>().ok())
                .find(|row| row.title() == "Retry app settings sync")
                .unwrap();
            assert!(
                status.is_visible() && retry.is_visible(),
                "{recovery}: status={}, retry={}, error={:?}, pending={}",
                status.is_visible(),
                retry.is_visible(),
                win.app_settings_error(),
                win.can_retry_app_settings()
            );
            assert!(status.subtitle().unwrap().contains("not a regular file"));
            let export = directory.path().join("settings-export.json");
            assert!(win
                .export_app_settings_to(export.to_string_lossy().into_owned())
                .is_err());
            assert!(!export.exists());
            consent.set_active(true);
            pump();
            assert!(!win.engine().settings_sync_status().enabled);
            assert!(!consent.is_active());
            win.refresh_app_settings();
            assert!(win.app_settings_error().is_some());
            std::fs::remove_dir(&blocked).unwrap();
            match recovery {
                "edit" => {
                    settings().set_boolean("colorful-labels", false).unwrap();
                    pump();
                }
                "consent" => {
                    consent.set_active(true);
                    pump();
                    assert!(win.engine().settings_sync_status().enabled);
                }
                "export" => {
                    win.export_app_settings_to(export.to_string_lossy().into_owned())
                        .unwrap();
                    assert!(export.exists());
                }
                "import" => {
                    std::fs::write(&export, r#"{"version":1,"values":{"sort":"due"}}"#).unwrap();
                    win.import_app_settings_from(export.to_string_lossy().into_owned())
                        .unwrap();
                }
                _ => {
                    retry.emit_by_name::<()>("activated", &[]);
                    pump();
                }
            }
            let document: serde_json::Value =
                serde_json::from_str(&win.engine().portable_settings_json().unwrap()).unwrap();
            assert_eq!(document["values"].as_object().unwrap().len(), 9, "{recovery}");
            assert_eq!(document["values"]["rowDensity"], "compact");
            assert_eq!(
                document["values"]["sort"],
                if recovery == "import" { "due" } else { "title" }
            );
            assert!(win.app_settings_error().is_none());
            assert!(!win.can_retry_app_settings());
            assert!(win.imp().portable_revision.get().is_some());
            prefs.close();
            win.destroy();
        }
        reset_settings();
    });
}

#[test]
fn rejected_native_settings_keep_a_local_retry_without_overwriting_unseen_values() {
    on_gtk(|| {
        for window in app().windows() {
            window.destroy();
        }
        reset_settings();
        let (win, directory) = empty_window();
        settings().set_string("task-sort", "title").unwrap();
        pump();
        let blocked = directory.join("portable-settings.json.tmp");
        std::fs::create_dir(&blocked).unwrap();
        settings().set_string("task-sort", "created").unwrap();
        pump();
        assert_eq!(settings().string("task-sort"), "title");
        let failure = win.app_settings_error().unwrap();
        assert!(!win.can_review_app_settings());
        assert_eq!(
            win.choose_app_settings_bootstrap(
                momentum_core::SettingsBootstrapChoice::UseLocal,
                "fixture-review".into()
            )
            .unwrap_err(),
            failure
        );
        assert!(win.can_retry_app_settings());
        win.refresh();
        assert_eq!(win.app_settings_error().as_deref(), Some(failure.as_str()));
        win.present();
        pump();
        let prefs = crate::prefs::MomentumPrefs::default();
        prefs.present(Some(&win));
        pump_ms(300);
        let retry = descendants(prefs.upcast_ref())
            .into_iter()
            .filter_map(|widget| widget.downcast::<adw::ButtonRow>().ok())
            .find(|row| row.title() == "Retry app settings sync")
            .unwrap();
        assert!(retry.is_visible());
        std::fs::remove_dir(&blocked).unwrap();
        win.engine()
            .stage_portable_settings(r#"{"version":1,"values":{"grouping":"project"}}"#.into())
            .unwrap();
        retry.emit_by_name::<()>("activated", &[]);
        pump();
        assert_eq!(win.engine().preferences().sort, momentum_core::SortKey::Created);
        assert_eq!(win.engine().preferences().group_by, momentum_core::GroupBy::Project);
        assert_eq!(
            settings().string("task-sort"),
            "created",
            "core={}, own={}, revision={:?}",
            win.engine().portable_settings_json().unwrap(),
            win.imp().settings.string("task-sort"),
            win.imp().portable_revision.get()
        );
        assert_eq!(settings().string("group-by"), "project");
        assert!(win.app_settings_error().is_none());
        assert!(!retry.is_visible());
        prefs.close();
        win.destroy();
        reset_settings();
    });
}

#[test]
fn recovery_confirmation_preserves_open_drafts_and_restores_pending_tasks() {
    on_gtk(|| {
        let (win, directory) = empty_window();
        let backup = directory.join("fixture.json").to_string_lossy().into_owned();
        win.engine().export_backup(backup.clone()).unwrap();
        win.add_task("Unsynced task");
        let original = id_of(&win, "Unsynced task");
        let pending = win.engine().pending_count();
        win.apply(win.restore_backup_from(backup, false).unwrap());
        assert!(!row_ids(&win).contains(&original));
        assert_eq!(win.engine().pending_count(), 0);
        win.present();
        win.new_task_dialog();
        pump();
        let editor = win.visible_dialog().expect("open draft");
        win.restore_backup_recovery();
        pump();
        assert_eq!(win.visible_dialog(), Some(editor.clone()));
        assert_eq!(win.engine().pending_count(), 0);
        editor.force_close();
        pump_ms(300);

        win.restore_backup_recovery();
        pump();
        let confirmation = win.visible_dialog().unwrap().downcast::<adw::AlertDialog>().unwrap();
        assert_eq!(confirmation.heading().as_deref(), Some("Restore Recovery Copy?"));
        assert_eq!(win.engine().pending_count(), 0);
        let restore = descendants(confirmation.upcast_ref())
            .into_iter()
            .filter_map(|widget| widget.downcast::<gtk::Button>().ok())
            .find(|button| button.label().as_deref() == Some("Restore Recovery Copy"))
            .expect("destructive restore button");
        restore.emit_clicked();
        pump();
        assert!(row_ids(&win).contains(&original));
        assert_eq!(win.engine().pending_count(), pending);
        win.destroy();
        std::fs::remove_dir_all(directory).unwrap();
    });
}

#[test]
fn combined_restore_supersedes_failed_native_settings_and_keeps_task_only_restore_independent() {
    on_gtk(|| {
        for window in app().windows() {
            window.destroy();
        }
        for initial_seed in [true, false] {
            reset_settings();
            settings().set_string("task-sort", "title").unwrap();
            let directory = tempfile::tempdir().unwrap();
            let source = Engine::open(directory.path().join("source").to_string_lossy().into_owned());
            source.add_task("Restored fixture".into(), View::Today);
            source
                .stage_portable_settings(r#"{"version":1,"values":{"sort":"created","rowDensity":"compact"}}"#.into())
                .unwrap();
            let backup = directory.path().join("combined.json");
            source
                .export_backup_with_settings(backup.to_string_lossy().into_owned(), true)
                .unwrap();
            let target = directory.path().join("target");
            std::fs::create_dir(&target).unwrap();
            let blocked = target.join("portable-settings.json.tmp");
            if initial_seed {
                std::fs::create_dir(&blocked).unwrap();
            }
            set_test_data_dir(Some(target));
            let win = MomentumWindow::new(&app());
            pump();
            win.engine().add_task("Existing fixture".into(), View::Today);
            if !initial_seed {
                std::fs::create_dir(&blocked).unwrap();
                settings().set_string("task-sort", "due").unwrap();
                pump();
            }
            assert!(win.can_retry_app_settings());
            assert!(win
                .restore_backup_from(backup.to_string_lossy().into_owned(), true)
                .is_err());
            assert_eq!(
                win.engine()
                    .all_tasks()
                    .iter()
                    .map(|task| task.title.as_str())
                    .collect::<Vec<_>>(),
                ["Existing fixture"]
            );
            win.restore_backup_from(backup.to_string_lossy().into_owned(), false)
                .unwrap();
            assert_eq!(
                win.engine()
                    .all_tasks()
                    .iter()
                    .map(|task| task.title.as_str())
                    .collect::<Vec<_>>(),
                ["Restored fixture"]
            );
            assert_eq!(settings().string("task-sort"), "title");
            assert!(win.can_retry_app_settings());
            std::fs::remove_dir(&blocked).unwrap();
            win.restore_backup_from(backup.to_string_lossy().into_owned(), true)
                .unwrap();
            assert_eq!(settings().string("task-sort"), "created");
            assert_eq!(settings().string("row-density"), "compact");
            assert!(win.app_settings_error().is_none());
            assert!(!win.can_retry_app_settings());
            win.retry_app_settings().unwrap();
            assert_eq!(win.engine().preferences().sort, momentum_core::SortKey::Created);
            assert_eq!(settings().string("row-density"), "compact");
            win.destroy();
        }
        reset_settings();
    });
}

#[test]
fn invalid_settings_imports_preserve_rejected_intent_and_all_durable_files() {
    on_gtk(|| {
        for window in app().windows() {
            window.destroy();
        }
        for combined in [false, true] {
            reset_settings();
            let (win, directory) = empty_window();
            win.engine().add_task("Keep this task".into(), View::Today);
            settings().set_string("task-sort", "title").unwrap();
            settings().set_string("row-density", "compact").unwrap();
            pump();
            let blocked = directory.join("portable-settings.json.tmp");
            std::fs::create_dir(&blocked).unwrap();
            settings().set_string("task-sort", "created").unwrap();
            pump();
            assert!(win.can_retry_app_settings());
            std::fs::remove_dir(&blocked).unwrap();
            let before = win.engine().portable_settings_json().unwrap();
            let files = ["state.json", "pending.json", "portable-settings.json"];
            let bytes: Vec<_> = files
                .iter()
                .map(|file| std::fs::read(directory.join(file)).unwrap())
                .collect();
            let invalid = directory.join("invalid.json");
            if combined {
                win.engine()
                    .export_backup_with_settings(invalid.to_string_lossy().into_owned(), true)
                    .unwrap();
                let mut backup: serde_json::Value = serde_json::from_slice(&std::fs::read(&invalid).unwrap()).unwrap();
                backup["momentumSettings"] = json!({"version":1,"values":{"sort":17}});
                std::fs::write(&invalid, backup.to_string()).unwrap();
                assert!(win
                    .restore_backup_from(invalid.to_string_lossy().into_owned(), true)
                    .is_err());
            } else {
                std::fs::write(&invalid, r#"{"version":1,"values":{"sort":17}}"#).unwrap();
                assert!(win
                    .import_app_settings_from(invalid.to_string_lossy().into_owned())
                    .is_err());
            }
            assert_eq!(win.engine().portable_settings_json().unwrap(), before);
            assert_eq!(settings().string("task-sort"), "title");
            assert_eq!(settings().string("row-density"), "compact");
            assert!(win.can_retry_app_settings());
            for (file, before) in files.iter().zip(bytes) {
                assert_eq!(std::fs::read(directory.join(file)).unwrap(), before);
            }
            win.refresh_app_settings();
            assert!(win.can_retry_app_settings());
            std::fs::write(&invalid, r#"{"version":1,"values":{"sort":"due"}}"#).unwrap();
            win.import_app_settings_from(invalid.to_string_lossy().into_owned())
                .unwrap();
            assert_eq!(settings().string("task-sort"), "due");
            assert_eq!(settings().string("row-density"), "compact");
            assert!(!win.can_retry_app_settings());
            win.retry_app_settings().unwrap();
            assert_eq!(win.engine().preferences().sort, momentum_core::SortKey::Due);
            win.destroy();
        }
        reset_settings();
    });
}

#[test]
fn an_import_refresh_does_not_hide_a_core_commit_from_a_native_changed_callback() {
    on_gtk(|| {
        for window in app().windows() {
            window.destroy();
        }
        reset_settings();
        let (win, directory) = empty_window();
        let native = win.imp().settings.clone();
        let engine = win.engine();
        let injected = Rc::new(Cell::new(false));
        let did_inject = injected.clone();
        let callback = native.connect_changed(Some("task-sort"), move |settings, _| {
            if settings.string("task-sort") == "due" && !did_inject.replace(true) {
                engine
                    .stage_portable_settings(r#"{"version":1,"values":{"grouping":"project"}}"#.into())
                    .unwrap();
            }
        });
        let file = directory.join("settings.json");
        std::fs::write(&file, r#"{"version":1,"values":{"sort":"due"}}"#).unwrap();
        win.import_app_settings_from(file.to_string_lossy().into_owned())
            .unwrap();
        assert!(injected.get());
        assert_eq!(win.engine().preferences().group_by, momentum_core::GroupBy::Project);
        assert_eq!(
            native.string("group-by"),
            "morning-night",
            "the original readback precedes the callback commit"
        );
        win.refresh_app_settings();
        assert_eq!(
            native.string("group-by"),
            "project",
            "the captured revision must leave the newer commit observable"
        );
        assert_eq!(
            win.imp().portable_revision.get(),
            Some(win.engine().settings_sync_status().revision)
        );
        native.disconnect(callback);
        win.destroy();
        reset_settings();
    });
}

#[test]
fn typography_setting_changes_refresh_the_single_provider_immediately() {
    on_gtk(|| {
        reset_settings();
        reset_typography_settings();
        let before = crate::typography::current_css();
        settings().set_int("typography-content-scale", 175).unwrap();
        settings().set_int("typography-interface-scale", 125).unwrap();
        pump();
        let after = crate::typography::current_css();
        assert_ne!(before, after);
        assert!(after.contains("font-size: 1.2500em;"), "{after}");
        assert!(after.contains("font-size: 1.4000em;"), "{after}");
        reset_settings();
        reset_typography_settings();
    });
}

#[test]
fn typography_css_provider_accepts_generated_css_at_supported_scales() {
    on_gtk(|| {
        let errors = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let provider = gtk::CssProvider::new();
        provider.connect_parsing_error({
            let errors = errors.clone();
            move |_, section, error| {
                errors.borrow_mut().push(format!("{section:?}: {error}"));
            }
        });

        for (content, interface) in [(75, 250), (100, 100), (250, 75)] {
            errors.borrow_mut().clear();
            let preferences = crate::typography::TypographyPreferences::from_persisted(
                "Cantarell Bold Italic",
                content,
                interface,
                |_| true,
            );
            provider.load_from_bytes(&glib::Bytes::from_owned(preferences.css()));
            assert!(
                errors.borrow().is_empty(),
                "GTK rejected generated CSS for content={content}, interface={interface}: {:?}",
                *errors.borrow()
            );
        }
    });
}

#[test]
fn typography_mono_tightens_each_native_text_size_without_changing_it() {
    on_gtk(|| {
        reset_typography_settings();
        settings().set_int("typography-content-scale", 175).unwrap();
        settings().set_int("typography-interface-scale", 125).unwrap();

        // Give each choice a new widget tree so text measurement does not
        // depend on the animation clock of a mapped, headless display.
        let measure = |font: &str| {
            settings().set_string("typography-font", font).unwrap();
            pump();
            let root = gtk::Box::new(gtk::Orientation::Vertical, 0);
            crate::typography::register_interface_root(&root);
            let body = gtk::Label::new(Some("Interface text"));
            let title = gtk::Label::new(Some("Semantic title"));
            title.add_css_class("title-1");
            let task = gtk::Label::new(Some("Task text"));
            crate::typography::register_content_root(&task);
            let labels = [&body, &title, &task];
            for label in labels {
                root.append(label);
            }
            let fixture = gtk::Window::builder().application(&app()).child(&root).build();
            fixture.present();
            pump();

            let measurements = labels.map(|label| {
                let size = label.pango_context().font_description().unwrap().size();
                let spacing = label.layout().attributes().and_then(|attributes| {
                    attributes
                        .iterator()
                        .get(gtk::pango::AttrType::LetterSpacing)
                        .and_then(|attribute| attribute.downcast::<gtk::pango::AttrInt>().ok())
                        .map(|attribute| attribute.value())
                });
                (size, spacing)
            });
            fixture.close();
            pump();
            measurements
        };

        let system = measure("");
        let original_sizes = system.map(|(size, _)| size);
        assert!(original_sizes[1] > original_sizes[0]);
        assert!(original_sizes[2] > original_sizes[0]);
        assert_eq!(system.map(|(_, spacing)| spacing), [None; 3]);

        let mono = measure(crate::font_choice::MONO_FAMILY);
        assert_eq!(mono.map(|(size, _)| size), original_sizes);
        for (size, spacing) in mono {
            let expected = (size as f64 * -0.025).round() as i32;
            let actual = spacing.expect("Pango letter spacing for AH Mono");
            assert!(
                (actual - expected).abs() <= 1,
                "spacing {actual} vs {expected} for {size}"
            );
        }

        assert_eq!(measure(crate::font_choice::NEXT_FAMILY), system);
        reset_typography_settings();
    });
}

#[test]
fn typography_nested_interface_roots_do_not_compound_scale() {
    on_gtk(|| {
        reset_settings();
        reset_typography_settings();
        settings().set_int("typography-content-scale", 250).unwrap();
        settings().set_int("typography-interface-scale", 250).unwrap();
        pump();

        let outer = gtk::Box::new(gtk::Orientation::Vertical, 0);
        crate::typography::register_interface_root(&outer);
        let outer_label = gtk::Label::new(Some("Typography sample"));
        outer.append(&outer_label);

        let nested = gtk::Box::new(gtk::Orientation::Vertical, 0);
        crate::typography::register_interface_root(&nested);
        let nested_label = gtk::Label::new(Some("Typography sample"));
        let nested_content_label = gtk::Label::new(Some("Typography sample"));
        crate::typography::register_content_root(&nested_content_label);
        nested.append(&nested_label);
        nested.append(&nested_content_label);
        outer.append(&nested);

        let fixture = gtk::Window::builder()
            .application(&app())
            .default_width(360)
            .default_height(300)
            .child(&outer)
            .build();
        fixture.present();
        pump();

        assert!(outer_label.height() > 0);
        assert_eq!(
            nested_label.height(),
            outer_label.height(),
            "a nested interface root must stay at 250%, not compound to 625%"
        );
        assert_eq!(
            nested_content_label.height(),
            outer_label.height(),
            "250% content under a nested interface root must stay at 250%"
        );

        fixture.close();
        pump();
        reset_settings();
        reset_typography_settings();
    });
}

#[test]
fn typography_classes_cover_main_quick_add_task_and_repeat_surfaces() {
    on_gtk(|| {
        reset_settings();
        reset_typography_settings();
        let (win, _) = demo_window();
        pump();
        assert!(win.has_css_class(crate::typography::INTERFACE_CLASS));
        assert!(win.imp().add_entry.has_css_class(crate::typography::CONTENT_CLASS));
        assert!(
            descendants(win.imp().task_box.upcast_ref())
                .iter()
                .any(|widget| widget.has_css_class(crate::typography::CONTENT_CLASS)),
            "rendered task rows have a content typography root"
        );

        let app = app();
        crate::quick_add::open(&app);
        pump();
        let quick_add = app
            .windows()
            .into_iter()
            .find(|window| window.title().as_deref() == Some("Add Task"))
            .expect("quick-add window");
        assert!(quick_add.has_css_class(crate::typography::INTERFACE_CLASS));
        assert!(descendants(quick_add.upcast_ref())
            .iter()
            .any(|widget| widget.is::<gtk::Entry>() && widget.has_css_class(crate::typography::CONTENT_CLASS)));
        quick_add.close();
        pump();

        win.new_task_dialog();
        pump();
        let task_dialog = descendants(win.upcast_ref())
            .into_iter()
            .filter_map(|widget| widget.downcast::<adw::Dialog>().ok())
            .find(|dialog| dialog.title() == "New Task")
            .expect("task dialog");
        assert!(task_dialog.has_css_class(crate::typography::INTERFACE_CLASS));
        let task_widgets = descendants(task_dialog.upcast_ref());
        assert!(task_widgets.iter().any(|widget| {
            widget
                .downcast_ref::<adw::EntryRow>()
                .is_some_and(|row| row.title() == "Title" && row.has_css_class(crate::typography::CONTENT_CLASS))
        }));
        assert!(task_widgets
            .iter()
            .any(|widget| { widget.is::<gtk::TextView>() && widget.has_css_class(crate::typography::CONTENT_CLASS) }));
        task_dialog.close();
        pump();

        let id = id_of(&win, "Write release notes for 0.1");
        win.open_task(&id);
        pump();
        let edit_dialog = descendants(win.upcast_ref())
            .into_iter()
            .filter_map(|widget| widget.downcast::<adw::Dialog>().ok())
            .find(|dialog| dialog.title() == "Task")
            .expect("edit task dialog");
        let add_subtask = descendants(edit_dialog.upcast_ref())
            .into_iter()
            .filter_map(|widget| widget.downcast::<adw::EntryRow>().ok())
            .find(|row| row.title() == "Add subtask")
            .expect("add-subtask entry");
        assert!(add_subtask.has_css_class(crate::typography::CONTENT_CLASS));
        edit_dialog.close();
        pump();

        crate::repeat_dialog::open(&win, &id);
        pump();
        let repeat_dialog = descendants(win.upcast_ref())
            .into_iter()
            .filter_map(|widget| widget.downcast::<adw::Dialog>().ok())
            .find(|dialog| dialog.title() == "Repeat")
            .expect("repeat dialog");
        assert!(repeat_dialog.has_css_class(crate::typography::INTERFACE_CLASS));
        repeat_dialog.close();
        pump();
        reset_settings();
        reset_typography_settings();
    });
}

#[test]
fn typography_classes_cover_preferences_project_tag_and_nearby_dialogs() {
    on_gtk(|| {
        reset_settings();
        reset_typography_settings();
        let (win, _) = demo_window();
        pump();

        let prefs = crate::prefs::MomentumPrefs::default();
        prefs.present(Some(&win));
        pump();
        assert!(prefs.has_css_class(crate::typography::INTERFACE_CLASS));
        prefs.close();
        pump();

        let project = win
            .engine()
            .projects()
            .into_iter()
            .find(|project| project.id != INBOX_PROJECT_ID)
            .unwrap();
        win.edit_context_dialog_for(View::project(&project.id));
        pump();
        let project_dialog = descendants(win.upcast_ref())
            .into_iter()
            .filter_map(|widget| widget.downcast::<adw::Dialog>().ok())
            .next()
            .expect("project dialog");
        assert!(project_dialog.has_css_class(crate::typography::INTERFACE_CLASS));
        project_dialog.close();
        pump();

        let tag = win.engine().tags().into_iter().next().unwrap();
        win.edit_context_dialog_for(View::tag(&tag.id));
        pump();
        let tag_dialog = descendants(win.upcast_ref())
            .into_iter()
            .filter_map(|widget| widget.downcast::<adw::Dialog>().ok())
            .next()
            .expect("tag dialog");
        assert!(tag_dialog.has_css_class(crate::typography::INTERFACE_CLASS));
        tag_dialog.close();
        pump();

        let nearby = crate::p2p::nearby_devices_dialog_for_test();
        assert!(nearby.has_css_class(crate::typography::INTERFACE_CLASS));

        win.set_sync_error(Some("network unavailable".into()));
        win.show_sync_error();
        pump();
        let sync_error = descendants(win.upcast_ref())
            .into_iter()
            .filter_map(|widget| widget.downcast::<adw::AlertDialog>().ok())
            .find(|dialog| dialog.heading().as_deref() == Some("Sync needs attention"))
            .expect("sync-error dialog");
        assert!(sync_error.has_css_class(crate::typography::INTERFACE_CLASS));
        sync_error.close();
        pump();

        let app = app();
        let main = app.main_window();
        app.activate_action("about", None);
        pump();
        let about = descendants(main.upcast_ref())
            .into_iter()
            .filter_map(|widget| widget.downcast::<adw::AboutDialog>().ok())
            .next()
            .expect("about dialog");
        assert!(about.has_css_class(crate::typography::INTERFACE_CLASS));
        about.close();
        pump();
        reset_settings();
        reset_typography_settings();
    });
}

#[test]
fn typography_at_250_percent_survives_a_360_by_720_window() {
    on_gtk(|| {
        reset_settings();
        reset_typography_settings();
        settings().set_int("typography-content-scale", 250).unwrap();
        settings().set_int("typography-interface-scale", 250).unwrap();
        let (win, _) = demo_window();
        win.set_default_size(360, 720);
        win.present();
        pump();

        assert_eq!((win.default_width(), win.default_height()), (360, 720));
        // The request is ours; the final allocation is the compositor's. Broadway, which
        // build-aux/run-tests.sh starts when there is no display, trims its client-side
        // decorations off the toplevel and hands back 350x710. What this test needs is a
        // window that really is this small, not one matching the request to the pixel.
        let (width, height) = (win.width(), win.height());
        assert!((320..=360).contains(&width), "unexpected window width: {width}");
        assert!((680..=720).contains(&height), "unexpected window height: {height}");
        assert!(win.imp().split_view.is_collapsed());
        assert!(shown(&*win.imp().add_entry));
        assert!(win.imp().add_entry.width() > 0);
        let content_roots: Vec<_> = descendants(win.imp().task_box.upcast_ref())
            .into_iter()
            .filter(|widget| widget.has_css_class(crate::typography::CONTENT_CLASS))
            .collect();
        assert!(!content_roots.is_empty());
        assert!(content_roots.iter().all(|widget| widget.width() > 0));
        assert!(descendants(win.upcast_ref())
            .iter()
            .any(|widget| widget.is::<gtk::ScrolledWindow>()));

        let prefs = crate::prefs::MomentumPrefs::default();
        prefs.present(Some(&win));
        pump_ms(1_000);
        let prefs_imp = prefs.imp();
        let scroll = prefs_imp
            .reset_typography_row
            .ancestor(gtk::ScrolledWindow::static_type())
            .and_downcast::<gtk::ScrolledWindow>()
            .expect("typography controls are in the preferences scroller");
        let adjustment = scroll.vadjustment();
        assert!(adjustment.upper() >= adjustment.page_size());
        let font_row = prefs_imp
            .font_button
            .ancestor(adw::ActionRow::static_type())
            .and_downcast::<adw::ActionRow>()
            .expect("font action row");
        let focus_list = font_row
            .ancestor(gtk::ListBox::static_type())
            .and_downcast::<gtk::ListBox>()
            .expect("typography rows list box");
        let controls = [
            prefs_imp.font_choice_row.upcast_ref::<gtk::Widget>(),
            font_row.upcast_ref::<gtk::Widget>(),
            prefs_imp.content_scale_row.upcast_ref(),
            prefs_imp.interface_scale_row.upcast_ref(),
            prefs_imp.reset_typography_row.upcast_ref(),
        ];
        gtk::prelude::GtkWindowExt::set_focus(&win, None::<&gtk::Widget>);
        for (index, control) in controls.into_iter().enumerate() {
            if index == 0 {
                assert!(focus_list.child_focus(gtk::DirectionType::TabForward));
            } else {
                focus_list.emit_move_cursor(gtk::MovementStep::DisplayLines, 1, false, false);
            }
            pump();
            assert!(
                gtk::prelude::RootExt::focus(&win)
                    .is_some_and(|focused| focused == *control || focused.is_ancestor(control)),
                "keyboard navigation did not reach {}",
                control.type_().name(),
            );
            // What the traversal owes a keyboard user is that the row it lands on is on
            // screen. Whether the scroller had to move to manage that depends on how the
            // rows happen to fall at this scale, which is the compositor's business.
            // Scrolling to the focused row is animated, so let the frame clock deliver it
            // rather than reading the adjustment on the same turn as the focus change.
            let on_screen = || {
                control
                    .compute_bounds(&scroll)
                    .is_some_and(|bounds| bounds.y() + bounds.height() > 0.0 && bounds.y() < scroll.height() as f32)
            };
            for _ in 0..20 {
                if on_screen() {
                    break;
                }
                pump_ms(50);
            }
            assert!(
                on_screen(),
                "{} was focused while scrolled out of view",
                control.type_().name(),
            );
        }
        prefs.close();
        pump();

        win.new_task_dialog();
        pump();
        let task_dialog = descendants(win.upcast_ref())
            .into_iter()
            .filter_map(|widget| widget.downcast::<adw::Dialog>().ok())
            .find(|dialog| dialog.title() == "New Task")
            .expect("task dialog");
        let task_widgets = descendants(task_dialog.upcast_ref());
        let title = task_widgets
            .iter()
            .find(|widget| {
                widget
                    .downcast_ref::<adw::EntryRow>()
                    .is_some_and(|row| row.title() == "Title")
            })
            .expect("task title control");
        let notes = task_widgets
            .iter()
            .find(|widget| widget.is::<gtk::TextView>())
            .expect("task notes control");
        for control in [title, notes] {
            assert!(control.grab_focus());
            pump();
            assert!(gtk::prelude::RootExt::focus(&win)
                .is_some_and(|focused| focused == *control || focused.is_ancestor(control)));
        }
        assert!(task_widgets.iter().any(|widget| widget.is::<gtk::ScrolledWindow>()));
        task_dialog.close();
        pump();

        win.imp().tag_popover.unparent();
        win.close();
        pump();
        reset_settings();
        reset_typography_settings();
    });
}
#[test]
fn morning_summary_settings_are_opt_in_and_update_the_running_engine() {
    on_gtk(|| {
        use adw::subclass::prelude::*;
        reset_settings();
        let (win, _) = demo_window();
        let prefs = crate::prefs::MomentumPrefs::default();
        let imp = prefs.imp();
        assert!(!imp.morning_summary_row.is_active());
        assert!(!imp.morning_hour_row.is_sensitive());
        assert!(!imp.morning_days_row.is_sensitive());
        assert!(!imp.morning_sections_row.is_sensitive());
        assert!(!win.engine().preferences().morning_summary_enabled);
        assert_eq!(win.engine().preferences().morning_summary_weekdays, 127);
        assert_eq!(win.engine().preferences().morning_summary_sections, 7);
        imp.morning_summary_row.set_active(true);
        assert!(imp.morning_days_row.is_sensitive());
        assert!(imp.morning_sections_row.is_sensitive());
        imp.morning_weekdays_row.emit_by_name::<()>("activated", &[]);
        assert!(!imp.morning_saturday_row.is_active());
        assert!(!imp.morning_sunday_row.is_active());
        imp.morning_saturday_row.set_active(true);
        imp.morning_overdue_row.set_active(true);
        imp.morning_hour_row.set_value(9.0);
        imp.morning_minute_row.set_value(45.0);
        pump();
        let saved = win.engine().preferences();
        assert!(saved.morning_summary_enabled);
        assert_eq!(saved.morning_summary_weekdays, 63);
        assert_eq!(saved.morning_summary_sections, 15);
        assert_eq!(
            saved.morning_summary_time,
            momentum_core::ClockTime { hour: 9, minute: 45 }
        );
        assert!(imp.morning_hour_row.is_sensitive());
        assert_eq!(settings().int("morning-summary-minute"), 45);
        prefs.present(Some(&win));
        assert!(shown(&*imp.morning_preview_row));
        assert!(imp
            .morning_preview_row
            .subtitle()
            .is_some_and(|preview| preview.contains("Overdue")));
        imp.morning_today_row.set_active(false);
        imp.morning_morning_row.set_active(false);
        imp.morning_evening_row.set_active(false);
        assert_eq!(imp.morning_preview_row.subtitle().as_deref(), Some("Overdue: 1"));
        imp.morning_summary_row.set_active(false);
        pump();
        assert!(!win.engine().preferences().morning_summary_enabled);
        assert!(!imp.morning_minute_row.is_sensitive());
        assert!(!shown(&*imp.morning_preview_row));
        assert_eq!(settings().uint("morning-summary-weekdays"), 63);
        assert_eq!(settings().uint("morning-summary-sections"), 8);
        settings().set_uint("morning-summary-weekdays", 127).unwrap();
        assert!(imp.morning_saturday_row.is_active());
        assert!(imp.morning_sunday_row.is_active());
        assert_eq!(
            win.engine().preferences().morning_summary_time,
            saved.morning_summary_time
        );
        settings().set_int("morning-summary-hour", 10).unwrap();
        assert_eq!(
            imp.morning_hour_row.value(),
            10.0,
            "external preference changes reach the UI"
        );
        prefs.close();
        reset_settings();
        win.close();
    });
}

#[test]
fn colourful_labels_follow_the_preference() {
    on_gtk(|| {
        let (win, _dir) = demo_window();
        reset_settings();
        assert!(win.colorful());
        settings().set_boolean("colorful-labels", false).unwrap();
        assert!(!win.colorful());
        reset_settings();
        assert!(win.color_class("#ff0000").is_some());
        assert!(win.color_class("").is_none());
    });
}
#[test]
fn quick_add_window_creates_a_task_for_today() {
    on_gtk(|| {
        let app = app();
        let main = app.ensure_window();
        let before = main.engine().with_store(|s| s.state.task.ids.len());
        crate::quick_add::open(&app);
        pump();
        let qa = app
            .windows()
            .into_iter()
            .find(|w| w.title().is_some_and(|t| t.contains("Add")) || w.downcast_ref::<MomentumWindow>().is_none())
            .expect("quick add window");
        let entry = descendants(qa.upcast_ref())
            .into_iter()
            .find_map(|w| w.downcast::<gtk::Entry>().ok())
            .expect("entry");
        entry.set_text("From quick add #quick");
        entry.emit_activate();
        pump();
        main.engine().with_store(|s| {
            assert_eq!(s.state.task.ids.len(), before + 1);
            let t = s.state.task.iter().find(|t| t.title == "From quick add").unwrap();
            assert_eq!(t.due_day.as_deref(), Some(today_str().as_str()));
            assert!(s.state.tag.iter().any(|g| g.title == "quick"));
        });
    });
}
#[test]
fn search_provider_matches_terms_and_offers_creation() {
    on_gtk(|| {
        let app = app();
        let ids = crate::search_provider::results(&app, &["orca".into()]);
        assert!(ids.iter().any(|i| !i.starts_with("add:")), "{ids:?}");
        let (name, desc) = crate::search_provider::meta(&app, &ids[0]);
        assert!(name.contains("Orca") || desc.contains("Orca"));
        let none = crate::search_provider::results(&app, &["zzz-nothing".into()]);
        assert_eq!(none.len(), 1);
        assert!(none[0].starts_with("add:"), "offers to create the task: {none:?}");
    });
}
#[test]
fn paste_and_drop_text_become_tasks() {
    on_gtk(|| {
        let (win, _dir) = empty_window();
        win.add_from_text("first thing\nsecond thing\n\n");
        assert_eq!(win.engine().with_store(|s| s.state.task.ids.len()), 2);
        win.add_from_text("https://example.org/page/");
        let notes = win.engine().with_store(|s| {
            s.state
                .task
                .iter()
                .find(|t| t.title == "example.org/page")
                .expect("link title")
                .notes
                .clone()
        });
        assert_eq!(notes.as_deref(), Some("https://example.org/page/"));
        let long = "A rather long paragraph ".repeat(10);
        win.add_from_text(&long);
        let (len_ok, has_notes) = win.engine().with_store(|s| {
            let t = s.state.task.iter().last().unwrap();
            (t.title.chars().count() <= 120, t.notes.is_some())
        });
        assert!(len_ok && has_notes, "long text is title + notes");
    });
}
#[test]
fn reminders_fire_once_for_due_tasks() {
    on_gtk(|| {
        let (win, _dir) = empty_window();
        let mut t = Task::new("Ping", INBOX_PROJECT_ID);
        t.remind_at = Some(now_ms() - 1000);
        let id = t.id.clone();
        win.dispatch(Action::AddTask { task: t, bottom: true });
        win.check_reminders();
        assert!(win.engine().notified_contains(&id));
        win.snooze_task(&id, 60);
        let at = win
            .engine()
            .with_store(|s| s.state.task.entities[&id].remind_at.unwrap());
        assert!(at > now_ms() + 59 * 60_000);
        assert!(!win.engine().notified_contains(&id), "a snooze re-arms the reminder");
        win.check_reminders();
        assert!(
            !win.engine().notified_contains(&id),
            "and it does not fire before its time"
        );
    });
}
#[test]
fn project_and_tag_management_from_the_sidebar() {
    on_gtk(|| {
        let (win, _dir) = empty_window();
        win.add_project("Garden");
        let pid = win
            .engine()
            .with_store(|s| s.state.project.iter().find(|p| p.title == "Garden").unwrap().id.clone());
        assert!(win
            .imp()
            .views
            .borrow()
            .iter()
            .flatten()
            .any(|v| *v == View::project(&pid)));
        win.go_to(View::project(&pid));
        win.add_task("Water plants");
        let tid = id_of(&win, "Water plants");
        assert_eq!(
            win.engine()
                .with_store(|s| s.state.task.entities[&tid].project_id.clone()),
            pid
        );
        win.dispatch(Action::UpdateProject {
            id: pid.clone(),
            changes: [("title".to_string(), json!("Yard"))].into_iter().collect(),
        });
        assert_eq!(win.imp().content_page.title(), "Yard");
        win.dispatch(Action::DeleteProject {
            project_id: pid.clone(),
            note_ids: vec![],
            all_task_ids: vec![tid.clone()],
        });
        assert!(!win.engine().with_store(|s| s.state.task.entities.contains_key(&tid)));
        assert_eq!(
            *win.imp().view.borrow(),
            View::Today,
            "falls back to Today when the view is gone"
        );
    });
}

#[test]
fn morning_view_toggle_and_drop_mirror_tonight() {
    on_gtk(|| {
        let (win, _dir) = demo_window();
        let stretch = id_of(&win, "Stretch and plan the day");
        let notes = id_of(&win, "Write release notes for 0.1");
        let read = id_of(&win, "Read two chapters");
        win.go_to(View::Morning);
        assert_eq!(row_ids(&win), vec![stretch.clone()]);
        assert_eq!(win.imp().content_page.title(), "Morning");
        // A task added here is planned for today and tagged Morning.
        win.add_task("Coffee first");
        let coffee = id_of(&win, "Coffee first");
        let (morning, evening) = win.engine().with_store(|s| {
            let find = |name: &str| s.state.tag.iter().find(|g| g.title == name).unwrap().id.clone();
            (find("Morning"), find("Evening"))
        });
        assert!(win
            .engine()
            .with_store(|s| s.state.task.entities[&coffee].tag_ids.contains(&morning)));
        assert!(row_ids(&win).contains(&coffee));
        // Toggling moves a plain task in, and an evening task swaps slots (never both tags).
        win.toggle_morning(&[notes.clone(), read.clone()]);
        pump();
        win.engine().with_store(|s| {
            for id in [&notes, &read] {
                let t = &s.state.task.entities[id];
                assert!(
                    t.tag_ids.contains(&morning) && !t.tag_ids.contains(&evening),
                    "{}",
                    t.title
                );
            }
        });
        win.undo_last();
        pump();
        assert!(
            win.engine()
                .with_store(|s| s.state.task.entities[&read].tag_ids.contains(&evening)),
            "undo restores the evening tag"
        );
        // Toggling a morning task back sends it to the plain day.
        win.toggle_morning(&[stretch.clone()]);
        pump();
        assert!(!win
            .engine()
            .with_store(|s| s.state.task.entities[&stretch].tag_ids.contains(&morning)));
        assert!(!row_ids(&win).contains(&stretch));
        // Drop targets: Morning plans and tags; dropping a morning task on Tonight swaps.
        let hike = id_of(&win, "Plan weekend hike");
        assert!(win.drop_task(&hike, &View::Morning));
        assert!(!win.drop_task(&hike, &View::Morning), "already there");
        assert!(win.drop_task(&hike, &View::Tonight));
        let (has_evening, has_morning, due_day) = win.engine().with_store(|s| {
            let t = &s.state.task.entities[&hike];
            (
                t.tag_ids.contains(&evening),
                t.tag_ids.contains(&morning),
                t.due_day.clone(),
            )
        });
        assert!(has_evening && !has_morning);
        assert_eq!(due_day.as_deref(), Some(today_str().as_str()));
        // The Move To submenu offers the move for each slot; accelerator is bound.
        let labels = menu_labels(&win.context_menu_model(&MenuKind::Task, &coffee));
        assert!(
            labels.iter().any(|l| l == "Move To")
                && labels.iter().any(|l| l == "Today")
                && labels.iter().any(|l| l == "Tonight"),
            "{labels:?}"
        );
        assert_eq!(app().accels_for_action("win.toggle-morning"), vec!["<Shift><Control>m"]);
        // Emptying the slot removes its sidebar entry and falls back to Today.
        win.go_to(View::Morning);
        for id in row_ids(&win) {
            win.toggle_morning(&[id]);
        }
        pump();
        assert_eq!(*win.imp().view.borrow(), View::Today);
        assert!(!win.imp().views.borrow().iter().flatten().any(|v| *v == View::Morning));
        let (_, title, _) = win.empty_state();
        assert!(!title.is_empty());
    });
}

#[test]
fn morning_and_tonight_entries_appear_only_when_today_uses_them() {
    on_gtk(|| {
        let has = |w: &MomentumWindow, v: View| w.imp().views.borrow().iter().flatten().any(|x| *x == v);
        let (win, _dir) = empty_window();
        assert!(
            !has(&win, View::Morning) && !has(&win, View::Tonight),
            "empty store: neither entry"
        );
        win.add_task("Plain");
        let id = id_of(&win, "Plain");
        assert!(!has(&win, View::Morning));
        win.toggle_morning(&[id.clone()]);
        pump();
        assert!(has(&win, View::Morning) && !has(&win, View::Tonight));
        win.go_to(View::Morning);
        assert_eq!(row_ids(&win), vec![id.clone()]);
        // Moving the only morning task away removes the entry and drops back to Today.
        win.toggle_tonight(&[id.clone()]);
        pump();
        assert!(!has(&win, View::Morning) && has(&win, View::Tonight));
        assert_eq!(*win.imp().view.borrow(), View::Today);
        assert!(row_ids(&win).contains(&id));
        // A task tagged for the slot but planned for another day does not count.
        win.move_to_tomorrow(&[id.clone()]);
        pump();
        assert!(!has(&win, View::Tonight));
        let (demo, _d2) = demo_window();
        assert!(
            has(&demo, View::Morning) && has(&demo, View::Tonight),
            "demo data has both"
        );
    });
}

#[test]
fn auto_archive_sends_completed_tasks_straight_to_the_archive() {
    on_gtk(|| {
        let (win, _dir) = demo_window();
        reset_settings();
        let id = id_of(&win, "Write release notes for 0.1");
        // Off by default: completing keeps the task in a Completed section.
        win.set_done(&id, true);
        pump();
        assert!(win.engine().with_store(|s| s.state.task.entities.contains_key(&id)));
        win.undo_last();
        pump();
        settings().set_boolean("auto-archive", true).unwrap();
        win.set_done(&id, true);
        pump();
        win.engine().with_store(|s| {
            assert!(!s.state.task.entities.contains_key(&id), "gone from the live list");
            assert_eq!(s.state.rest["archiveYoung"]["task"]["entities"][&id]["isDone"], true);
        });
        assert!(!headings(&win).iter().any(|h| h.starts_with("Completed")));
        win.undo_last();
        pump();
        assert!(
            !win.engine().with_store(|s| s.state.task.entities[&id].is_done),
            "undo restores it as an open task"
        );
        // Bulk completion archives the whole selection in one undoable batch.
        let a = id_of(&win, "Read two chapters");
        let b = id_of(&win, "Prep tomorrow's lunch");
        win.set_selecting(true);
        win.toggle_selected(&a);
        win.toggle_selected(&b);
        win.bulk_done();
        pump();
        win.engine().with_store(|s| {
            assert!(!s.state.task.entities.contains_key(&a) && !s.state.task.entities.contains_key(&b));
            assert_eq!(s.state.rest["archiveYoung"]["task"]["ids"].as_array().unwrap().len(), 2);
        });
        win.undo_last();
        pump();
        assert!(win
            .engine()
            .with_store(|s| s.state.task.entities.contains_key(&a) && !s.state.task.entities[&b].is_done));
        // Reopening (done -> not done) never archives.
        settings().set_boolean("auto-archive", true).unwrap();
        win.set_done(&a, false);
        pump();
        assert!(win.engine().with_store(|s| s.state.task.entities.contains_key(&a)));
        reset_settings();
    });
}

#[test]
fn sync_status_remains_visible_in_empty_lists_and_errors_persist() {
    on_gtk(|| {
        reset_settings();
        settings().set_boolean("auto-sync", false).unwrap();
        let (win, _) = empty_window();
        settings().set_string("sync-method", "nextcloud").unwrap();
        pump();
        assert!(shown(&*win.imp().sync_label));
        assert!(win.imp().sync_label.text().contains("Nextcloud"));
        assert!(!win.p2p_enabled());
        let config_path = std::path::PathBuf::from(win.engine().data_dir()).join("cli-config.json");
        let config: serde_json::Value = serde_json::from_slice(&std::fs::read(&config_path).unwrap()).unwrap();
        assert_eq!(config["method"], "nextcloud");
        win.set_sync_error(Some("Connection failed".into()));
        win.refresh();
        assert!(win.imp().banner.is_revealed());
        assert!(win.imp().sync_label.text().contains("needs attention"));
        settings().set_string("sync-method", "off").unwrap();
        pump();
        assert!(!win.imp().banner.is_revealed());
        assert!(win.imp().sync_label.text().contains("off"));
        let config: serde_json::Value = serde_json::from_slice(&std::fs::read(config_path).unwrap()).unwrap();
        assert_eq!(config["method"], "off");
        reset_settings();
    });
}

#[test]
fn grouping_settings_refresh_native_headings_without_losing_tasks() {
    on_gtk(|| {
        reset_settings();
        let (win, _dir) = demo_window();
        let original = row_ids(&win);
        let original_headings = headings(&win);
        let pending = win.engine().pending_count();
        for (choice, expected) in [
            ("project", GroupBy::Project),
            ("tag", GroupBy::Tag),
            ("estimate", GroupBy::Estimate),
        ] {
            // The same settings-backed action used by the native radio menu.
            win.lookup_action("group-by")
                .unwrap()
                .change_state(&choice.to_variant());
            pump();
            assert_eq!(settings().string("group-by"), choice);
            assert_eq!(win.engine().preferences().group_by, expected);
            assert_ne!(headings(&win), original_headings);
            assert!(win
                .engine()
                .listing(View::Today, 100)
                .sections
                .iter()
                .all(|s| s.kind == SectionKind::Plain));
            if choice == "tag" || choice == "project" {
                let name = if choice == "tag" { "#urgent" } else { "Momentum" };
                let tag_heading = descendants(win.imp().task_box.upcast_ref())
                    .into_iter()
                    .filter_map(|w| w.downcast::<gtk::Label>().ok())
                    .find(|l| l.has_css_class("heading") && l.text().contains(name))
                    .unwrap();
                if win.colorful() {
                    assert!(tag_heading.uses_markup(), "group name uses its saved color");
                }
                settings().set_boolean("colorful-labels", false).unwrap();
                pump();
                let neutral = descendants(win.imp().task_box.upcast_ref())
                    .into_iter()
                    .filter_map(|w| w.downcast::<gtk::Label>().ok())
                    .find(|l| l.has_css_class("heading") && l.text().contains(name))
                    .unwrap();
                assert!(!neutral.uses_markup(), "color preference applies to group headings too");
                settings().set_boolean("colorful-labels", true).unwrap();
                pump();
            }
            let mut current = row_ids(&win);
            current.sort();
            let mut all = original.clone();
            all.sort();
            assert_eq!(current, all);
        }
        assert!(headings(&win).iter().any(|s| s.contains("No estimate")));
        assert_eq!(win.engine().pending_count(), pending);
        settings().set_string("group-by", "none").unwrap();
        pump();
        assert!(headings(&win).is_empty());
        settings().set_string("group-by", "morning-night").unwrap();
        pump();
        assert_eq!(row_ids(&win), original);
        assert_eq!(headings(&win), original_headings);
        reset_settings();
    });
}

#[test]
fn a_damaged_server_copy_gets_a_plain_heading_a_remedy_and_a_replace_offer() {
    on_gtk(|| {
        let (win, _dir) = demo_window();
        win.set_sync_failure(
            Some("the sync file on the server could not be read: Invalid input length: 7".into()),
            Some(momentum_core::SyncFailureKind::RemoteFileDamaged),
        );
        let dialog = win.sync_error_dialog().expect("a failure builds a dialog");
        assert_eq!(dialog.heading().as_deref(), Some("The copy on the server is damaged"));
        let body = dialog.body().to_string();
        assert!(body.starts_with("No device can read the copy on the server."), "{body}");
        assert!(
            body.contains("Details: the sync file on the server could not be read"),
            "{body}"
        );
        assert!(
            dialog.has_response("replace"),
            "a damaged copy offers Replace Server Copy"
        );
        assert!(dialog.has_response("retry"));

        win.set_sync_failure(
            Some("offline".into()),
            Some(momentum_core::SyncFailureKind::Unreachable),
        );
        let dialog = win.sync_error_dialog().unwrap();
        assert_eq!(dialog.heading().as_deref(), Some("Momentum can’t reach your server"));
        assert!(!dialog.has_response("replace"), "only a damaged copy may be replaced");

        win.set_sync_error(Some("legacy text".into()));
        let dialog = win.sync_error_dialog().unwrap();
        assert_eq!(dialog.heading().as_deref(), Some("Sync needs attention"));
        assert_eq!(dialog.body().as_str(), "legacy text");
    });
}

#[test]
fn completing_the_last_today_task_with_immediate_archive_and_tag_groups_empties_cleanly() {
    on_gtk(|| {
        let (win, _dir) = demo_window();
        let settings = &win.imp().settings;
        let dynamic_messages = settings.boolean("dynamic-empty-state-messages");
        settings.set_boolean("dynamic-empty-state-messages", true).unwrap();
        settings.set_boolean("auto-archive", true).unwrap();
        settings.set_string("group-by", "tag").unwrap();
        pump();
        assert!(shown(&*win.imp().task_box) && !shown(&*win.imp().empty));
        let mut guard = 0;
        while let Some(id) = row_ids(&win).into_iter().next() {
            ActionGroupExt::activate_action(&win, "ctx-done", Some(&id.to_variant()));
            pump();
            guard += 1;
            assert!(guard < 100, "every completion removes its row");
        }
        assert!(row_ids(&win).is_empty(), "immediate archive leaves no rows behind");
        assert!(
            !shown(&*win.imp().empty) && shown(&*win.imp().task_box),
            "completion history keeps the completed-day panel visible after immediate archive"
        );
        let completion_widgets = descendants(win.imp().task_box.upcast_ref());
        assert!(completion_widgets.iter().any(|widget| widget
            .downcast_ref::<gtk::Label>()
            .is_some_and(|label| label.text() == "All done for today")));
        assert!(completion_widgets.iter().any(|widget| widget
            .downcast_ref::<gtk::Button>()
            .is_some_and(|button| button.has_css_class("celebrate-contrast"))));
        // Rows can come back after the list emptied, as a sync download would bring them.
        win.add_task("Back again");
        pump();
        assert_eq!(row_ids(&win).len(), 1);
        assert!(shown(&*win.imp().task_box) && !shown(&*win.imp().empty));
        let pending_widgets = descendants(win.imp().task_box.upcast_ref());
        assert!(!pending_widgets.iter().any(|widget| widget
            .downcast_ref::<gtk::Label>()
            .is_some_and(|label| label.text() == "All done for today")));
        assert!(!pending_widgets.iter().any(|widget| widget
            .downcast_ref::<gtk::Button>()
            .is_some_and(|button| button.has_css_class("celebrate-contrast"))));
        settings.set_boolean("auto-archive", false).unwrap();
        settings.set_string("group-by", "morning-night").unwrap();
        settings
            .set_boolean("dynamic-empty-state-messages", dynamic_messages)
            .unwrap();
    });
}

#[test]
fn closing_a_window_finalizes_it_without_a_panic() {
    on_gtk(|| {
        let (win, _dir) = demo_window();
        win.imp().settings.set_boolean("run-in-background", false).unwrap();
        // Open the tag popover once so it has a parent to give up on dispose.
        win.add_task("Tag me #home");
        pump();
        win.close();
        pump_ms(200);
        // Finalization runs on the GTK thread; a panic there cannot unwind and would
        // abort this process, so reaching here is the assertion.
        assert!(!win.is_visible());
    });
}

#[test]
fn closed_windows_disconnect_settings_actions_from_retained_native_menus() {
    on_gtk(|| {
        for use_close in [true, false] {
            reset_settings();
            let (win, _) = demo_window();
            settings().set_boolean("run-in-background", false).unwrap();
            win.present();
            pump_ms(300);
            let row = descendants(win.imp().task_box.upcast_ref())
                .into_iter()
                .find(|widget| widget.widget_name() == id_of(&win, "Write release notes for 0.1"))
                .expect("shipping task row");
            let controllers = row.observe_controllers();
            let press = (0..controllers.n_items())
                .filter_map(|index| controllers.item(index).and_downcast::<gtk::GestureLongPress>())
                .next()
                .expect("shipping context-menu gesture");
            press.emit_by_name::<()>("pressed", &[&1.0f64, &1.0f64]);
            pump_ms(300);
            let popover = descendants(&row)
                .into_iter()
                .find_map(|widget| widget.downcast::<gtk::PopoverMenu>().ok())
                .expect("shipping task context menu");
            assert!(popover.is_mapped());
            let criticals = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
            let recorded = criticals.clone();
            let handler = glib::log_set_handler(
                Some("GLib-GIO"),
                glib::LogLevels::LEVEL_CRITICAL,
                false,
                false,
                move |_, _, message| {
                    if let Ok(mut messages) = recorded.lock() {
                        messages.push(message.to_string());
                    }
                },
            );
            let released = win.downgrade();
            if use_close {
                win.close();
            } else {
                win.destroy();
                win.destroy(); // Repeated native disposal must be harmless.
            }
            drop(win);
            assert!(
                released.upgrade().is_none(),
                "closed native window is released while menu controls remain"
            );
            // Native menus can outlive their window while closing. Changing a
            // shared setting must never notify the disposed window's action group.
            let s = settings();
            s.set_string("task-sort", "title").unwrap();
            s.set_string("sort-direction", "descending").unwrap();
            s.set_string("upcoming-range", "30").unwrap();
            s.set_string("row-density", "compact").unwrap();
            pump_ms(300);
            glib::log_remove_handler(Some("GLib-GIO"), handler);
            assert!(
                criticals.lock().unwrap().is_empty(),
                "native action lifetime: {:?}",
                criticals.lock().unwrap()
            );
            drop(popover);
            drop(row);
            reset_settings();
        }
    });
}

#[test]
fn background_window_close_preserves_its_live_settings_actions() {
    on_gtk(|| {
        reset_settings();
        let (win, _) = empty_window();
        settings().set_boolean("run-in-background", true).unwrap();
        win.present();
        pump_ms(300);
        win.close();
        pump_ms(300);
        assert!(!win.is_visible());
        let sort = win
            .lookup_action("task-sort")
            .expect("hidden window retains its settings action");
        sort.change_state(&"title".to_variant());
        pump();
        assert_eq!(settings().string("task-sort"), "title");
        assert_eq!(sort.state(), Some("title".to_variant()));
        assert_eq!(win.engine().preferences().sort, momentum_core::SortKey::Title);
        win.destroy();
        reset_settings();
    });
}

#[test]
fn local_erase_confirms_device_scope_and_persists_sync_off() {
    on_gtk(|| {
        // The harness registers a startup window. Like production, only one
        // window should project its engine's settings into the shared backend.
        for window in app().windows() {
            window.destroy();
        }
        reset_settings();
        let (win, directory) = empty_window();
        let settings = &win.imp().settings;
        settings.set_string("sync-method", "nextcloud").unwrap();
        settings.set_string("task-sort", "title").unwrap();
        win.add_task("Keep until confirmed");
        win.present();

        let prefs = crate::prefs::MomentumPrefs::default();
        prefs.present(Some(&win));
        prefs.set_visible_page_name("data");
        pump();
        let erase = descendants(prefs.upcast_ref())
            .into_iter()
            .filter_map(|widget| widget.downcast::<adw::ButtonRow>().ok())
            .find(|row| row.title() == "Erase All Data and Settings")
            .expect("erase action in Data & Backups");
        assert!(!erase.uses_markup());
        prefs.close();
        pump_ms(300);

        win.confirm_local_reset(LocalReset::EraseAll);
        pump();
        let confirmation = win.visible_dialog().unwrap().downcast::<adw::AlertDialog>().unwrap();
        let body = confirmation.body();
        assert!(body.contains("this device"));
        assert!(body.contains("Sync will be turned off first"));
        confirmation.close();
        pump_ms(300);
        assert_eq!(settings.string("sync-method"), "nextcloud");
        assert!(!row_ids(&win).is_empty());

        win.confirm_local_reset(LocalReset::EraseAll);
        pump();
        let confirmation = win.visible_dialog().unwrap().downcast::<adw::AlertDialog>().unwrap();
        descendants(confirmation.upcast_ref())
            .into_iter()
            .filter_map(|widget| widget.downcast::<gtk::Button>().ok())
            .find(|button| button.label().as_deref() == Some("Erase All Data and Settings"))
            .expect("destructive erase button")
            .emit_clicked();
        pump();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while win.imp().local_reset_active.get() && std::time::Instant::now() < deadline {
            pump_ms(10);
        }
        assert!(!win.imp().local_reset_active.get(), "reset did not finish");
        assert_eq!(settings.string("sync-method"), "off");
        let cli: serde_json::Value =
            serde_json::from_slice(&std::fs::read(directory.join("cli-config.json")).unwrap()).unwrap();
        assert_eq!(cli["method"], "off");
        assert_eq!(settings.string("task-sort"), "manual");
        assert!(row_ids(&win).is_empty());
        assert_eq!(win.engine().pending_count(), 0);
        win.destroy();
        reset_settings();
        std::fs::remove_dir_all(directory).unwrap();
    });
}

#[test]
fn queued_server_replace_can_be_cancelled_before_worker_admission() {
    on_gtk(|| {
        let (window, directory) = empty_window();
        let settings = &window.imp().settings;
        settings.set_string("sync-method", "nextcloud").unwrap();
        window.replace_server_copy();
        let cancellation = window
            .imp()
            .nextcloud_cancellation
            .borrow()
            .clone()
            .expect("cancellation is published before searching the keyring");
        assert!(cancellation.cancel());
        pump_ms(300);
        window.destroy();
        reset_settings();
        std::fs::remove_dir_all(directory).unwrap();
    });
}

#[test]
fn accomplishments_is_opt_in_and_drills_into_archived_completions() {
    on_gtk(|| {
        reset_settings();
        let (win, _dir) = empty_window();
        let prefs = crate::prefs::MomentumPrefs::default();
        let path = |name: &str| {
            descendants(win.upcast_ref())
                .into_iter()
                .find(|widget| widget.widget_name().as_str() == name)
        };
        assert!(!prefs.imp().accomplishments_row.is_active());
        assert!(path("accomplishments-destination").is_none());
        assert!(path("accomplishments-page").is_none());

        let engine = win.engine();
        engine.add_task_for_today("Accomplishment fixture".into());
        let id = id_of(&win, "Accomplishment fixture");
        assert!(engine.toggle_done(id).changed);
        assert!(engine.archive_done().changed);

        prefs.imp().accomplishments_row.set_active(true);
        let row = path("accomplishments-destination")
            .expect("opted-in destination")
            .downcast::<gtk::ListBoxRow>()
            .unwrap();
        win.imp().sidebar_list.select_row(Some(&row));
        pump();
        assert_eq!(win.imp().content_page.title().as_str(), "Accomplishments");
        assert!(!shown(&*win.imp().add_clamp));
        let until = std::time::Instant::now() + std::time::Duration::from_secs(3);
        while path("accomplishments-bar-with-completions").is_none() && std::time::Instant::now() < until {
            pump();
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(path("accomplishments-period-year").is_some());
        let bar = descendants(win.upcast_ref())
            .into_iter()
            .find_map(|widget| {
                let bar = widget.downcast::<gtk::ToggleButton>().ok()?;
                (bar.widget_name() == "accomplishments-bar-with-completions").then_some(bar)
            })
            .expect("today's completed bucket");
        bar.emit_clicked();
        assert!(descendants(win.upcast_ref()).iter().any(|widget| {
            widget
                .downcast_ref::<gtk::Label>()
                .is_some_and(|label| label.text() == "Accomplishment fixture")
        }));

        let widget = path("accomplishments-page").unwrap();
        let by_project = descendants(&widget)
            .into_iter()
            .filter_map(|widget| widget.downcast::<gtk::ToggleButton>().ok())
            .find(|toggle| toggle.label().as_deref() == Some("By project"))
            .expect("project chart mode");
        by_project.set_active(true);
        let inbox = descendants(&widget)
            .into_iter()
            .filter_map(|widget| widget.downcast::<gtk::ToggleButton>().ok())
            .find(|toggle| {
                descendants(toggle.upcast_ref()).iter().any(|widget| {
                    widget
                        .downcast_ref::<gtk::Label>()
                        .is_some_and(|label| label.text() == "Inbox")
                })
            })
            .expect("Inbox project legend");
        inbox.emit_clicked();
        assert!(descendants(&widget).iter().any(|widget| {
            widget
                .downcast_ref::<gtk::Label>()
                .is_some_and(|label| label.text() == "Inbox · 1 task completed")
        }));

        let celebrate = path("accomplishments-celebrate")
            .unwrap()
            .downcast::<gtk::Button>()
            .unwrap();
        let parade = path("accomplishments-parade").unwrap();
        assert!(!shown(&parade), "nothing should play automatically");
        let toolkit = gtk::Settings::default().unwrap();
        let animations = toolkit.is_gtk_enable_animations();
        toolkit.set_gtk_enable_animations(false);
        celebrate.emit_clicked();
        let static_celebration_shown = shown(&parade);
        toolkit.set_gtk_enable_animations(animations);
        assert!(
            static_celebration_shown,
            "explicit celebration has a reduced-motion equivalent"
        );

        path("accomplishments-period-all-time")
            .unwrap()
            .downcast::<gtk::ToggleButton>()
            .unwrap()
            .set_active(true);
        assert_eq!(win.imp().content_page.title().as_str(), "Accomplishments");

        prefs.imp().accomplishments_row.set_active(false);
        pump();
        assert!(path("accomplishments-destination").is_none());
        assert!(path("accomplishments-page").is_none());
        assert_eq!(win.imp().content_page.title().as_str(), "Today");
        assert!(shown(&*win.imp().add_clamp));
        reset_settings();
    });
}
