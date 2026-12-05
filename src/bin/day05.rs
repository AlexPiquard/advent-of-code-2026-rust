use std::collections::HashSet;

use advent_of_code_2026_rust::read_words;

fn main() {
    let buttons = read_words("inputs/day05.txt");
    let mut results: HashSet<i32> = HashSet::new();
    iterate_buttons(&buttons, &mut results, Some(3), false, true, 0, &mut vec![]);
    println!(
        "the sum of every number reachable using 3 buttons is {}",
        results.iter().sum::<i32>(),
    );
    results.clear();

    iterate_buttons(&buttons, &mut results, None, true, false, 0, &mut vec![]);
    println!(
        "the sum of every number reachable with unlimited buttons is {}",
        results.iter().sum::<i32>(),
    );
}

fn iterate_buttons(
    buttons: &Vec<String>,
    results: &mut HashSet<i32>,
    max_buttons: Option<usize>,
    stop_on_duplicate: bool,
    print: bool,
    sum: i32,
    used_buttons: &mut Vec<String>,
) {
    if let Some(max_buttons) = max_buttons
        && used_buttons.len() >= max_buttons
    {
        return;
    }
    for i in buttons.iter() {
        let sum_i = use_button(i, sum).unwrap();
        if sum_i > 9999 || sum_i == sum {
            continue;
        }
        let used_buttons_len = used_buttons.len();
        used_buttons.push(i.to_string());
        let inserted = insert(results, sum_i, print, used_buttons);
        if !stop_on_duplicate || inserted {
            iterate_buttons(
                buttons,
                results,
                max_buttons,
                stop_on_duplicate,
                print,
                sum_i,
                used_buttons,
            );
        }
        used_buttons.remove(used_buttons_len);
    }
}

fn insert(results: &mut HashSet<i32>, value: i32, print: bool, used_buttons: &[String]) -> bool {
    if results.insert(value) {
        if print {
            println!("{value}: {}", used_buttons.join(""));
        }
        true
    } else {
        false
    }
}

fn use_button(button: &str, value: i32) -> Option<i32> {
    if button.trim().is_empty() {
        return Some(value);
    }

    let button = button.strip_prefix('[')?.strip_suffix(']')?;

    if let Some(number) = button.strip_prefix('*') {
        number.parse::<i32>().ok().map(|n| value * n)
    } else if let Some(number) = button.strip_prefix('/') {
        number
            .parse::<i32>()
            .ok()
            .map(|n| (value as f32 / n as f32).floor() as i32)
    } else if let Some((number_a, number_b)) = button.split_once("->") {
        value.to_string().replace(number_a, number_b).parse().ok()
    } else if button == "oct" {
        format!("{value:o}").parse().ok()
    } else if button == "bksp" {
        if value < 10 {
            Some(0)
        } else {
            Some((value - value % 10) / 10)
        }
    } else {
        if value == 0 {
            button.parse().ok()
        } else {
            button
                .parse::<i32>()
                .ok()
                .map(|n| format!("{value}{n}").parse::<i32>().unwrap())
        }
    }
}
