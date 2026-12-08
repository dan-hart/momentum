// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dan Hart

use clap::{Args, Subcommand};
use momentum_core::crud::{Organization, OrganizationRequest, Request, Status, TaskFields};
use momentum_core::ipc;
use serde_json::Value;
use std::{io::Write, num::NonZeroU32, path::Path};

#[derive(Subcommand)]
pub(crate) enum TaskCommand {
    /// Create a top-level task
    #[command(
        after_help = "Examples\n  mo task create 'Draft outline' --project Studio --tag review\n  mo task create 'Review contract' --due 2030-03-01 --at 14:30 --remind-before 15\n  mo task create 'Review access' --due 2030-03-01 --repeat-every-days 15"
    )]
    Create {
        /// Title of the new task
        title: String,
        /// Existing project name or ID (default Inbox)
        #[arg(long)]
        project: Option<String>,
        /// Repeat every N calendar days (N > 0). Requires --due and conflicts with --at and --remind-before
        #[arg(long, value_name = "DAYS", requires = "due", conflicts_with_all = ["at", "remind_before"])]
        repeat_every_days: Option<NonZeroU32>,
        #[command(flatten)]
        fields: EditableFields,
    },
    /// List current top-level tasks, including completed tasks
    #[command(
        after_help = "Examples\n  mo task list --project Studio --open\n  mo task list --tag review --json\n  mo task list --archived"
    )]
    List {
        /// Limit results to an existing project
        #[arg(long)]
        project: Option<String>,
        /// Limit results to an existing tag
        #[arg(long)]
        tag: Option<String>,
        /// List archived tasks
        #[arg(long, conflicts_with = "open")]
        archived: bool,
        /// List incomplete tasks only
        #[arg(long)]
        open: bool,
    },
    /// Show a current or archived task and its repeat schedule, if present
    #[command(after_help = "Examples\n  mo task show 'Draft outline'\n  mo task show 01a0835a --json")]
    Show {
        #[command(flatten)]
        target: TaskSelector,
    },
    /// Change selected fields of a current task
    #[command(
        after_help = "Examples\n  mo task update 'Draft outline' --title 'Revised outline' --tag review\n  mo task update 'Draft outline' --project Studio --clear-reminder\n  mo task update 'Draft outline' --done"
    )]
    Update {
        #[command(flatten)]
        target: TaskSelector,
        /// Move the task and its subtasks to this project
        #[arg(long)]
        project: Option<String>,
        #[command(flatten)]
        fields: UpdateFields,
    },
    /// Delete a task and its subtasks immediately
    #[command(after_help = "Examples\n  mo task show 'Old draft' --json\n  mo task delete 01a0835a")]
    Delete {
        #[command(flatten)]
        target: TaskSelector,
    },
}

#[derive(Subcommand)]
pub(crate) enum SubtaskCommand {
    /// Create a child of an existing top-level task
    #[command(
        after_help = "Examples\n  mo subtask create 'Draft outline' 'Check sources'\n  mo subtask create 01a0835a 'Read notes' --estimate 20m"
    )]
    Create {
        /// Parent task ID, unique ID prefix, or unique title fragment
        parent: String,
        /// Title of the new subtask
        title: String,
        #[command(flatten)]
        fields: EditableFields,
    },
    /// List the subtasks in their parent task's order
    #[command(after_help = "Examples\n  mo subtask list 'Draft outline'\n  mo subtask list 01a0835a --json")]
    List {
        /// Parent task ID, unique ID prefix, or unique title fragment
        parent: String,
    },
    /// Show a subtask, including archived subtasks
    #[command(after_help = "Examples\n  mo subtask show 'Check sources'\n  mo subtask show 01a0835a --json")]
    Show {
        #[command(flatten)]
        target: TaskSelector,
    },
    /// Change selected fields of a current subtask
    #[command(
        after_help = "Examples\n  mo subtask update 'Check sources' --notes 'Check the bibliography too'\n  mo subtask update 01a0835a --done"
    )]
    Update {
        #[command(flatten)]
        target: TaskSelector,
        #[command(flatten)]
        fields: UpdateFields,
    },
    /// Delete a subtask immediately
    #[command(after_help = "Examples\n  mo subtask show 'Check sources' --json\n  mo subtask delete 01a0835a")]
    Delete {
        #[command(flatten)]
        target: TaskSelector,
    },
}

#[derive(Args)]
pub(crate) struct TaskSelector {
    /// Exact ID, unique case-sensitive ID prefix, or unique case-insensitive title fragment
    #[arg(value_name = "TASK")]
    selector: String,
}

#[derive(Args)]
pub(crate) struct EditableFields {
    /// Set the entire note text
    #[arg(long, value_name = "TEXT", allow_hyphen_values = true)]
    notes: Option<String>,
    /// Set the estimate, for example 45m or "1h 30m"
    #[arg(long, value_name = "DURATION")]
    estimate: Option<String>,
    /// Schedule for a local calendar date
    #[arg(long, value_name = "YYYY-MM-DD")]
    due: Option<String>,
    /// Set a local time on the scheduled day, or today if unscheduled
    #[arg(long, value_name = "HH:MM")]
    at: Option<String>,
    /// Set a reminder this many minutes before the scheduled time
    #[arg(long, value_name = "MINUTES")]
    remind_before: Option<u32>,
    /// Add an existing tag by name or ID (repeatable)
    #[arg(long = "tag", value_name = "TAG")]
    tags: Vec<String>,
}

#[derive(Args)]
pub(crate) struct UpdateFields {
    /// Set a new title
    #[arg(long)]
    title: Option<String>,
    #[command(flatten)]
    fields: EditableFields,
    /// Remove the note
    #[arg(long, conflicts_with = "notes")]
    clear_notes: bool,
    /// Remove the estimate
    #[arg(long, conflicts_with = "estimate")]
    clear_estimate: bool,
    /// Keep the date and remove the time and reminder
    #[arg(long, conflicts_with_all = ["at", "remind_before", "clear_schedule"])]
    clear_time: bool,
    /// Remove the planned date, time and reminder
    #[arg(long, conflicts_with_all = ["due", "at", "remind_before"])]
    clear_schedule: bool,
    /// Remove the reminder and keep the schedule
    #[arg(long, conflicts_with = "remind_before")]
    clear_reminder: bool,
    /// Remove an existing tag by name or ID (repeatable)
    #[arg(long = "remove-tag", value_name = "TAG")]
    remove_tags: Vec<String>,
    /// Remove all current tags before applying any --tag options
    #[arg(long)]
    clear_tags: bool,
    /// Mark complete
    #[arg(long, conflicts_with = "undone")]
    done: bool,
    /// Reopen the task
    #[arg(long)]
    undone: bool,
}

impl From<EditableFields> for TaskFields {
    fn from(fields: EditableFields) -> Self {
        Self {
            notes: fields.notes,
            estimate: fields.estimate,
            due: fields.due,
            at: fields.at,
            remind_before: fields.remind_before,
            tags: fields.tags,
            ..Self::default()
        }
    }
}

impl From<UpdateFields> for TaskFields {
    fn from(fields: UpdateFields) -> Self {
        Self {
            title: fields.title,
            clear_notes: fields.clear_notes,
            clear_estimate: fields.clear_estimate,
            clear_time: fields.clear_time,
            clear_schedule: fields.clear_schedule,
            clear_reminder: fields.clear_reminder,
            remove_tags: fields.remove_tags,
            clear_tags: fields.clear_tags,
            done: if fields.done {
                Some(true)
            } else if fields.undone {
                Some(false)
            } else {
                None
            },
            ..fields.fields.into()
        }
    }
}

impl From<TaskCommand> for Request {
    fn from(command: TaskCommand) -> Self {
        match command {
            TaskCommand::Create {
                title,
                project,
                repeat_every_days,
                fields,
            } => {
                let fields = TaskFields {
                    project,
                    ..fields.into()
                };
                match repeat_every_days {
                    Some(every) => Self::CreateDailyRepeat { title, fields, every },
                    None => Self::CreateTask {
                        title,
                        parent: None,
                        fields,
                    },
                }
            }
            TaskCommand::List {
                project,
                tag,
                archived,
                open,
            } => Self::ListTasks {
                parent: None,
                project,
                tag,
                archived,
                open,
            },
            TaskCommand::Show { target } => Self::ShowTask {
                selector: target.selector,
                subtask: false,
            },
            TaskCommand::Update {
                target,
                project,
                fields,
            } => Self::UpdateTask {
                selector: target.selector,
                subtask: false,
                fields: TaskFields {
                    project,
                    ..fields.into()
                },
            },
            TaskCommand::Delete { target } => Self::DeleteTask {
                selector: target.selector,
                subtask: false,
            },
        }
    }
}

impl From<SubtaskCommand> for Request {
    fn from(command: SubtaskCommand) -> Self {
        match command {
            SubtaskCommand::Create { parent, title, fields } => Self::CreateTask {
                title,
                parent: Some(parent),
                fields: fields.into(),
            },
            SubtaskCommand::List { parent } => Self::ListTasks {
                parent: Some(parent),
                project: None,
                tag: None,
                archived: false,
                open: false,
            },
            SubtaskCommand::Show { target } => Self::ShowTask {
                selector: target.selector,
                subtask: true,
            },
            SubtaskCommand::Update { target, fields } => Self::UpdateTask {
                selector: target.selector,
                subtask: true,
                fields: fields.into(),
            },
            SubtaskCommand::Delete { target } => Self::DeleteTask {
                selector: target.selector,
                subtask: true,
            },
        }
    }
}

#[derive(Subcommand)]
pub(crate) enum ProjectCommand {
    /// Create a project
    #[command(
        after_help = "Examples\n  mo project create Studio --color '#287a56'\n  mo project create 'Home projects' --json"
    )]
    Create(NewOrganization),
    /// List projects, including archived projects
    #[command(after_help = "Examples\n  mo project list\n  mo project list --json")]
    List,
    /// Show a project and its stored task IDs
    #[command(after_help = "Examples\n  mo project show Studio\n  mo project show INBOX_PROJECT --json")]
    Show(OrganizationSelector),
    /// Rename or recolor a project
    #[command(
        after_help = "Examples\n  mo project update Studio --title 'Studio Team'\n  mo project update Studio --color '#287a56'"
    )]
    Update(EditOrganization),
    /// Delete a project and its tasks (requires --yes)
    #[command(after_help = "Examples\n  mo task list --project Studio\n  mo project delete Studio --yes")]
    Delete {
        #[command(flatten)]
        target: OrganizationSelector,
        /// Confirm deletion of the project and its current and archived tasks
        #[arg(long, required = true)]
        yes: bool,
    },
}

#[derive(Subcommand)]
pub(crate) enum TagCommand {
    /// Create a tag with a unique name
    #[command(after_help = "Examples\n  mo tag create review --color '#2266aa'\n  mo tag create 'next action' --json")]
    Create(NewOrganization),
    /// List tags
    #[command(after_help = "Examples\n  mo tag list\n  mo tag list --json")]
    List,
    /// Show a tag and its stored task IDs
    #[command(after_help = "Examples\n  mo tag show review\n  mo tag show '#review' --json")]
    Show(OrganizationSelector),
    /// Rename or recolor a tag
    #[command(after_help = "Examples\n  mo tag update review --title ready\n  mo tag update ready --color '#2266aa'")]
    Update(EditOrganization),
    /// Delete a tag and preserve its tasks
    #[command(after_help = "Examples\n  mo tag show ready\n  mo tag delete ready")]
    Delete(OrganizationSelector),
}

#[derive(Args)]
pub(crate) struct OrganizationSelector {
    /// Exact ID, unique ID prefix, exact name, or unique name fragment
    selector: String,
}

#[derive(Args)]
pub(crate) struct NewOrganization {
    /// Name of the new item
    title: String,
    /// Set the color using quoted '#rrggbb'
    #[arg(long)]
    color: Option<String>,
}

#[derive(Args)]
pub(crate) struct EditOrganization {
    #[command(flatten)]
    target: OrganizationSelector,
    /// Set a new name
    #[arg(long)]
    title: Option<String>,
    /// Set the color using quoted '#rrggbb'
    #[arg(long)]
    color: Option<String>,
}

impl From<NewOrganization> for OrganizationRequest {
    fn from(item: NewOrganization) -> Self {
        Self::Create {
            title: item.title,
            color: item.color,
        }
    }
}

impl From<EditOrganization> for OrganizationRequest {
    fn from(item: EditOrganization) -> Self {
        Self::Update {
            selector: item.target.selector,
            title: item.title,
            color: item.color,
        }
    }
}

impl From<ProjectCommand> for Request {
    fn from(command: ProjectCommand) -> Self {
        let command = match command {
            ProjectCommand::Create(item) => item.into(),
            ProjectCommand::List => OrganizationRequest::List,
            ProjectCommand::Show(item) => OrganizationRequest::Show {
                selector: item.selector,
            },
            ProjectCommand::Update(item) => item.into(),
            ProjectCommand::Delete { target, yes } => OrganizationRequest::Delete {
                selector: target.selector,
                confirmed: yes,
            },
        };
        Self::Organization {
            kind: Organization::Project,
            command,
        }
    }
}

impl From<TagCommand> for Request {
    fn from(command: TagCommand) -> Self {
        let command = match command {
            TagCommand::Create(item) => item.into(),
            TagCommand::List => OrganizationRequest::List,
            TagCommand::Show(item) => OrganizationRequest::Show {
                selector: item.selector,
            },
            TagCommand::Update(item) => item.into(),
            TagCommand::Delete(item) => OrganizationRequest::Delete {
                selector: item.selector,
                confirmed: true,
            },
        };
        Self::Organization {
            kind: Organization::Tag,
            command,
        }
    }
}

pub(crate) fn run(request: Request, dir: &Path, json: bool, out: &mut dyn Write) -> Result<(), String> {
    let reply = super::execute_checked(dir, request, ipc::forward_crud, |engine, request| {
        engine.cli_crud(request).map_err(|error| error.to_string())
    })?;
    if json {
        let result = if reply.status == Status::Listed {
            serde_json::to_string_pretty(&reply.item)
        } else {
            serde_json::to_string_pretty(&reply)
        };
        return writeln!(out, "{}", result.map_err(|error| error.to_string())?).map_err(|error| error.to_string());
    }
    let result = match reply.status {
        Status::Listed => {
            let items = reply.item.as_array().ok_or("invalid list reply")?;
            if items.is_empty() {
                writeln!(out, "Nothing here.")
            } else {
                items.iter().try_for_each(|item| print_item(out, item))
            }
        }
        Status::Shown => print_detail(out, &reply.item),
        status => {
            let label = match status {
                Status::Created => "Created",
                Status::Changed => "Updated",
                Status::Unchanged => "Unchanged",
                Status::Deleted => "Deleted",
                _ => unreachable!(),
            };
            write!(out, "{label} ").and_then(|_| print_item(out, &reply.item))
        }
    };
    result.map_err(|error| error.to_string())?;
    if let Some(repeat) = reply.repeat {
        let cycle = match repeat.cycle.as_str() {
            "DAILY" => "day(s)",
            "WEEKLY" => "week(s)",
            "MONTHLY" => "month(s)",
            "YEARLY" => "year(s)",
            _ => "cycle(s)",
        };
        let paused = if repeat.paused { " (paused)" } else { "" };
        let start = repeat.start_date.map_or_else(String::new, |day| format!(" from {day}"));
        writeln!(out, "Repeat: every {} {cycle}{start}{paused}", repeat.every).map_err(|error| error.to_string())?;
    }
    Ok(())
}

fn print_item(out: &mut dyn Write, item: &Value) -> std::io::Result<()> {
    let id = item["id"].as_str().unwrap_or_default();
    let title = item["title"].as_str().unwrap_or_default();
    if let Some(done) = item["isDone"].as_bool().filter(|_| item.get("projectId").is_some()) {
        writeln!(out, "[{}] {id}  {title}", if done { "x" } else { " " })
    } else {
        writeln!(out, "{id}  {title}")
    }
}

fn print_detail(out: &mut dyn Write, item: &Value) -> std::io::Result<()> {
    print_item(out, item)?;
    if item.get("projectId").is_some() {
        let task: momentum_model::Task = serde_json::from_value(item.clone()).map_err(std::io::Error::other)?;
        writeln!(out, "Project: {}", task.project_id)?;
        if let Some(id) = &task.parent_id {
            writeln!(out, "Parent: {id}")?;
        }
        if let Some(day) = task.plan_day() {
            if let Some(timestamp) = task.due_with_time {
                let (hour, minute) = momentum_model::time_of_ms(timestamp);
                writeln!(out, "Due: {day} {hour:02}:{minute:02}")?;
            } else {
                writeln!(out, "Due: {day}")?;
            }
        }
        if let (Some(due), Some(reminder)) = (task.due_with_time, task.remind_at) {
            let (hour, minute) = momentum_model::time_of_ms(reminder);
            let day = momentum_model::day_of_ms(reminder);
            if due == reminder {
                writeln!(out, "Reminder: at due time")?;
            } else {
                writeln!(out, "Reminder: {day} {hour:02}:{minute:02}")?;
            }
        }
        if task.time_estimate > 0.0 {
            writeln!(out, "Estimate: {}", momentum_core::format_estimate(task.time_estimate))?;
        }
        if !task.tag_ids.is_empty() {
            writeln!(out, "Tags: {}", task.tag_ids.join(", "))?;
        }
        if !task.sub_task_ids.is_empty() {
            writeln!(out, "Subtasks: {}", task.sub_task_ids.join(", "))?;
        }
        if let Some(notes) = task.notes.filter(|text| !text.is_empty()) {
            writeln!(out, "\nNotes\n{notes}")?;
        }
    } else {
        if let Some(color) = item["color"].as_str().or_else(|| item["theme"]["primary"].as_str()) {
            writeln!(out, "Color: {color}")?;
        }
        if let Some(tasks) = item["taskIds"].as_array().filter(|tasks| !tasks.is_empty()) {
            let ids: Vec<_> = tasks.iter().filter_map(Value::as_str).collect();
            writeln!(out, "Tasks: {}", ids.join(", "))?;
        }
    }
    Ok(())
}
