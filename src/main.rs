use clap::Parser;

use crate::common::{read_file, search};
mod common;

/// A grep cli alternative built using Rust
#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// The pattern to search for
    #[arg(short, long)]
    pattern: String,

    /// The path of the text file to search inside
    #[arg(short, long)]
    files: Vec<String>,
}

fn main() {
    let args = Cli::parse();

    for file in args.files.iter() {
        let file_read_result = read_file(file);

        match file_read_result {
            Ok(content) => {
                let result = search(&args.pattern, &content);

                println!("{}: '{}' found {} times", file, args.pattern, result.len());
            }
            Err(error) => {
                eprintln!("Unable to read file contents - {}", error);
            }
        }
    }
}
