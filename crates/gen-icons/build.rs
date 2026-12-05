// SPDX-FileCopyrightText: 2026 Benjamin DIDIER <contact@aziks.aleeas.com>
//
// SPDX-License-Identifier: GPL-3.0-or-later

//! Generate svg octicons for GitHub markdown alerts.
//!
//! This requires `bun install` to have been run. We don't want users to require bun, so we generate
//! everything ourselves and put it in the `assets` folder of the repo. Run
//! `cargo build -p gen-icons` to re-generate.

use std::fs;
use std::path::Path;

use serde_json::Value;

const ICONS_DATA: &str = include_str!(concat!(
    env!("CARGO_WORKSPACE_DIR"),
    "node_modules/@primer/octicons/build/data.json"
));

fn generate_svg(name: &str, data: &Value) -> String {
    let path = data[name]["heights"]["16"]["path"]
        .as_str()
        .expect("icon's data `path` should be an str");

    format!(
        "<svg \
            class='octicon octicon-{} mr-2' \
            data-component='Octicon' \
            viewBox='0 0 16 16' \
            version='1.1' \
            width='16' \
            height='16' \
            aria-hidden='true'\
        >{}</svg>",
        name, path
    )
}

fn write_svg_to_file(name: &str, svg: &str) {
    const ASSETS_FOLDER_PATH: &str = concat!(env!("CARGO_WORKSPACE_DIR"), "assets/generated");
    let assets_folder = Path::new(ASSETS_FOLDER_PATH);
    assert!(assets_folder.exists());

    let icon_path = assets_folder.join(name).with_added_extension("svg");

    fs::write(icon_path, svg).unwrap_or_else(|_| {
        panic!(
            "`{}.svg` should be written to assets/generated folder",
            name
        )
    })
}

fn main() {
    println!("cargo::rerun-if-changed=build.rs");

    let icons_data =
        serde_json::from_str::<Value>(ICONS_DATA).expect("`ICONS_DATA` should be valid json");

    let icons = ["info", "light-bulb", "report", "alert", "stop"];
    for icon in icons {
        let svg = generate_svg(icon, &icons_data);
        write_svg_to_file(icon, &svg);
    }
}
