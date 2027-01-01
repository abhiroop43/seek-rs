use std::{fs, io::Error};

pub fn read_file(file_path: &str) -> Result<String, Error> {
    fs::read_to_string(file_path)
}

pub fn search<'a>(pattern: &str, text: &'a str, ignore_case: bool) -> Vec<(usize, &'a str)> {
    let mut index = 0;

    text.lines()
        .filter(|line| {
            if !ignore_case {
                line.contains(pattern)
            } else {
                line.to_uppercase()
                    .contains(pattern.to_uppercase().as_str())
            }
        })
        .map(|line| {
            index += 1;
            (index, line)
        })
        .collect()
}
