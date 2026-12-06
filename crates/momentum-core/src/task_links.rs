// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dan Hart

use std::collections::HashSet;
use url::Url;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "ffi", derive(uniffi::Enum))]
pub enum TaskLinkSource {
    Title,
    Notes,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "ffi", derive(uniffi::Record))]
pub struct TaskLink {
    pub source: TaskLinkSource,
    pub url: String,
}

/// Find explicit HTTP(S) links, in reading order, with title links taking
/// precedence when the same destination also appears in the notes.
#[cfg_attr(feature = "ffi", uniffi::export)]
pub fn task_links(title: String, notes: String) -> Vec<TaskLink> {
    let mut seen = HashSet::new();
    let mut links = Vec::new();
    for (text, source) in [(&title, TaskLinkSource::Title), (&notes, TaskLinkSource::Notes)] {
        let mut previous_end = 0;
        for (separator, _) in text.match_indices("://") {
            let Some(start) = web_scheme_start(text, separator) else {
                continue;
            };
            if start < previous_end || text[..start].ends_with(|c: char| c.is_alphanumeric() || matches!(c, '_' | '@'))
            {
                continue;
            }
            let rest_start = separator + "://".len();
            let rest = &text[rest_start..];
            let end = rest_start + rest.find(is_link_delimiter).unwrap_or(rest.len());
            previous_end = end;
            let raw = trim_prose_punctuation(&text[start..end]);
            let authority = raw[rest_start - start..].split(['/', '?', '#']).next().unwrap();
            if authority.is_empty() || authority.contains('@') || raw.contains('\\') {
                continue;
            }
            if let Ok(url) = Url::parse(raw) {
                let url: String = url.into();
                if seen.insert(url.clone()) {
                    links.push(TaskLink { source, url });
                }
            }
        }
    }
    links
}

fn web_scheme_start(text: &str, separator: usize) -> Option<usize> {
    ["https", "http"].into_iter().find_map(|scheme| {
        let start = separator.checked_sub(scheme.len())?;
        text.get(start..separator)?
            .eq_ignore_ascii_case(scheme)
            .then_some(start)
    })
}

fn is_link_delimiter(c: char) -> bool {
    c.is_whitespace() || c.is_control() || matches!(c, '<' | '>' | '"' | '`' | '‘' | '’' | '“' | '”')
}

/// Strip sentence punctuation and unpaired trailing brackets while keeping
/// balanced punctuation in destinations such as Wikipedia article URLs.
fn trim_prose_punctuation(raw: &str) -> &str {
    let mut end = raw.len();
    let mut balances = [0i64; 3];
    for byte in raw.bytes() {
        match byte {
            b'(' => balances[0] += 1,
            b')' => balances[0] -= 1,
            b'[' => balances[1] += 1,
            b']' => balances[1] -= 1,
            b'{' => balances[2] += 1,
            b'}' => balances[2] -= 1,
            _ => {}
        }
    }
    for byte in raw.bytes().rev() {
        let balance = match byte {
            b')' => &mut balances[0],
            b']' => &mut balances[1],
            b'}' => &mut balances[2],
            b'.' | b',' | b'!' | b'?' | b':' | b';' | b'\'' => {
                end -= 1;
                continue;
            }
            _ => break,
        };
        if *balance >= 0 {
            break;
        }
        *balance += 1;
        end -= 1;
    }
    &raw[..end]
}
