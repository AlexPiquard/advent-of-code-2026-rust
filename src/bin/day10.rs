use std::collections::HashMap;

use advent_of_code_2026_rust::read_lines;

type Region = (HashMap<(i32, i32), bool>, Vec<(i32, i32)>, Vec<(i32, i32)>);

const SIDES: &[(i32, i32, char); 4] = &[(-1, 0, 'U'), (1, 0, 'D'), (0, -1, 'L'), (0, 1, 'R')];

fn main() {
    let lines = read_lines("inputs/day10.txt");

    let mut maps: Vec<Region> = vec![];
    let mut x;
    let mut y = 0;
    let mut grid = HashMap::new();
    let mut robots: Vec<(i32, i32)> = vec![];
    let mut shelters: Vec<(i32, i32)> = vec![];
    for line in lines {
        if line.trim().is_empty() {
            y = 0;
            maps.push((grid, robots, shelters));
            grid = HashMap::new();
            robots = vec![];
            shelters = vec![];
        } else {
            x = 0;
            for char in line.chars() {
                if char == '@' {
                    robots.push((y, x));
                    grid.insert((y, x), false);
                } else if char == 'S' {
                    shelters.push((y, x));
                    grid.insert((y, x), true);
                } else if char == '.' {
                    grid.insert((y, x), false);
                }
                x += 1
            }
        }
        y += 1;
    }
    maps.push((grid, robots, shelters));

    let mut product = 1;
    for region in maps.iter_mut() {
        product *= move_robots(region);
    }
    println!("product of number of instruction is {product}");
}

fn move_robots(region: &mut Region) -> usize {
    let mut sum = 0;
    for (y, x) in region.1.iter() {
        let mut instructions = "".to_string();
        if !move_robot(*y, *x, &(0, 0), region, &mut instructions) {
            panic!("failed to move robot to shelter");
        }
        sum += instructions.len();
    }
    sum
}

fn move_robot(
    y: i32,
    x: i32,
    from: &(i32, i32),
    region: &Region,
    instructions: &mut String,
) -> bool {
    for (dy, dx, char) in SIDES {
        let pos = (y + dy, x + dx);
        if *dy == 0 - from.0 && *dx == 0 - from.1 {
            continue;
        }
        if let Some(v) = region.0.get(&pos) {
            instructions.push(*char);
            if *v || move_robot(pos.0, pos.1, &(*dy, *dx), region, instructions) {
                return true;
            }
            instructions.pop();
        }
    }
    false
}
