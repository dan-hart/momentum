// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dan Hart

//! Structured CLI requests executed by the engine that owns the profile.
use crate::{engine::Inner, listing, text, CoreError, Engine};
use momentum_model::{
    day_of_ms, day_str, days_from_civil, local_ms, parse_day, today_str, Project, RepeatCfg, Tag, Task,
    INBOX_PROJECT_ID, TODAY_TAG_ID,
};
use momentum_oplog::Action;
use momentum_store::Store;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::num::NonZeroU32;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "operation")]
pub enum Request {
    ListTasks {
        parent: Option<String>,
        project: Option<String>,
        tag: Option<String>,
        archived: bool,
        open: bool,
    },
    ShowTask {
        selector: String,
        subtask: bool,
    },
    CreateTask {
        title: String,
        parent: Option<String>,
        fields: TaskFields,
    },
    // A separate operation makes an older running desktop reject the request
    // instead of ignoring an unfamiliar field and creating a one-off task.
    CreateDailyRepeat {
        title: String,
        fields: TaskFields,
        every: NonZeroU32,
    },
    UpdateTask {
        selector: String,
        subtask: bool,
        fields: TaskFields,
    },
    DeleteTask {
        selector: String,
        subtask: bool,
    },
    Organization {
        kind: Organization,
        command: OrganizationRequest,
    },
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Organization {
    Project,
    Tag,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "operation")]
pub enum OrganizationRequest {
    List,
    Show {
        selector: String,
    },
    Create {
        title: String,
        color: Option<String>,
    },
    Update {
        selector: String,
        title: Option<String>,
        color: Option<String>,
    },
    Delete {
        selector: String,
        confirmed: bool,
    },
}

#[derive(Default, Serialize, Deserialize)]
pub struct TaskFields {
    pub title: Option<String>,
    pub project: Option<String>,
    pub notes: Option<String>,
    pub clear_notes: bool,
    pub estimate: Option<String>,
    pub clear_estimate: bool,
    pub due: Option<String>,
    pub at: Option<String>,
    pub clear_time: bool,
    pub clear_schedule: bool,
    pub remind_before: Option<u32>,
    pub clear_reminder: bool,
    pub tags: Vec<String>,
    pub remove_tags: Vec<String>,
    pub clear_tags: bool,
    pub done: Option<bool>,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Listed,
    Shown,
    Created,
    Changed,
    Unchanged,
    Deleted,
}

#[derive(Serialize, Deserialize)]
pub struct Response {
    pub status: Status,
    pub item: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeat: Option<RepeatSchedule>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepeatSchedule {
    pub cycle: String,
    pub every: u32,
    pub start_date: Option<String>,
    pub paused: bool,
}

impl Response {
    fn new(status: Status, item: impl Serialize) -> Self {
        Self {
            status,
            item: json!(item),
            repeat: None,
        }
    }

    fn with_repeat(mut self, store: &Store, task: &Task) -> Self {
        self.repeat = task
            .repeat_cfg_id
            .as_ref()
            .and_then(|id| store.state.task_repeat_cfg.entities.get(id))
            .map(|cfg| RepeatSchedule {
                cycle: cfg.repeat_cycle.clone(),
                every: cfg.repeat_every,
                start_date: cfg.start_date.clone(),
                paused: cfg.is_paused,
            });
        self
    }

    pub(crate) fn changed(&self) -> bool {
        matches!(self.status, Status::Created | Status::Changed | Status::Deleted)
    }
}

impl Engine {
    pub fn cli_crud(&self, request: Request) -> Result<Response, CoreError> {
        match request {
            Request::ListTasks {
                parent,
                project,
                tag,
                archived,
                open,
            } => list_tasks(&self.lock().store, parent, project, tag, archived, open),
            Request::ShowTask { selector, subtask } => {
                let owner = self.lock();
                let task = select_task(&owner.store, &selector, subtask, true)?;
                Ok(Response::new(Status::Shown, &task).with_repeat(&owner.store, &task))
            }
            Request::Organization {
                kind,
                command: OrganizationRequest::List,
            } => Ok(Response::new(
                Status::Listed,
                organization_items(&self.lock().store, kind),
            )),
            Request::Organization {
                kind,
                command: OrganizationRequest::Show { selector },
            } => {
                let owner = self.lock();
                let id = select_organization(&owner.store, kind, &selector)?;
                Ok(Response::new(Status::Shown, organization_item(&owner.store, kind, &id)))
            }
            mutation => self.try_edit_checked(|owner| mutate(owner, mutation)),
        }
    }
}

fn invalid(message: impl Into<String>) -> CoreError {
    CoreError::Invalid {
        message: message.into(),
    }
}

fn select<'a, T>(
    selector: &str,
    kind: &str,
    candidates: impl Iterator<Item = (&'a str, &'a str, T)>,
    name_first: bool,
) -> Result<T, CoreError> {
    if selector.trim().is_empty() {
        return Err(invalid(format!("a {kind} ID or name is required")));
    }
    let candidates: Vec<_> = candidates.collect();
    let folded = selector.to_lowercase();
    if let Some(index) = candidates.iter().position(|(id, _, _)| *id == selector) {
        return Ok(candidates.into_iter().nth(index).expect("known selector position").2);
    }
    let prefix = candidates.iter().any(|(id, _, _)| id.starts_with(selector));
    let exact_name = name_first && candidates.iter().any(|(_, name, _)| name.to_lowercase() == folded);
    let mut matched = candidates.into_iter().filter(|(id, title, _)| {
        if prefix {
            id.starts_with(selector)
        } else if exact_name {
            title.to_lowercase() == folded
        } else {
            title.to_lowercase().contains(&folded)
        }
    });
    let Some((first_id, _, first)) = matched.next() else {
        return Err(invalid(format!("no matching {kind}")));
    };
    let mut ids = matched.map(|(id, _, _)| id).peekable();
    if ids.peek().is_some() {
        let ids = std::iter::once(first_id).chain(ids).collect::<Vec<_>>().join(", ");
        return Err(invalid(format!("multiple {kind}s match; use an exact ID: {ids}")));
    }
    Ok(first)
}

fn select_task(store: &Store, selector: &str, subtask: bool, allow_archive: bool) -> Result<Task, CoreError> {
    let kind = if subtask { "subtask" } else { "task" };
    if selector.trim().is_empty() {
        return Err(invalid(format!("a {kind} ID or name is required")));
    }
    let check_kind = |task: &Task| {
        if task.parent_id.is_some() == subtask {
            Ok(())
        } else {
            Err(invalid(if subtask {
                "the selected ID is a top-level task"
            } else {
                "the selected ID is a subtask"
            }))
        }
    };
    if let Some(task) = store.state.task.entities.get(selector) {
        check_kind(task)?;
        return Ok(task.clone());
    }
    let archive = listing::archived_tasks(store);
    let all = || store.state.task.iter().chain(archive.iter());
    // Resolve ID prefixes across both task kinds and the archive before
    // considering titles. Otherwise delete could fall through to another task.
    let has_prefix = all().any(|task| task.id.starts_with(selector));
    let task = select(
        selector,
        kind,
        all()
            .filter(|task| has_prefix || task.parent_id.is_some() == subtask)
            .map(|task| (task.id.as_str(), task.title.as_str(), task)),
        false,
    )?;
    check_kind(task)?;
    if !allow_archive && !store.state.task.entities.contains_key(&task.id) {
        return Err(invalid("archived tasks are read-only"));
    }
    Ok(task.clone())
}

fn list_tasks(
    store: &Store,
    parent: Option<String>,
    project: Option<String>,
    tag: Option<String>,
    archived: bool,
    open: bool,
) -> Result<Response, CoreError> {
    if let Some(parent) = parent {
        let parent = select_task(store, &parent, false, true)?;
        let archived = (!store.state.task.entities.contains_key(&parent.id))
            .then(|| listing::archived_tasks(store))
            .unwrap_or_default();
        let tasks: Vec<_> = parent
            .sub_task_ids
            .iter()
            .filter_map(|id| {
                store
                    .state
                    .task
                    .entities
                    .get(id)
                    .or_else(|| archived.iter().find(|task| &task.id == id))
            })
            .map(task_summary)
            .collect();
        return Ok(Response::new(Status::Listed, tasks));
    }
    let project = project
        .as_deref()
        .map(|name| select_organization(store, Organization::Project, name))
        .transpose()?;
    let tag = tag
        .as_deref()
        .map(|name| select_organization(store, Organization::Tag, name))
        .transpose()?;
    let matches = |task: &&Task| {
        task.parent_id.is_none()
            && (!open || !task.is_done)
            && project.as_ref().is_none_or(|id| id == &task.project_id)
            && tag.as_ref().is_none_or(|id| task.tag_ids.contains(id))
    };
    let items = if archived {
        let mut tasks = listing::archived_tasks(store);
        tasks.sort_by(|a, b| b.done_on.cmp(&a.done_on).then_with(|| a.id.cmp(&b.id)));
        tasks.iter().filter(matches).map(task_summary).collect::<Vec<_>>()
    } else {
        store.state.task.iter().filter(matches).map(task_summary).collect()
    };
    Ok(Response::new(Status::Listed, items))
}

// Lists contain identity and scheduling metadata. Use show for full note and attachment data.
fn task_summary(task: &Task) -> Value {
    json!({
        "id": task.id,
        "title": task.title,
        "projectId": task.project_id,
        "parentId": task.parent_id,
        "subTaskIds": task.sub_task_ids,
        "tagIds": task.tag_ids,
        "isDone": task.is_done,
        "dueDay": task.due_day,
        "dueWithTime": task.due_with_time,
        "remindAt": task.remind_at,
        "timeEstimate": task.time_estimate,
    })
}

fn select_organization(store: &Store, kind: Organization, selector: &str) -> Result<String, CoreError> {
    match kind {
        Organization::Project => select(
            selector,
            "project",
            store
                .state
                .project
                .iter()
                .map(|p| (p.id.as_str(), p.title.as_str(), p.id.clone())),
            true,
        ),
        Organization::Tag => {
            let selector = if store.state.tag.entities.contains_key(selector) {
                selector
            } else {
                selector.strip_prefix('#').unwrap_or(selector)
            };
            if selector == TODAY_TAG_ID {
                return Err(invalid("the virtual Today tag is managed automatically"));
            }
            select(
                selector,
                "tag",
                store
                    .state
                    .tag
                    .iter()
                    .filter(|t| t.id != TODAY_TAG_ID)
                    .map(|t| (t.id.as_str(), t.title.as_str(), t.id.clone())),
                true,
            )
        }
    }
}

fn organization_items(store: &Store, kind: Organization) -> Value {
    match kind {
        Organization::Project => json!(store.state.project.iter().collect::<Vec<_>>()),
        Organization::Tag => json!(store
            .state
            .tag
            .iter()
            .filter(|t| t.id != TODAY_TAG_ID)
            .collect::<Vec<_>>()),
    }
}

fn organization_item(store: &Store, kind: Organization, id: &str) -> Value {
    match kind {
        Organization::Project => json!(store.state.project.entities.get(id)),
        Organization::Tag => json!(store.state.tag.entities.get(id)),
    }
}

fn organization_summary(store: &Store, kind: Organization, id: &str) -> Value {
    match kind {
        Organization::Project => {
            let project = &store.state.project.entities[id];
            json!({ "id": id, "title": project.title, "color": project.color() })
        }
        Organization::Tag => {
            let tag = &store.state.tag.entities[id];
            json!({ "id": id, "title": tag.title, "color": tag.color.as_deref().or_else(|| tag.theme["primary"].as_str()) })
        }
    }
}

fn nonempty_title(value: &str) -> Result<&str, CoreError> {
    let value = value.trim();
    if value.is_empty() {
        Err(invalid("a nonempty title is required"))
    } else {
        Ok(value)
    }
}

fn validate_color(color: &Option<String>) -> Result<(), CoreError> {
    if let Some(color) = color {
        if !color
            .strip_prefix('#')
            .is_some_and(|digits| digits.len() == 6 && digits.bytes().all(|c| c.is_ascii_hexdigit()))
        {
            return Err(invalid("color must be in #rrggbb format"));
        }
    }
    Ok(())
}

fn organization_mutation(
    owner: &mut Inner,
    kind: Organization,
    command: OrganizationRequest,
) -> Result<Response, CoreError> {
    let (status, id) = match command {
        OrganizationRequest::Create { title, color } => {
            let title = nonempty_title(&title)?;
            validate_color(&color)?;
            let id = match kind {
                Organization::Project => {
                    let mut project = Project::new(title);
                    if let Some(color) = color {
                        project.theme["primary"] = json!(color);
                    }
                    let id = project.id.clone();
                    owner.dispatch(Action::AddProject { project });
                    id
                }
                Organization::Tag => {
                    unique_tag_title(&owner.store, title, None)?;
                    let mut tag = Tag::new(title);
                    if let Some(color) = color {
                        tag.theme["primary"] = json!(color);
                        tag.color = Some(color);
                    }
                    let id = tag.id.clone();
                    owner.dispatch(Action::AddTag { tag });
                    id
                }
            };
            (Status::Created, id)
        }
        OrganizationRequest::Update { selector, title, color } => {
            let id = select_organization(&owner.store, kind, &selector)?;
            validate_color(&color)?;
            let title = title.as_deref().map(nonempty_title).transpose()?.unwrap_or("");
            let result = match kind {
                Organization::Project => owner.update_project(id.clone(), title.into(), color),
                Organization::Tag => {
                    if !title.is_empty() {
                        unique_tag_title(&owner.store, title, Some(&id))?;
                    }
                    owner.update_tag(id.clone(), title.into(), color)
                }
            };
            (
                if result.changed {
                    Status::Changed
                } else {
                    Status::Unchanged
                },
                id,
            )
        }
        OrganizationRequest::Delete { selector, confirmed } => {
            let id = select_organization(&owner.store, kind, &selector)?;
            let item = organization_summary(&owner.store, kind, &id);
            match kind {
                Organization::Project => {
                    if id == INBOX_PROJECT_ID {
                        return Err(invalid("Inbox cannot be deleted"));
                    }
                    if !confirmed {
                        return Err(invalid(
                            "project deletion also deletes its tasks; pass --yes to confirm",
                        ));
                    }
                    owner.delete_project(id);
                }
                Organization::Tag => {
                    owner.delete_tag(id);
                }
            }
            return Ok(Response::new(Status::Deleted, item));
        }
        _ => unreachable!("reads are handled by the engine before staging"),
    };
    Ok(Response::new(status, organization_summary(&owner.store, kind, &id)))
}

fn unique_tag_title(store: &Store, title: &str, except: Option<&str>) -> Result<(), CoreError> {
    if title.starts_with('#') {
        return Err(invalid("use a tag name without the # prefix"));
    }
    let folded = title.to_lowercase();
    if store
        .state
        .tag
        .iter()
        .any(|tag| Some(tag.id.as_str()) != except && tag.title.to_lowercase() == folded)
    {
        return Err(invalid("a tag with this name already exists"));
    }
    Ok(())
}

fn mutate(owner: &mut Inner, request: Request) -> Result<Response, CoreError> {
    match request {
        Request::Organization { kind, command } => organization_mutation(owner, kind, command),
        Request::CreateTask { title, parent, fields } => create_task(owner, title, parent, fields, None),
        Request::CreateDailyRepeat { title, fields, every } => create_task(owner, title, None, fields, Some(every)),
        Request::UpdateTask {
            selector,
            subtask,
            fields,
        } => {
            let task = select_task(&owner.store, &selector, subtask, false)?;
            let (task, changed) = apply_task_fields(owner, task, fields)?;
            Ok(Response::new(
                if changed { Status::Changed } else { Status::Unchanged },
                task_summary(&task),
            ))
        }
        Request::DeleteTask { selector, subtask } => {
            let task = select_task(&owner.store, &selector, subtask, false)?;
            if let Some(actions) = owner.delete_task(&task.id) {
                owner.push_undo(actions);
            }
            Ok(Response::new(Status::Deleted, task_summary(&task)))
        }
        _ => unreachable!("reads are handled by the engine before staging"),
    }
}

fn create_task(
    owner: &mut Inner,
    title: String,
    parent: Option<String>,
    mut fields: TaskFields,
    every: Option<NonZeroU32>,
) -> Result<Response, CoreError> {
    let title = nonempty_title(&title)?;
    let parent = parent
        .as_deref()
        .map(|name| select_task(&owner.store, name, false, false))
        .transpose()?;
    let project = match parent.as_ref() {
        Some(task) => task.project_id.clone(),
        None => match fields.project.take() {
            Some(project) => {
                let id = select_organization(&owner.store, Organization::Project, &project)?;
                if owner.store.state.project.entities[&id].is_archived {
                    return Err(invalid("cannot create a task in an archived project"));
                }
                id
            }
            None => INBOX_PROJECT_ID.into(),
        },
    };
    if fields.project.is_some() {
        return Err(invalid("a subtask inherits its parent's project"));
    }
    let task = Task::new(title, &project);
    let id = task.id.clone();
    let changes = task_changes(&owner.store, &task, &fields)?;
    // Create the complete task in one action. In particular, its tag
    // ordering must follow AddTask semantics, just like a native draft.
    let mut value = json!(task);
    value.as_object_mut().expect("Task is an object").extend(changes);
    let task = serde_json::from_value(value).map_err(|error| invalid(error.to_string()))?;
    let repeat = every.map(|every| daily_repeat(&task, &fields, every)).transpose()?;
    if let Some(parent) = parent {
        owner.dispatch(Action::AddSubTask {
            task,
            parent_id: parent.id,
        });
    } else {
        owner.dispatch(Action::AddTask { task, bottom: true });
    }
    if let Some(cfg) = repeat {
        owner.dispatch(Action::AddRepeatCfg {
            task_id: id.clone(),
            cfg,
        });
    }
    let task = owner.task(&id).expect("just inserted");
    Ok(Response::new(Status::Created, task_summary(&task)).with_repeat(&owner.store, &task))
}

fn daily_repeat(task: &Task, fields: &TaskFields, every: NonZeroU32) -> Result<RepeatCfg, CoreError> {
    if fields.at.is_some() || fields.remind_before.is_some() {
        return Err(invalid("a daily repeat requires a date without a time or notification"));
    }
    let day = task
        .due_day
        .clone()
        .ok_or_else(|| invalid("a daily repeat needs --due"))?;
    let mut cfg = RepeatCfg::for_task(task);
    cfg.repeat_cycle = "DAILY".into();
    cfg.repeat_every = every.get();
    // The saved task is already the first occurrence, even when its due date
    // is in the future. Native clients should only generate subsequent dates.
    cfg.last_task_creation_day = Some(day);
    Ok(cfg)
}

fn task_changes(store: &Store, task: &Task, fields: &TaskFields) -> Result<Map<String, Value>, CoreError> {
    let mut changes = Map::new();
    if let Some(title) = fields.title.as_deref().map(nonempty_title).transpose()? {
        if title != task.title {
            changes.insert("title".into(), json!(title));
        }
    }
    if let Some(notes) = fields.notes.as_deref().or(fields.clear_notes.then_some("")) {
        if notes.len() > crate::ipc::MAX_NOTE_BYTES {
            return Err(invalid("notes exceed the 1 MiB input limit"));
        }
        if notes != task.notes.as_deref().unwrap_or_default() {
            changes.insert("notes".into(), json!(notes));
        }
    }
    let estimate = fields
        .estimate
        .as_deref()
        .map(|value| text::parse_estimate(value).ok_or_else(|| invalid("use an estimate such as '45m' or '1h 30m'")))
        .transpose()?
        .or(fields.clear_estimate.then_some(0.0));
    if let Some(estimate) = estimate.filter(|value| *value != task.time_estimate) {
        changes.insert("timeEstimate".into(), json!(estimate));
    }
    update_schedule(task, fields, &mut changes)?;
    update_tags(store, task, fields, &mut changes)?;
    Ok(changes)
}

fn apply_task_fields(owner: &mut Inner, task: Task, fields: TaskFields) -> Result<(Task, bool), CoreError> {
    let changes = task_changes(&owner.store, &task, &fields)?;
    let mut changed = !changes.is_empty();
    if let Some(name) = fields.project {
        if task.parent_id.is_some() {
            return Err(invalid("move the parent task to change a subtask's project"));
        }
        let id = select_organization(&owner.store, Organization::Project, &name)?;
        if id != task.project_id && owner.store.state.project.entities[&id].is_archived {
            return Err(invalid("cannot move a task into an archived project"));
        }
        changed |= owner.move_to_project(vec![task.id.clone()], id).changed;
    }
    if !changes.is_empty() {
        owner.update_task(&task.id, changes);
    }
    if let Some(done) = fields.done.filter(|done| *done != task.is_done) {
        changed |= if done {
            owner.set_done(task.id.clone(), true).changed
        } else {
            owner.reopen_tasks(vec![task.id.clone()]).changed
        };
    }
    let current = owner
        .task(&task.id)
        .or_else(|| {
            listing::archived_tasks(&owner.store)
                .into_iter()
                .find(|candidate| candidate.id == task.id)
        })
        .ok_or_else(|| invalid("could not read the updated task"))?;
    Ok((current, changed))
}

fn update_tags(
    store: &Store,
    task: &Task,
    fields: &TaskFields,
    changes: &mut Map<String, Value>,
) -> Result<(), CoreError> {
    if fields.tags.is_empty() && fields.remove_tags.is_empty() && !fields.clear_tags {
        return Ok(());
    }
    let mut ids = if fields.clear_tags {
        vec![]
    } else {
        task.tag_ids.clone()
    };
    for selector in &fields.remove_tags {
        let id = select_organization(store, Organization::Tag, selector)?;
        ids.retain(|existing| *existing != id);
    }
    for selector in &fields.tags {
        let id = select_organization(store, Organization::Tag, selector)?;
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    if ids != task.tag_ids {
        changes.insert("tagIds".into(), json!(ids));
    }
    Ok(())
}

fn update_schedule(task: &Task, fields: &TaskFields, changes: &mut Map<String, Value>) -> Result<(), CoreError> {
    let mut day = task.due_day.clone();
    let mut time = task.due_with_time;
    let mut reminder = task.remind_at;
    if fields.clear_schedule {
        (day, time, reminder) = (None, None, None);
    } else if fields.due.is_some() || fields.at.is_some() || fields.clear_time {
        let date = fields.due.clone().or_else(|| task.plan_day());
        if let Some(date) = fields.due.as_deref() {
            validate_day(date)?;
        }
        let existing_clock = time.map(text::clock_time);
        let clock = if fields.clear_time {
            None
        } else if let Some(clock) = &fields.at {
            Some(text::parse_time(clock).ok_or_else(|| invalid("use a valid local time such as 14:30"))?)
        } else {
            existing_clock
        };
        if let Some(clock) = clock {
            let date = date.unwrap_or_else(today_str);
            if time.is_none_or(|timestamp| day_of_ms(timestamp) != date) || existing_clock != Some(clock) {
                time = Some(
                    local_ms(&date, clock.hour, clock.minute)
                        .ok_or_else(|| invalid("the scheduled date and time are out of range"))?,
                );
            }
            day = None;
        } else {
            day = date;
            time = None;
        }
        reminder = match (task.due_with_time, time, reminder) {
            (Some(old), Some(new), Some(at)) if old != new => Some(
                new.saturating_add(at.saturating_sub(old))
                    .saturating_sub(old.saturating_sub(at)),
            ),
            (_, Some(_), existing) => existing,
            _ => None,
        };
    }
    if fields.clear_reminder {
        reminder = None;
    }
    if let Some(minutes) = fields.remind_before {
        let time = time.ok_or_else(|| invalid("a reminder needs a scheduled time; use --at"))?;
        reminder = Some(time.saturating_sub(u64::from(minutes) * 60_000));
    }
    if day != task.due_day {
        changes.insert("dueDay".into(), json!(day));
    }
    if time != task.due_with_time {
        changes.insert("dueWithTime".into(), json!(time));
    }
    if reminder != task.remind_at {
        changes.insert("remindAt".into(), json!(reminder));
    }
    Ok(())
}

pub fn validate_day(day: &str) -> Result<(), CoreError> {
    let valid = parse_day(day).is_some_and(|(year, month, date)| {
        (1..=9999).contains(&year)
            && (1..=12).contains(&month)
            && (1..=31).contains(&date)
            && day_str(days_from_civil(year, month, date)) == day
    });
    if valid {
        Ok(())
    } else {
        Err(invalid("expected a valid date in YYYY-MM-DD format"))
    }
}
