use std::fs;

pub fn read_file(file_name: &str) -> Vec<String> {
    fs::read_to_string(file_name)
        .expect("failed to read file")
        .lines()
        .map(String::from)
        .collect()
}