// SPDX-FileCopyrightText: 2026–2027 Benjamin DIDIER <contact@aziks.aleeas.com>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use crate::{markdown, utils};

const fn page_as_parts() -> (&'static str, &'static str, &'static str) {
    const TEMPLATE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/markdown.html.template"
    ));

    let needle = "{{ GITHUB_MARKDOWN_CSS }}";
    let (before_style, rest) = utils::split(TEMPLATE, needle);
    assert!(!rest.is_empty(), "needle was not found");

    let needle = "{{ GITHUB_MARKDOWN_BODY }}";
    let (before_body, rest) = utils::split(rest, needle);
    assert!(!rest.is_empty(), "needle was not found");

    (before_style, before_body, rest)
}

/// Generate an html page for the given markdown document.
pub fn from_markdown(
    markdown: impl AsRef<str>,
    root: PathBuf,
    unsafe_html: bool,
    canonicalize: bool,
    force_dark: bool,
) -> String {
    const FULL_CSS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/generated/full.css"
    ));

    const COLOR_SCHEME_CSS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/generated/color-scheme.css"
    ));

    const FORCE_DARK_CSS: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/generated/force-dark.css"
    ));

    let markdown = markdown::to_html_elements(markdown, root, unsafe_html, canonicalize);

    let (before_style, before_body, rest) = page_as_parts();

    let colors_css = if force_dark {
        FORCE_DARK_CSS
    } else {
        COLOR_SCHEME_CSS
    };

    let capacity = before_style.len()
        + FULL_CSS.len()
        + colors_css.len()
        + before_body.len()
        + markdown.len()
        + rest.len();
    let mut page = String::with_capacity(capacity);

    page.push_str(before_style);
    page.push_str(FULL_CSS);
    page.push_str(colors_css);
    page.push_str(before_body);
    page.push_str(&markdown);
    page.push_str(rest);

    debug_assert_eq!(
        capacity,
        page.capacity(),
        "HTML page capacity is larger than expected."
    );
    debug_assert_eq!(
        capacity,
        page.len(),
        "HTML page len is larger than expected."
    );

    page
}
