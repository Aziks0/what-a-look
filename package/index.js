#!/usr/bin/env node

/**
 * SPDX-FileCopyrightText: 2026 Benjamin DIDIER <contact@aziks.aleeas.com>
 *
 * SPDX-License-Identifier: GPL-3.0-or-later
 */

const bindings = require("./generated/index");

bindings.run(process.argv);
