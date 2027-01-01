// SPDX-FileCopyrightText: 2026–2027 Benjamin DIDIER <contact@aziks.aleeas.com>
//
// SPDX-License-Identifier: GPL-3.0-or-later

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::{html, utils};

/// Generate an html file from a markdown file.
pub struct Generate {
    /// Markdown input file.
    input: PathBuf,
    /// HTML output file. Stdin if `None`.
    output: Option<PathBuf>,
    /// Accept and handle inline HTML.
    unsafe_html: bool,
    /// Convert paths to their absolute and normalized form.
    canonicalize: bool,
    /// Overwrite the output file.
    overwrite: bool,
    /// Force the output to use dark-mode.
    force_dark: bool,
}

impl Generate {
    /// Generate an html file from a markdown file.
    fn run(&self) {
        let html = {
            let markdown = fs::read_to_string(&self.input).unwrap_or_else(|err| {
                utils::exit_error!(
                    "Could not read input file at {}: {}",
                    self.input.display(),
                    err
                )
            });

            let root = Path::new(&self.input)
                .parent()
                .map(PathBuf::from)
                .unwrap_or_default();

            html::from_markdown(
                markdown,
                root,
                self.unsafe_html,
                self.canonicalize,
                self.force_dark,
            )
        };

        if let Some(output) = &self.output {
            let mut file = {
                let mut options = File::options();
                options.write(true).truncate(true).create(true);

                if !self.overwrite {
                    options.create_new(true);

                    #[cfg(target_os = "windows")]
                    {
                        use std::os::windows::fs::OpenOptionsExt;

                        options.share_mode(0);
                    }
                }

                options.open(output).unwrap_or_else(|err| match err.kind() {
                    io::ErrorKind::AlreadyExists => {
                        utils::exit_error!("Output file already exists")
                    }
                    _ => utils::exit_error!(
                        "Could not open output file at {}: {}",
                        output.display(),
                        err
                    ),
                })
            };

            file.write_all(html.as_bytes()).unwrap_or_else(|err| {
                utils::exit_error!(
                    "Could not write to output file at {}: {}",
                    output.display(),
                    err
                )
            })
        } else {
            print!("{}", html);
        }
    }
}

/// Main application.
pub enum App {
    /// Print help.
    Help,
    /// Print version.
    Version,
    /// Generate an html file from a markdown file.
    ///
    /// See [`Generate`].
    Generate(Generate),
}

impl App {
    /// Print help.
    fn print_help() {
        const HELP: &str = "
what-a-look, get an html file to preview your GitHub markdown files.

Usage: what-a-look [OPTIONS] MARKDOWN_FILE

Positional arguments:
  MARKDOWN_FILE            Path to markdown file.

Options:
  -o, --output OUTPUT_FILE Path to output file. Default is to print to stdout.
  -c, --canonicalize       Convert paths to their absolute and normalized form.
  --no-unsafe-html         Remove html elements from the input. Use it if you don't trust the input.
  --no-overwrite           Do not overwrite the output file if it already exists. Default is to overwrite.
  --force-dark             Force the preview to use dark-mode.
  -v, --version            Print version.
  -h, --help               Print help.
";

        println!("{}", HELP.trim_ascii());
    }

    /// Print version.
    fn print_version() {
        println!("what-a-look {}", env!("CARGO_PKG_VERSION"));
    }

    /// Try to parse the arguments.
    pub fn try_parse(mut process_args: impl Iterator<Item = String>) -> Result<Self, &'static str> {
        let mut args = Generate {
            input: PathBuf::new(),
            output: None,
            unsafe_html: true,
            canonicalize: false,
            overwrite: true,
            force_dark: false,
        };

        while let Some(arg) = process_args.next() {
            match arg.as_str() {
                "-h" | "--help" => return Ok(Self::Help),
                "-v" | "--version" => return Ok(Self::Version),
                "--no-unsafe-html" => args.unsafe_html = false,
                "--no-overwrite" => args.overwrite = false,
                "--force-dark" => args.force_dark = true,
                "-c" | "--canonicalize" => args.canonicalize = true,
                "-o" | "--output" => {
                    if args.output.is_some() {
                        return Err("Only one output allowed");
                    }

                    args.output = match process_args.next().map(PathBuf::from) {
                        arg @ Some(_) => arg,
                        None => return Err("Missing output file path"),
                    };
                }
                arg if arg.starts_with("-") => {
                    let message = format!("Unexpected argument: '{}'", arg);
                    return Err(message.leak());
                }
                positional if args.input.is_empty() => {
                    args.input = PathBuf::from(positional);
                }
                _ => return Err("Only one positional argument allowed"),
            }
        }

        if args.input.is_empty() {
            return Err("Missing markdown file path");
        }

        if args.canonicalize && !args.unsafe_html {
            return Err("'--no-unsafe' cannot be used with '--canonicalize' as it is unsafe");
        }

        Ok(Self::Generate(args))
    }

    /// Run the application.
    pub fn run(&self) {
        match self {
            App::Help => Self::print_help(),
            App::Version => Self::print_version(),
            App::Generate(generate) => generate.run(),
        }
    }
}
