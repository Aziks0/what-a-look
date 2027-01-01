// SPDX-FileCopyrightText: 2026–2027 Benjamin DIDIER <contact@aziks.aleeas.com>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod app;
mod html;
mod markdown;
mod utils;

use crate::app::App;

/// Run the application.
pub fn run(process_args: impl Iterator<Item = String>) {
    let app = App::try_parse(process_args).unwrap_or_else(|err| {
        eprintln!("Error: {}\n\nFor more information, try '--help'.", err);
        std::process::exit(1);
    });

    app.run();
}
