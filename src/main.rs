use std::{fs, io::Error};

use clap::Parser;

/// A grep cli alternative built using Rust
#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// The pattern to search for
    #[arg(short, long)]
    pattern: String,

    /// The path of the text file to search inside
    #[arg(short, long)]
    file: String,
}

fn main() {
    let args = Cli::parse();

    let file_read_result = read_file(&args.file);

    match file_read_result {
        Ok(content) => {
            let result = search(&args.pattern, &content);

            println!(
                "{}: '{}' found {} times",
                args.file,
                args.pattern,
                result.len()
            );
        }
        Err(error) => {
            eprintln!("Unable to read file contents - {}", error);
        }
    }
}

fn read_file(file_path: &str) -> Result<String, Error> {
    fs::read_to_string(file_path)
}

fn search<'a>(pattern: &str, text: &'a str) -> Vec<(usize, &'a str)> {
    let mut result: Vec<(usize, &str)> = Vec::new();

    for line in text.lines().enumerate() {
        if line.1.contains(pattern) {
            result.push(line);
        }
    }

    result
}
