use std::{fs, io::Error};

pub fn read_file(file_path: &str) -> Result<String, Error> {
    fs::read_to_string(file_path)
}

pub fn search<'a>(pattern: &str, text: &'a str) -> Vec<(usize, &'a str)> {
    let mut index = 0;

    text.lines()
        .filter(|line| line.contains(pattern))
        .map(|line| {
            index += 1;
            (index, line)
        })
        .collect()
}
