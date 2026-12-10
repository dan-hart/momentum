// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Dan Hart

use momentum_core::{task_links, TaskLinkSource};

#[test]
fn links_follow_field_and_text_order_and_use_first_occurrence() {
    let links = task_links(
        "Review HTTPS://EXAMPLE.org and http://work.test:8080/issue/2".into(),
        "https://example.org/\nhttps://work.test/issue/3 https://work.test/issue/3".into(),
    );
    let actual: Vec<_> = links.iter().map(|link| (link.source, link.url.as_str())).collect();
    assert_eq!(
        actual,
        [
            (TaskLinkSource::Title, "https://example.org/"),
            (TaskLinkSource::Title, "http://work.test:8080/issue/2"),
            (TaskLinkSource::Notes, "https://work.test/issue/3"),
        ]
    );
}

#[test]
fn recognizes_wrapped_links_and_keeps_url_content() {
    let links = task_links(
        String::new(),
        "[Article](https://en.example/wiki/Topic_(detail)), “https://example.org/Grüße?q=a%20b#section.” <https://[::1]:8080/>"
            .into(),
    );
    let actual: Vec<_> = links.iter().map(|link| link.url.as_str()).collect();
    assert_eq!(
        actual,
        [
            "https://en.example/wiki/Topic_(detail)",
            "https://example.org/Gr%C3%BC%C3%9Fe?q=a%20b#section",
            "https://[::1]:8080/",
        ]
    );
}

#[test]
fn ignores_plain_text_custom_schemes_and_invalid_web_urls() {
    let links = task_links(
        "Finish notes for example.org and email a@example.org".into(),
        "momentum://add ftp://example.org javascript:alert(1) https:///example.org https://[broken] https://name:secret@example.org abchttps://example.org"
            .into(),
    );
    assert!(links.is_empty());
}
