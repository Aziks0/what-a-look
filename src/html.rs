// SPDX-FileCopyrightText: 2026 Benjamin DIDIER <contact@aziks.aleeas.com>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use comrak::Options;

/// Parse and render a markdown document into html elements.
pub fn markdown_to_html_elements(markdown: impl AsRef<str>, unsafe_html: bool) -> String {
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
