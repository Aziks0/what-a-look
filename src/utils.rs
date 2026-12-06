// SPDX-FileCopyrightText: 2026 Benjamin DIDIER <contact@aziks.aleeas.com>
//
// SPDX-License-Identifier: GPL-3.0-or-later

/// Split a [`str`] at the boundaries of a needle.
///
/// If the needle isn't found, no split is done and it returns `(string, "")`.
///
/// # Panics
///
/// Panics if needle is empty.
pub const fn split<'a, 'b>(string: &'a str, needle: &'b str) -> (&'a str, &'a str) {
    if needle.len() == 0 {
        panic!("Needle is empty.");
    };

    let s = string.as_bytes();
    let n = needle.as_bytes();

    let mut string_index = 0;
    let mut needle_index = 0;
    loop {
        // We didn't find the needle if we've reached the end of the string.
        if string_index >= s.len() {
            return (string, "");
        }

        loop {
            // If we've reached the end of the needle without a reset, we've found it.
            if needle_index >= n.len() {
                let (first, rest) = string.split_at(string_index);
                let (_, last) = rest.split_at(needle.len());

                return (first, last);
            }

            // If we've reached the end of the string, we won't ever find the needle.
            let cursor = string_index + needle_index;
            if cursor >= s.len() {
                return (string, "");
            }

            // Check if the needle matches.
            if s[cursor] != n[needle_index] {
                needle_index = 0;
                break;
            }

            needle_index += 1;
        }

        string_index += 1;
    }
}

macro_rules! exit_error {
    ($($arg:tt)*) => {{
        std::hint::cold_path();
        eprint!("Error: ");
        eprintln!($($arg)*);
        std::process::exit(1);
    }};
}
pub(crate) use exit_error;
