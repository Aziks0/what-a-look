// SPDX-FileCopyrightText: 2026 Benjamin DIDIER <contact@aziks.aleeas.com>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Split `github-markdown-css` into 3 parts:
//! - `@media (prefers-color-scheme: dark)` and `@media (prefers-color-scheme: light)` for dynamic
//!   css color scheme.
//! - `@media (prefers-color-scheme: dark)` inner content for dark mode only.
//! - The full css file without the `prefers-color-scheme` parts, so we can add ourselves what we
//!   want.
//!
//! This requires `bun install` to have been run. We don't want users to require bun, so we generate
//! everything ourselves and put it in the `assets` folder of the repo. Run `cargo build -p gen-css`
//! to re-generate.

use std::fs;
use std::path::Path;

use lightningcss::media_query::{
    MediaCondition, MediaFeature, MediaFeatureId, MediaFeatureName, MediaFeatureValue, MediaQuery,
};
use lightningcss::printer::PrinterOptions;
use lightningcss::rules::CssRule;
use lightningcss::stylesheet::{MinifyOptions, ParserOptions, StyleSheet};
use lightningcss::targets::{Browsers, Targets};
use lightningcss::traits::ToCss;
use lightningcss::values::ident::Ident;

const CSS: &str = include_str!(concat!(
    env!("CARGO_WORKSPACE_DIR"),
    "node_modules/github-markdown-css/github-markdown.css"
));

fn get_media_query_color_scheme_index(stylesheet: &StyleSheet, ident: Ident) -> usize {
    let expect_message = format!(
        "stylesheet should have a css `@media (prefers-color-scheme: {})`",
        ident
    );

    stylesheet
        .rules
        .0
        .iter()
        .enumerate()
        .find(|(_, rule)| {
            let CssRule::Media(media_rule) = rule else {
                return false;
            };

            match media_rule.query.media_queries.first() {
                Some(MediaQuery {
                    condition:
                        Some(MediaCondition::Feature(MediaFeature::Plain {
                            name: MediaFeatureName::Standard(MediaFeatureId::PrefersColorScheme),
                            value: MediaFeatureValue::Ident(found_ident),
                        })),
                    ..
                }) => ident == found_ident,
                _ => false,
            }
        })
        .expect(&expect_message)
        .0
}

fn write_css_to_file(name: &'static str, css: impl AsRef<str>) {
    const ASSETS_FOLDER_PATH: &str = concat!(env!("CARGO_WORKSPACE_DIR"), "assets/generated");
    let assets_folder = Path::new(ASSETS_FOLDER_PATH);
    assert!(assets_folder.exists());

    let css_path = assets_folder.join(name).with_added_extension("css");

    fs::write(css_path, css.as_ref()).unwrap_or_else(|_| {
        panic!(
            "`{}.css` should be written to assets/generated folder",
            name
        )
    })
}

fn main() {
    println!("cargo::rerun-if-changed=build.rs");

    // Fix for links not being underlined.
    // FIXME: https://github.com/sindresorhus/generate-github-markdown-css/issues/47
    let css = format!("{} .markdown-body a {{ text-decoration: underline }}", CSS);

    let mut stylesheet = StyleSheet::parse(&css, ParserOptions::default())
        .expect("github-markdown.css should be valid css");

    let targets = Targets {
        browsers: Some(Browsers {
            // >10%
            chrome: Some(154 << 16),
            ..Default::default()
        }),
        ..Default::default()
    };

    stylesheet
        .minify(MinifyOptions {
            targets,
            ..Default::default()
        })
        .expect("github-markdown.css should be minified");

    let dark_color_scheme_css = {
        let index = get_media_query_color_scheme_index(&stylesheet, "dark".into());
        stylesheet.rules.0.remove(index)
    };
    let light_color_scheme_css = {
        let index = get_media_query_color_scheme_index(&stylesheet, "light".into());
        stylesheet.rules.0.remove(index)
    };

    let color_scheme_css = {
        let dark_part = dark_color_scheme_css
            .to_css_string(PrinterOptions {
                minify: true,
                targets,
                ..Default::default()
            })
            .expect("@media (prefers-color-scheme: dark) should be valid css");

        let light_part = light_color_scheme_css
            .to_css_string(PrinterOptions {
                minify: true,
                targets,
                ..Default::default()
            })
            .expect("@media (prefers-color-scheme: light) should be valid css");

        dark_part + &light_part
    };
    write_css_to_file("color-scheme", color_scheme_css);

    let dark_css = {
        let CssRule::Media(media_rule) = dark_color_scheme_css else {
            unreachable!("`dark_color_scheme_css` should always be a css media rule");
        };

        media_rule
            .rules
            .to_css_string(PrinterOptions {
                minify: true,
                targets,
                ..Default::default()
            })
            .expect("`dark_color_scheme_css` should contain valid css")
    };
    write_css_to_file("force-dark", dark_css);

    let full_css = stylesheet
        .to_css(PrinterOptions {
            minify: true,
            targets,
            ..Default::default()
        })
        .expect("`stylesheet` should be valid css")
        .code;
    write_css_to_file("full", full_css);
}
