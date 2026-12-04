// SPDX-FileCopyrightText: 2026 Benjamin DIDIER <contact@aziks.aleeas.com>
//
// SPDX-License-Identifier: MPL-2.0

import { $ } from "bun";

import assert from "node:assert/strict";
import path from "node:path";

import nunjucks from "nunjucks";

import { SetCwdWorkspace, TempDirectory } from "./utils.module";

import cargo from "../Cargo.toml" with { type: "toml" };
import gpl from "../LICENSES/GPL-3.0-or-later.txt" with { type: "text" };

const CARGO_ABOUT_VERSION = "^0.9.3";

// Just what we need. There are way more objects in reality.
interface License {
  name: string;
  id: string;
  text: string;
  // biome-ignore lint/style/useNamingConvention: we didn't chose the name.
  used_by: {
    crate: {
      name: string;
    };
  }[];
}

type Licenses = License[];

const trimNewLines = (licenses: Licenses) => {
  licenses.forEach((license) => {
    if (license.text.length === 0) return;

    let first = 0;
    for (; first < license.text.length; first++) {
      const char = license.text[first];
      if (char !== "\n" && char !== "\r") break;
    }

    let last = license.text.length - 1;
    for (; last >= 0; last--) {
      const char = license.text[last];
      if (char !== "\n" && char !== "\r") break;
    }

    license.text = license.text.substring(first, last);
  });
};

const removeOurselves = (licenses: Licenses) => {
  const licenseIndex = licenses.findIndex(
    (license) => license.id === cargo.package.license,
  );
  assert.notEqual(
    licenseIndex,
    -1,
    `\`${cargo.package.license}\` license is not in the list.`,
  );
  const crateIndex = licenses[licenseIndex].used_by.findIndex(
    (usedBy) => usedBy.crate.name === cargo.package.name,
  );
  assert.notEqual(
    crateIndex,
    -1,
    `\`${cargo.package.name}\` is not in the list of \`${cargo.package.license}\` "used by".`,
  );

  // Remove the license entirely if we are the only one using it.
  if (licenses[licenseIndex].used_by.length === 1) {
    licenses.splice(licenseIndex, 1);
  } else {
    licenses[licenseIndex].used_by.splice(crateIndex, 1);
  }
};

const checkCargoAboutVersion = async () => {
  const res = await $`cargo about --version`.text();
  const version = res.replace("cargo-about", "").trim();

  if (!Bun.semver.satisfies(version, CARGO_ABOUT_VERSION))
    throw Error(`cargo-about version is ${version}`);
};

/**
 * Generate license text for `what-a-look` and all its dependencies.
 *
 * @returns The license text.
 */
const generate = async (): Promise<string> => {
  using temp = new TempDirectory();
  using _wd = await SetCwdWorkspace.new();

  // Different versions might give different outputs.
  await checkCargoAboutVersion();

  // `cargo-about` disallow stdout for powershell, so we have to use a file
  // instead.
  const cargoAboutLicensesPath = path.join(temp.path, "licenses.json");
  const { exitCode } = await $`
    cargo about generate \
    -c build/about.toml \
    -o ${cargoAboutLicensesPath} \
    --format json \
    --fail
    `.nothrow();
  if (exitCode !== 0) throw Error("`cargo about` failed.");

  const licenseList = await Bun.file(cargoAboutLicensesPath).json();
  const licenses = licenseList.licenses;
  // We already have `what-a-look`'s license in the template.
  removeOurselves(licenses);
  // We don't want to trim whitespace. Only **newlines**. Otherwise the
  // `APACHE-2.0` headers (and maybe others) will be poorly formatted.
  trimNewLines(licenses);

  nunjucks.configure({ autoescape: false, throwOnUndefined: true });
  return nunjucks.render("build/licenses.md.jinja", {
    licenses: licenses,
    // biome-ignore-start lint/style/useNamingConvention: different convention
    // for jinja.
    GPL_3_0_OR_LATER_LICENSE_TEXT: gpl.trim(),
    // biome-ignore-end lint/style/useNamingConvention: /
  });
};

export default generate;

if (import.meta.main) {
  SetCwdWorkspace.set();

  const outputDirectory = "target";
  const outputPath = path.join(outputDirectory, "LICENSES.md");
  await $`mkdir -p ${outputDirectory}`;
  await $`rm -f ${outputPath}`;

  const licenses = await generate();
  Bun.write(outputPath, licenses);
}
