use std::process::ExitCode;

use clap::Parser;
use seek::common::{read_file, search};

/// A grep cli alternative built using Rust
#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// The pattern to search for
    #[arg()]
    pattern: String,

    /// The path of the text file to search inside
    #[arg(required = true)]
    files: Vec<String>,

    /// Whether pattern case should be ignored
    #[arg(short, long)]
    ignore_case: bool,
}

fn main() -> ExitCode {
    let args = Cli::parse();
    let mut no_match = false;
    let mut unreadable_file = false;

    if args.files.is_empty() {
        eprintln!("Error: No file specified");
        return ExitCode::from(2);
    }

    for file in args.files.iter() {
        let file_read_result = read_file(file);

        match file_read_result {
            Ok(content) => {
                let results = search(&args.pattern, &content, args.ignore_case);

                if results.is_empty() {
                    no_match = true;
                }

                for result in results.iter() {
                    println!("{}: {}", result.0, result.1);
                }
            }
            Err(error) => {
                eprintln!("Unable to read file contents - {}", error);
                unreadable_file = true;
            }
        }
    }

    if no_match {
        eprintln!("Pattern not found in the provided file");
        return ExitCode::FAILURE;
    }

    if unreadable_file {
        return ExitCode::from(2);
    }

    ExitCode::SUCCESS
}
