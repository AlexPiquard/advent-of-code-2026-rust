use std::{cmp::max, collections::HashMap};

use advent_of_code_2026_rust::read_string;

fn main() {
    let pattern = "roygbv";
    let program = read_string("inputs/day02.txt");
    let mut current_pos = 0;
    let mut distance = 0;
    for color in program.chars() {
        if color.is_whitespace() {
            continue;
        }
        let (dist, color_pos) = distance_to_char(pattern, current_pos, color);
        distance += dist;
        current_pos = color_pos;
    }
    println!(
        "robot travels a distance of {} with the initial program",
        distance
    );

    let mut counts: HashMap<char, usize> = HashMap::new();
    for color in program.chars() {
        if color.is_whitespace() {
            continue;
        }
        *counts.entry(color).or_insert(0) += 1;
    }

    let mut current_pos = 0;
    let mut new_distance = 0;
    for i in (1..=pattern.len()).rev() {
        let char = pattern
            .chars()
            .nth(i % pattern.len())
            .expect("should be in the pattern");
        let count = counts.get(&char).unwrap_or(&0);
        if *count == 0 {
            continue;
        }
        let (dist, color_pos) = distance_to_char(pattern, current_pos, char);
        new_distance += dist + (max(*count, 1) - 1) * pattern.len();
        current_pos = color_pos;
    }
    println!(
        "robot travels a distance of {} with the rearranged program",
        new_distance
    );
}

fn distance_to_char(pattern: &str, from: usize, to_char: char) -> (usize, usize) {
    let char_pos = pattern
        .chars()
        .position(|c| c == to_char)
        .expect("should be in the points list");
    if from >= char_pos {
        ((pattern.len() - from) + char_pos, char_pos)
    } else {
        (char_pos - from, char_pos)
    }
}
