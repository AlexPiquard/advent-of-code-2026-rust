use std::collections::HashMap;

use advent_of_code_2026_rust::read_ints;

fn main() {
    let ints: Vec<i64> = read_ints("inputs/day01.txt");
    let mut counts: HashMap<i64, i32> = HashMap::new();
    for int in ints {
        *counts.entry(int).or_insert(0) += 1;
    }
    let mut vec: Vec<(&i64, &i32)> = counts.iter().collect();
    vec.sort_by(|a, b| b.1.cmp(a.1));

    let top_product: i64 = vec.iter().take(3).map(|(k, _v)| **k).product();
    println!(
        "the 3 most common IDs are {} ({}), {} ({}) and {} ({}), their product is {}",
        vec[0].0, vec[0].1, vec[1].0, vec[1].1, vec[2].0, vec[2].1, top_product
    );

    let bottom: Vec<&(&i64, &i32)> = vec.iter().rev().take(3).collect();
    let bottom_product: i64 = bottom.iter().map(|(k, _v)| **k).product();
    println!(
        "the 3 least common IDs are {} ({}), {} ({}) and {} ({}), their product is {}",
        bottom[0].0,
        bottom[0].1,
        bottom[1].0,
        bottom[1].1,
        bottom[2].0,
        bottom[2].1,
        bottom_product
    );
}
