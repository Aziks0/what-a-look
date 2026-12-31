<!--
  SPDX-FileCopyrightText: 2026 Benjamin DIDIER <contact@aziks.aleeas.com>

  SPDX-License-Identifier: CC0-1.0
-->

<!-- markdownlint-disable MD059 -->

# what-a-look

Generate an html file to preview your GitHub markdown files.

## Installation

### Pre-built

Download the [latest pre-built executable for your system](https://github.com/Aziks0/what-a-look/releases/latest).

### JS package manager

Use the javascript package manager of your choice to run the package:

```sh
npx what-a-look [OPTIONS] MARKDOWN_FILE
bunx what-a-look [OPTIONS] MARKDOWN_FILE
pnpx what-a-look [OPTIONS] MARKDOWN_FILE
```

> [!WARNING]
> Installing the package globally is **not recommended**. If you choose to do so anyway, note that you'll probably need
> to install the native lib for your system _globally as well_.
>
> #### Examples
>
> For Windows x86-64:
>
> ```bash
> npm i -g what-a-look
> npm i -g @aziks/what-a-look-win32-x64-msvc
> ```
>
> For Linux ARM64 with `GNU`:
>
> ```bash
> npm i -g what-a-look
> npm i -g @aziks/what-a-look-linux-arm64-gnu
> ```

### Build it

Build and install the executable using cargo:

```sh
cargo install what-a-look
```

## Usage

```sh
what-a-look [OPTIONS] MARKDOWN_FILE
```

### Positional arguments

- `MARKDOWN_FILE` — Path to markdown file.

### Options

- `-o`, `--output` — Path to output file. Default is to print to stdout.
- `-c`, `--canonicalize` — Convert paths to their absolute and normalized form.
- `--no-unsafe-html` — Remove html elements from the input. Use it if you don't trust the input.
- `--no-overwrite` — Do not overwrite the output file if it already exists. Default is to overwrite.
- `--force-dark` — Force the preview to use dark-mode.
- `-v`, `--version` — Print version.
- `-h`, `--help` — Print help.

<!-- markdownlint-disable MD024 -->
### Examples

Write to a file:

```sh
what-a-look -o README.html ./README.md
```

Canonicalize paths so you can move the output file away from its assets:

```sh
what-a-look -c -o ./scratch/README.html ./README.md
```

Pipe to [`mcat`](https://github.com/Skardyy/mcat):

```sh
what-a-look --force-dark ./README.md | mcat -e html -I
```

Pipe to [`lynx`](https://lynx.invisible-island.net/index.html):

```sh
what-a-look --no-unsafe-html ./README.md | lynx -stdin
```

## Licensing

This repository contains sources available under a multitude of open source licenses.

`what-a-look`, as a whole, is licensed under the GNU General Public License version 3 or later. A copy of the licensing
terms is available [here](LICENSES/GPL-3.0-or-later.txt).

Being [REUSE-compliant](https://reuse.software/), every file, if possible, contains a license header with information on
its copyrights. You can get a Software Bill Of Materials by installing the [REUSE
tool](https://codeberg.org/fsfe/reuse-tool.git), cloning this repository, and running `reuse spdx -o sbom.spdx`.

Is made available to download, on the [release page](https://github.com/Aziks0/what-a-look/releases/latest) and for
every release, a `LICENSES.md` file containing all the licensing terms of the code used by this software.
