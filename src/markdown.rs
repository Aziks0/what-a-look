// SPDX-FileCopyrightText: 2026 Benjamin DIDIER <contact@aziks.aleeas.com>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::utils;

use comrak::html::{ChildRendering, Context};
use comrak::nodes::{AlertType, NodeAlert, NodeValue};
use comrak::options::{AlertStyleType, Plugins};
use comrak::{Arena, Node, Options};

fn icon(alert_type: AlertType) -> &'static str {
    const ALERT: &str = include_str!(concat!(
        env!("CARGO_WORKSPACE_DIR"),
        "assets/generated/alert.svg"
    ));
    const INFO: &str = include_str!(concat!(
        env!("CARGO_WORKSPACE_DIR"),
        "assets/generated/info.svg"
    ));
    const LIGHT_BULB: &str = include_str!(concat!(
        env!("CARGO_WORKSPACE_DIR"),
        "assets/generated/light-bulb.svg"
    ));
    const REPORT: &str = include_str!(concat!(
        env!("CARGO_WORKSPACE_DIR"),
        "assets/generated/rEPORT.svg"
    ));
    const STOP: &str = include_str!(concat!(
        env!("CARGO_WORKSPACE_DIR"),
        "assets/generated/sTOP.svg"
    ));

    match alert_type {
        AlertType::Note => INFO,
        AlertType::Tip => LIGHT_BULB,
        AlertType::Important => REPORT,
        AlertType::Warning => ALERT,
        AlertType::Caution => STOP,
        other => panic!("Unknown alert type: {:?}", other),
    }
}

// SPDX-SnippetBegin
//
// SPDX-License-Identifier: BSD-2-Clause
//
// SPDX-SnippetCopyrightText: (c) 2014, John MacFarlane
// SPDX-SnippetCopyrightText: (c) 2017–2025, Comrak contributors
// SPDX-SnippetCopyrightText: 2026 Benjamin DIDIER <contact@aziks.aleeas.com>
//
// SPDX-SnippetComment: Taken from the `comrak` git repository
// <https://github.com/kivikakk/comrak>, tag `1.3.0`, in file `src/html.rs`, line 1558–1604.
fn render_alert<T>(
    context: &mut Context<T>,
    node: Node<'_>,
    entering: bool,
    alert: &NodeAlert,
) -> Result<ChildRendering, std::fmt::Error> {
    use std::fmt::Write;

    if entering {
        context.cr()?;
        context.write_str(match context.options.render.alert_style {
            AlertStyleType::Specific => "<div class=\"markdown-alert ",
            AlertStyleType::Semantic => "<aside class=\"admonition ",
            other => panic!("Unknown `AlertStyleType`: {:?}", other),
        })?;
        context.write_str(
            alert
                .alert_type
                .css_class(context.options.render.alert_style),
        )?;
        context.write_str("\"")?;
        comrak::html::render_block_id(context, node)?;
        comrak::html::render_sourcepos(context, node)?;
        context.write_str(">")?;
        context.lf()?;
        context.write_str("<p class=\"")?;
        context.write_str(match context.options.render.alert_style {
            AlertStyleType::Specific => "markdown-alert-title",
            AlertStyleType::Semantic => "admonition-title",
            other => panic!("Unknown `AlertStyleType`: {:?}", other),
        })?;
        context.write_str("\">")?;
        // Add the icon before the title.
        context.write_str(icon(alert.alert_type))?;
        match alert.title {
            Some(ref title) => context.escape(title)?,
            None => {
                context.write_str(alert.alert_type.default_title())?;
            }
        }
        context.write_str("</p>")?;
        context.lf()?;
    } else {
        context.cr()?;
        context.write_str(match context.options.render.alert_style {
            AlertStyleType::Specific => "</div>",
            AlertStyleType::Semantic => "</aside>",
            other => panic!("Unknown `AlertStyleType`: {:?}", other),
        })?;
        context.lf()?;
    }

    Ok(ChildRendering::HTML)
}
// SPDX-SnippetEnd

/// Parse and render a markdown document into html elements.
pub fn to_html_elements(markdown: impl AsRef<str>, unsafe_html: bool) -> String {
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

    let arena = Arena::new();
    let root = comrak::parse_document(&arena, markdown.as_ref(), &options);

    let mut html = String::new();
    comrak::html::format_document_with_formatter(
        root,
        &options,
        &mut html,
        &Plugins::default(),
        |context, node, entering| match &node.data().value {
            NodeValue::Alert(alert) => render_alert(context, node, entering, &alert),
            _ => comrak::html::format_node_default(context, node, entering),
        },
        (),
    )
    .unwrap_or_else(|err| {
        utils::exit_error!("Could not render markdown document to html: {}", err)
    });

    html
}
