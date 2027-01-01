// SPDX-FileCopyrightText: 2026–2027 Benjamin DIDIER <contact@aziks.aleeas.com>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod html;
mod markdown;
mod utils;

use std::fs;
use std::path::{Path, PathBuf};

/// Generate an html file from a markdown file.
struct Generate {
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
        if !self.overwrite
            && let Some(output) = &self.output
        {
            match output.try_exists() {
                Ok(false) => {}
                Ok(true) => utils::exit_error!("Output file already exists"),
                Err(err) => utils::exit_error!(
                    "Could not check if output file already exists at {}: {}",
                    output.display(),
                    err
                ),
            }
        }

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
            fs::write(output, html).unwrap_or_else(|err| {
                utils::exit_error!(
                    "Could not write to output file at {}: {}",
                    output.display(),
                    err
                )
            })
        } else {
            println!("{}", html);
        }
    }
}

/// Main application.
enum App {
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
    fn try_parse(mut process_args: impl Iterator<Item = String>) -> Result<Self, &'static str> {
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
                positional if args.input == PathBuf::new() => {
                    args.input = PathBuf::from(positional);
                }
                _ => return Err("Only one positional argument allowed"),
            }
        }

        if args.input == PathBuf::new() {
            return Err("Missing markdown file path");
        }

        if args.canonicalize && !args.unsafe_html {
            return Err("'--no-unsafe' cannot be used with '--canonicalize' as it is unsafe");
        }

        Ok(Self::Generate(args))
    }

    /// Run the application.
    fn run(&self) {
        match self {
            App::Help => Self::print_help(),
            App::Version => Self::print_version(),
            App::Generate(generate) => generate.run(),
        }
    }
}

/// Run the application.
pub fn run(process_args: impl Iterator<Item = String>) {
    let app = App::try_parse(process_args).unwrap_or_else(|err| {
        eprintln!("Error: {}\n\nFor more information, try '--help'.", err);
        std::process::exit(1);
    });

    app.run();
}
