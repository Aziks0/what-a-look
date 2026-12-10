// SPDX-FileCopyrightText: 2026 Benjamin DIDIER <contact@aziks.aleeas.com>
//
// SPDX-License-Identifier: GPL-3.0-or-later

fn main() {
    let process_args = std::env::args().skip(1);
    what_a_look::run(process_args);
}
