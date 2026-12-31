// SPDX-FileCopyrightText: 2026 Benjamin DIDIER <contact@aziks.aleeas.com>
//
// SPDX-License-Identifier: GPL-3.0-or-later

mod html;
mod markdown;
mod utils;

use std::fs;
use std::path::{Path, PathBuf};

struct Args {
    input: PathBuf,
    output: Option<PathBuf>,
    unsafe_html: bool,
    canonicalize: bool,
    overwrite: bool,
    force_dark: bool,
}

impl Args {
    fn try_parse(mut process_args: impl Iterator<Item = String>) -> Result<Self, &'static str> {
        fn print_help() -> ! {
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
            std::process::exit(0);
        }

        fn print_version() -> ! {
            println!("what-a-look {}", env!("CARGO_PKG_VERSION"));
            std::process::exit(0);
        }

        let mut args = Self {
            input: PathBuf::new(),
            output: None,
            unsafe_html: true,
            canonicalize: false,
            overwrite: true,
            force_dark: false,
        };

        while let Some(arg) = process_args.next() {
            match arg.as_str() {
                "-h" | "--help" => print_help(),
                "-v" | "--version" => print_version(),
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

        Ok(args)
    }
}

pub fn run(process_args: impl Iterator<Item = String>) {
    let args = Args::try_parse(process_args).unwrap_or_else(|err| {
        eprintln!("Error: {}\n\nFor more information, try '--help'.", err);
        std::process::exit(1);
    });

    if !args.overwrite
        && let Some(output) = &args.output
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
        let markdown = fs::read_to_string(&args.input).unwrap_or_else(|err| {
            utils::exit_error!(
                "Could not read input file at {}: {}",
                args.input.display(),
                err
            )
        });

        let root = Path::new(&args.input)
            .parent()
            .map(PathBuf::from)
            .unwrap_or_default();

        html::from_markdown(
            markdown,
            root,
            args.unsafe_html,
            args.canonicalize,
            args.force_dark,
        )
    };

    if let Some(output) = &args.output {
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
