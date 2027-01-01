use std::{fs, io::Error};

pub fn read_file(file_path: &str) -> Result<String, Error> {
    fs::read_to_string(file_path)
}

pub fn search<'a>(pattern: &str, text: &'a str) -> Vec<(usize, &'a str)> {
    let mut result: Vec<(usize, &str)> = Vec::new();

    for line in text.lines().enumerate() {
        if line.1.contains(pattern) {
            result.push(line);
        }
    }

    result
}
