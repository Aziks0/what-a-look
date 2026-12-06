// SPDX-FileCopyrightText: 2026 Benjamin DIDIER <contact@aziks.aleeas.com>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::{Path, PathBuf};

use crate::utils;

use comrak::html::{ChildRendering, Context};
use comrak::nodes::{AlertType, NodeAlert, NodeLink, NodeValue};
use comrak::options::{AlertStyleType, Plugins};
use comrak::{Arena, Node, Options};
use regex::regex;

struct Data {
    root: PathBuf,
    canonicalize: bool,
}

// SPDX-SnippetBegin
//
// SPDX-License-Identifier: BSD-2-Clause
//
// SPDX-SnippetCopyrightText: (c) 2014, John MacFarlane
// SPDX-SnippetCopyrightText: (c) 2017–2025, Comrak contributors
// SPDX-SnippetCopyrightText: 2026 Benjamin DIDIER <contact@aziks.aleeas.com>
//
// SPDX-SnippetComment: Original taken from the `comrak` git repository
// <https://github.com/kivikakk/comrak>, tag `1.3.0`, in file `src/html.rs`, line 996–1046.
fn render_image_entering<T>(
    context: &mut Context<T>,
    node: Node<'_>,
    nl: &NodeLink,
) -> Result<ChildRendering, std::fmt::Error> {
    use std::fmt::Write;

    if context.options.render.figure_with_caption {
        context.write_str("<figure>")?;
    }
    context.write_str("<img")?;
    comrak::html::render_sourcepos(context, node)?;
    context.write_str(" src=\"")?;
    let url = &nl.url;
    context.write_str(url)?;
    context.write_str("\" alt=\"")?;

    Ok(ChildRendering::Plain)
}
// SPDX-SnippetEnd

// SPDX-SnippetBegin
//
// SPDX-License-Identifier: BSD-2-Clause
//
// SPDX-SnippetCopyrightText: (c) 2014, John MacFarlane
// SPDX-SnippetCopyrightText: (c) 2017–2025, Comrak contributors
// SPDX-SnippetCopyrightText: 2026 Benjamin DIDIER <contact@aziks.aleeas.com>
//
// SPDX-SnippetComment: Original taken from the `comrak` git repository
// <https://github.com/kivikakk/comrak>, tag `1.3.0`, in file `src/html.rs`, line 1082–1126.
fn render_link_entering<T>(
    context: &mut Context<T>,
    node: Node<'_>,
    nl: &NodeLink,
) -> Result<ChildRendering, std::fmt::Error> {
    use std::fmt::Write;

    let parent_node = node.parent();

    if !context.options.parse.relaxed_autolinks
        || (parent_node.is_none()
            || !comrak::node_matches!(parent_node.unwrap(), NodeValue::Link(..)))
    {
        context.write_str("<a")?;
        comrak::html::render_sourcepos(context, node)?;
        context.write_str(" href=\"")?;
        let url = &nl.url;
        context.write_str(url)?;
        if !nl.title.is_empty() {
            context.write_str("\" title=\"")?;
            context.escape(&nl.title)?;
        }
        context.write_str("\"")?;
        context.write_str(">")?;
    }

    Ok(ChildRendering::HTML)
}
// SPDX-SnippetEnd

fn format_node_canonicalize(
    context: &mut Context<Data>,
    node: Node<'_>,
    entering: bool,
) -> Option<Result<ChildRendering, std::fmt::Error>> {
    fn canonicalize_if_path(maybe_path: impl AsRef<str>, root: impl AsRef<Path>) -> Option<String> {
        let mut path = root.as_ref().to_path_buf();
        path.push(maybe_path.as_ref());

        let path = match path.try_exists() {
            Ok(true) => dunce::canonicalize(&path).unwrap_or_else(|err| {
                utils::exit_error!("Could not canonicalize path at {}: {}", path.display(), err)
            }),
            // Consider errors as path not existing.
            _ => return None,
        };

        // Absolute paths don't work in most browsers without a file schema.
        Some(format!(
            "file://{}",
            path.as_os_str()
                .to_str()
                .unwrap_or_else(|| utils::exit_error!(
                    "Not valid utf-8 path at {}",
                    path.display()
                ))
        ))
    }

    // We need to drop the mutable borrow of `node` to call the `render` functions. That's why we
    // put this match in a function.
    fn canonicalize_node(context: &mut Context<Data>, node: Node<'_>) -> bool {
        match &mut node.data_mut().value {
            NodeValue::HtmlBlock(html) => {
                // Get `src` from `img` and `video` elements.
                let re = regex!(r#"(?ms)<(?:img|video) .*?src=(?:"|')(.+?)(?:"|')"#);

                if let Some(captures) = re.captures(&html.literal)
                    && let Some(src) = captures.get(1)
                {
                    let src = src.as_str();

                    if let Some(path) = canonicalize_if_path(src, &context.user.root) {
                        html.literal = html.literal.replace(src, path.as_str());

                        return true;
                    }
                };
            }
            NodeValue::Image(link) | NodeValue::Link(link) => {
                if let Some(path) = canonicalize_if_path(&link.url, &context.user.root) {
                    link.url = path;

                    return true;
                }
            }
            _ => {}
        };

        false
    }

    if entering && canonicalize_node(context, node) {
        Some(match &node.data().value {
            // We don't need to do anything different than the default rendering for HTML blocks.
            NodeValue::HtmlBlock(_) => comrak::html::format_node_default(context, node, entering),
            // Default node rendering for images and links escape hrefs, which ruins our canonical
            // paths.
            NodeValue::Image(image) => render_image_entering(context, node, &image),
            NodeValue::Link(link) => render_link_entering(context, node, &link),
            _ => return None,
        })
    } else {
        None
    }
}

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
pub fn to_html_elements(
    markdown: impl AsRef<str>,
    root: PathBuf,
    unsafe_html: bool,
    canonicalize: bool,
) -> String {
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
    let root_node = comrak::parse_document(&arena, markdown.as_ref(), &options);

    let mut html = String::new();
    comrak::html::format_document_with_formatter(
        root_node,
        &options,
        &mut html,
        &Plugins::default(),
        |context, node, entering| {
            if let NodeValue::Alert(alert) = &node.data().value {
                return render_alert(context, node, entering, &alert);
            }

            if context.user.canonicalize
                && let Some(res) = format_node_canonicalize(context, node, entering)
            {
                return res;
            }

            comrak::html::format_node_default(context, node, entering)
        },
        Data { root, canonicalize },
    )
    .unwrap_or_else(|err| {
        utils::exit_error!("Could not render markdown document to html: {}", err)
    });

    html
}
