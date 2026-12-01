// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dan Hart
//! Read-only calendar summaries over task records already retained by the store.
use crate::listing::archived_tasks;
use momentum_model::{
    day_from_days, day_number, day_of_ms, day_str, days_from_civil, days_in_month, time_of_ms, weekday,
};
use momentum_store::Store;
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "ffi", derive(uniffi::Enum))]
pub enum AccomplishmentPeriod {
    Day,
    Week,
    Month,
    Year,
    AllTime,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ffi", derive(uniffi::Record))]
pub struct Accomplishments {
    pub start_day: String,
    pub end_day: String,
    pub time_buckets: Vec<AccomplishmentBucket>,
    pub projects: Vec<AccomplishmentProject>,
    pub tasks: Vec<AccomplishmentTask>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ffi", derive(uniffi::Record))]
pub struct AccomplishmentBucket {
    pub start_day: String,
    pub end_day: String,
    /// Present for the four six-hour bins of the local day.
    pub start_hour: Option<u8>,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ffi", derive(uniffi::Record))]
pub struct AccomplishmentProject {
    pub id: String,
    /// Empty if the task's project no longer has a name in the current store.
    pub name: String,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg_attr(feature = "ffi", derive(uniffi::Record))]
pub struct AccomplishmentTask {
    pub id: String,
    pub title: String,
    pub project_id: String,
    pub finished_day: String,
    pub finished_at: u64,
    pub bucket_index: u32,
    pub parent_id: Option<String>,
}

struct Bucket {
    start: i64,
    end: i64,
    hour: Option<u8>,
}

impl Bucket {
    fn days(start: i64, end: i64) -> Self {
        Self { start, end, hour: None }
    }
}

fn month_days(year: i64, month: u32) -> Bucket {
    Bucket::days(
        days_from_civil(year, month, 1),
        days_from_civil(year, month, days_in_month(year, month)),
    )
}

fn buckets(period: AccomplishmentPeriod, today: i64, offset: i32, week_start: u8, first: i64) -> Vec<Bucket> {
    let offset = i64::from(offset.min(0));
    let earliest = days_from_civil(1, 1, 1);
    let (year, month, _) = day_from_days(today);
    match period {
        AccomplishmentPeriod::Day => {
            let day = (today + offset).max(earliest);
            [0, 6, 12, 18]
                .into_iter()
                .map(|hour| Bucket {
                    start: day,
                    end: day,
                    hour: Some(hour),
                })
                .collect()
        }
        AccomplishmentPeriod::Week => {
            // The caller supplies ISO weekday numbering. The model uses Sunday = 0.
            let week_start = if (1..=7).contains(&week_start) {
                week_start % 7
            } else {
                1
            };
            let days_since_start = (i64::from(weekday(today)) - i64::from(week_start)).rem_euclid(7);
            let start = (today - days_since_start + offset * 7).max(earliest);
            (0..7).map(|day| Bucket::days(start + day, start + day)).collect()
        }
        AccomplishmentPeriod::Month => {
            let month_index = (year * 12 + i64::from(month) - 1 + offset).max(12);
            let month = month_days(month_index / 12, (month_index % 12 + 1) as u32);
            (month.start..=month.end)
                .step_by(7)
                .map(|start| Bucket::days(start, (start + 6).min(month.end)))
                .collect()
        }
        AccomplishmentPeriod::Year => {
            let year = (year + offset).max(1);
            (1..=12).map(|month| month_days(year, month)).collect()
        }
        AccomplishmentPeriod::AllTime => (day_from_days(first).0..=year)
            .map(|year| Bucket::days(days_from_civil(year, 1, 1), days_from_civil(year, 12, 31)))
            .collect(),
    }
}

pub(crate) fn query(
    store: &Store,
    period: AccomplishmentPeriod,
    offset: i32,
    week_start: u8,
    now: u64,
) -> Accomplishments {
    let today = day_number(&day_of_ms(now)).expect("the model produces a local calendar date");
    let archived = archived_tasks(store);
    let mut seen = HashSet::new();
    let dated: Vec<_> = store
        .state
        .task
        .entities
        .values()
        .chain(&archived)
        // Live data takes precedence over stale archived copies, including when open.
        .filter(|task| seen.insert(task.id.as_str()) && task.is_done)
        .filter_map(|task| {
            let finished_at = task.done_on.filter(|timestamp| *timestamp != 0 && *timestamp <= now)?;
            let finished_day = day_of_ms(finished_at);
            let day = day_number(&finished_day)?;
            Some((task, finished_at, finished_day, day))
        })
        .collect();
    let first = dated.iter().map(|(_, _, _, day)| *day).min().unwrap_or(today);
    let buckets = buckets(period, today, offset, week_start, first);
    let start = buckets[0].start;
    let end = buckets.last().expect("every period has a bucket").end;
    let mut time_buckets: Vec<_> = buckets
        .iter()
        .map(|bucket| AccomplishmentBucket {
            start_day: day_str(bucket.start),
            end_day: day_str(bucket.end),
            start_hour: bucket.hour,
            count: 0,
        })
        .collect();
    let mut project_counts = HashMap::<&str, u32>::new();
    let mut tasks = Vec::new();
    for (task, finished_at, finished_day, day) in dated {
        if !(start..=end).contains(&day) {
            continue;
        }
        let index = if period == AccomplishmentPeriod::Day {
            (time_of_ms(finished_at).0 / 6) as usize
        } else {
            buckets.partition_point(|bucket| bucket.end < day)
        };
        time_buckets[index].count += 1;
        *project_counts.entry(&task.project_id).or_default() += 1;
        tasks.push(AccomplishmentTask {
            id: task.id.clone(),
            title: task.title.clone(),
            project_id: task.project_id.clone(),
            finished_day,
            finished_at,
            bucket_index: index as u32,
            parent_id: task.parent_id.clone(),
        });
    }
    tasks.sort_by(|a, b| b.finished_at.cmp(&a.finished_at).then_with(|| a.id.cmp(&b.id)));
    let mut projects: Vec<_> = project_counts
        .into_iter()
        .map(|(id, count)| AccomplishmentProject {
            id: id.to_owned(),
            name: store
                .state
                .project
                .entities
                .get(id)
                .map_or_else(String::new, |p| p.title.clone()),
            count,
        })
        .collect();
    projects.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)));
    Accomplishments {
        start_day: day_str(start),
        end_day: day_str(end),
        time_buckets,
        projects,
        tasks,
    }
}
