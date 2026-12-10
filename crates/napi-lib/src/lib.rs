// SPDX-FileCopyrightText: 2026 Benjamin DIDIER <contact@aziks.aleeas.com>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use napi_derive::napi;

#[napi]
pub fn run(process_args: Vec<String>) {
    let process_args = process_args.into_iter().skip(2);
    what_a_look::run(process_args);
}
