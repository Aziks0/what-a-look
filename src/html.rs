// SPDX-FileCopyrightText: 2026 Benjamin DIDIER <contact@aziks.aleeas.com>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use comrak::Options;

use crate::utils;

const fn page_as_parts() -> (&'static str, &'static str, &'static str) {
    const TEMPLATE: &str = include_str!(concat!(
        env!("CARGO_WORKSPACE_DIR"),
        "assets/markdown.html.template"
    ));

    let needle = "{{ GITHUB_MARKDOWN_CSS }}";
    let (before_style, rest) = utils::split(TEMPLATE, needle);

    let needle = "{{ GITHUB_MARKDOWN_BODY }}";
    let (before_body, rest) = utils::split(rest, needle);

    return (before_style, before_body, rest);
}

/// Parse and render a markdown document into html elements.
fn markdown_to_html_elements(markdown: impl AsRef<str>, unsafe_html: bool) -> String {
    let mut options = Options::default();

    // Enable GFM extensions.
    options.extension.strikethrough = true;
    options.extension.table = true;
    options.extension.autolink = true;
    options.extension.tasklist = true;
    options.render.gfm_quirks = true;
    options.render.github_pre_lang = true;
    options.extension.header_id_prefix = Some(String::new());

    // Enable `github.com` extensions.
    options.extension.alerts = true;
    options.extension.footnotes = true;
    options.extension.math_code = true;
    options.extension.math_dollars = true;

    options.render.compact_html = true;

    options.render.r#unsafe = unsafe_html;

    comrak::markdown_to_html(markdown.as_ref(), &options)
}

/// Generate an html page for the given markdown document.
pub fn from_markdown(markdown: impl AsRef<str>, unsafe_html: bool, force_dark: bool) -> String {
    const FULL_CSS: &str = include_str!(concat!(
        env!("CARGO_WORKSPACE_DIR"),
        "assets/generated/full.css"
    ));

    const COLOR_SCHEME_CSS: &str = include_str!(concat!(
        env!("CARGO_WORKSPACE_DIR"),
        "assets/generated/color-scheme.css"
    ));

    const FORCE_DARK_CSS: &str = include_str!(concat!(
        env!("CARGO_WORKSPACE_DIR"),
        "assets/generated/force-dark.css"
    ));

    let markdown = markdown_to_html_elements(markdown, unsafe_html);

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

    return page;
}
