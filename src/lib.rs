use std::fs;

pub fn read_ints(path: &str) -> Vec<i64> {
    fs::read_to_string(path)
        .expect("should be able to read the file")
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            line.trim()
                .parse::<i64>()
                .expect("line should be an integer")
        })
        .collect()
}

pub fn read_string(path: &str) -> String {
    fs::read_to_string(path).expect("should be able to read the file")
}

pub fn read_lines(path: &str) -> Vec<String> {
    fs::read_to_string(path)
        .expect("should be able to read the file")
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            line.trim()
                .parse::<String>()
                .expect("line should be a string")
        })
        .collect()
}

pub fn read_words(path: &str) -> Vec<String> {
    fs::read_to_string(path)
        .expect("should be able to read the file")
        .split(" ")
        .filter(|word| !word.trim().is_empty())
        .map(|word| {
            word.trim()
                .parse::<String>()
                .expect("word should be a string")
        })
        .collect()
}
