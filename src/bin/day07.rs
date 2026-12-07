use std::collections::HashMap;

use advent_of_code_2026_rust::read_lines;

fn main() {
    let instructions = read_lines("inputs/day07.txt");
    let mut locations: HashMap<String, (i32, i32)> = HashMap::new();
    let mut relatives: HashMap<String, (String, String, String)> = HashMap::new();
    let mut betweens: HashMap<String, (String, String)> = HashMap::new();
    let mut dependencies: HashMap<String, Vec<Vec<String>>> = HashMap::new();

    for instruction in instructions {
        let (name, rest) = instruction.split_once(" ").expect("should have a space");
        let name = name.to_string();
        if let Some(at) = rest.strip_prefix("is at ") {
            let locs = at.split_once(",").expect("should have this");
            locations.insert(
                name.clone(),
                (
                    locs.0.parse().expect("should be a number"),
                    locs.1.parse().expect("should be a number"),
                ),
            );
        } else if let Some(between) = rest.strip_prefix("is between ") {
            let (first, second) = between.split_once(" and ").expect("should have a space");
            betweens.insert(name.clone(), (first.to_string(), second.to_string()));
            dependencies
                .entry(name.clone())
                .or_default()
                .push(vec![first.to_string(), second.to_string()]);
        } else if let Some(from) = rest.strip_prefix("is ") {
            let (diff, from_name) = from.split_once(" from ").expect("should have this word");
            let locs = diff.split_once(",").expect("should have this");
            relatives.insert(
                name.clone(),
                (
                    from_name.to_string(),
                    locs.0.to_string(),
                    locs.1.to_string(),
                ),
            );
            dependencies
                .entry(name)
                .or_default()
                .push(vec![from_name.to_string()]);
        }
    }

    run_dependencies(&dependencies, &mut locations, |name, locs| {
        if let Some((from_name, x, y)) = relatives.get(name)
            && let Some((origin_x, origin_y)) = locs.get(from_name)
        {
            let diff_x = parse_signed_str(x);
            let diff_y = parse_signed_str(y);
            locs.insert(name.to_string(), (origin_x + diff_x, origin_y + diff_y));
            return true;
        }
        if let Some((first, second)) = betweens.get(name)
            && let Some((x_a, y_a)) = locs.get(first)
            && let Some((x_b, y_b)) = locs.get(second)
        {
            locs.insert(name.to_string(), ((x_a + x_b) / 2, (y_a + y_b) / 2));
            return true;
        }
        false
    });

    let (shovel_x, shovel_y) = locations.get("SHOVEL").expect("should be found");
    println!("the coordinates of SHOVEL are ({},{})", shovel_x, shovel_y);
}

fn parse_signed_str(str: &str) -> i32 {
    let (sign, nbr) = str.split_at(1);
    if sign == "-" {
        -(nbr.parse::<i32>().expect("should be a number"))
    } else {
        nbr.parse().expect("should be a number")
    }
}

fn run_dependencies(
    dependencies: &HashMap<String, Vec<Vec<String>>>,
    locations: &mut HashMap<String, (i32, i32)>,
    mut run: impl FnMut(&str, &mut HashMap<String, (i32, i32)>) -> bool,
) {
    let mut changed = false;
    for (name, deplists) in dependencies {
        if locations.contains_key(name) {
            continue;
        }
        for deplist in deplists {
            let mut can = true;
            for dep in deplist {
                if !locations.contains_key(dep.as_str()) {
                    can = false;
                    break;
                }
            }
            if can && run(name, locations) {
                changed = true;
                break;
            }
        }
    }
    if changed {
        run_dependencies(dependencies, locations, run);
    }
}
