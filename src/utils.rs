// SPDX-FileCopyrightText: 2026 Benjamin DIDIER <contact@aziks.aleeas.com>
//
// SPDX-License-Identifier: GPL-3.0-or-later

macro_rules! exit_error {
    ($($arg:tt)*) => {{
        eprint!("Error: ");
        eprintln!($($arg)*);
        std::process::exit(1);
    }};
}
pub(crate) use exit_error;
