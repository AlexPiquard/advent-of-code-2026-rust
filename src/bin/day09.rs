use std::collections::{HashMap, HashSet};

use advent_of_code_2026_rust::read_lines;

fn main() {
    let lines = read_lines("inputs/day09.txt");
    let mut grid: Vec<Vec<char>> = vec![];
    for line in lines.iter() {
        grid.push(line.chars().collect());
    }

    repair_grid(&mut grid);
    print_grid(&grid);

    println!(
        "first board would take {} microseconds to print",
        count_microseconds(&grid)
    );

    let to_travel = count_chars_to_travel(&grid);
    travel_grid(&mut grid, 0, 0, &(0, 0), &mut HashMap::new(), 0, to_travel);
    print_grid(&grid);
    println!(
        "full board would take {} microseconds to print",
        count_microseconds(&grid)
    );
fn count_microseconds(grid: &[Vec<char>]) -> i64 {
    let ms: HashMap<char, i64> =
        HashMap::from([('|', 2), ('-', 3), ('F', 5), ('7', 7), ('L', 11), ('J', 13)]);
    let mut total = 0;
    for (y, line) in grid.iter().enumerate() {
        for (x, char) in line.iter().enumerate() {
            let ms_char = ms.get(char).unwrap_or(&0);
            total += (1 + y as i64 + (x as i64 * 1000)) * *ms_char;
        }
    }
    total
}

fn print_grid(grid: &[Vec<char>]) {
    for line in grid {
        for char in line {
            print!("{char}");
        }
        println!();
    }
}

fn can_link_side(dir: &(isize, isize), dir_char: char, ignore_dot: bool) -> bool {
    let chars = get_side_chars(dir).expect("should be found");
    // '.' means we could link, but not we need to link
    (!ignore_dot && dir_char == '.') || chars.contains(&dir_char)
}

fn should_link_side(
    grid: &[Vec<char>],
    s_y: usize,
    s_x: usize,
    from_side: &(isize, isize),
    sides: &[(isize, isize)],
    line_last_index: usize,
) -> bool {
    if grid[s_y][s_x] == '#' {
        return false;
    }
    let mut links = 0;
    iterate_sides(
        sides,
        s_y,
        s_x,
        from_side,
        line_last_index,
        |d, n_y, n_x| {
            let dir_char = grid[n_y][n_x];
            if can_link_side(d, dir_char, false) {
                links += 1;
            }
            None
        },
    );

    links < 2
}

fn get_side_chars(dir: &(isize, isize)) -> Option<&'static [char]> {
    match dir {
        (-1, 0) => Some(&['|', 'F', '7']),
        (1, 0) => Some(&['|', 'J', 'L']),
        (0, 1) => Some(&['-', 'J', '7']),
        (0, -1) => Some(&['-', 'F', 'L']),
        _ => None,
    }
}

fn get_char_of_sides(dir1: &(isize, isize), dir2: &(isize, isize)) -> char {
    let mut chars = get_side_chars(dir1).expect("should be defined").to_vec();
    let chars2 = get_side_chars(&(0 - dir2.0, 0 - dir2.1)).expect("should be defined");
    chars.retain(|c| chars2.contains(c));
    if let Some(char) = chars.first() {
        *char
    } else {
        panic!("more than 1 char from 2 dirs: {chars:?} {dir1:?} {dir2:?}");
    }
}

fn get_side_of_char(char: char, side_to: &(isize, isize)) -> (isize, isize) {
    match char {
        '|' => *side_to,
        '-' => *side_to,
        'F' => {
            if side_to.1 == -1 {
                (1, 0)
            } else {
                (0, 1)
            }
        }
        '7' => {
            if side_to.1 == 1 {
                (1, 0)
            } else {
                (0, -1)
            }
        }
        'J' => {
            if side_to.0 == 1 {
                (0, -1)
            } else {
                (-1, 0)
            }
        }
        'L' => {
            if side_to.1 == -1 {
                (-1, 0)
            } else {
                (0, 1)
            }
        }
        c => panic!("unknown char {c}"),
    }
}

fn repair_grid(grid: &mut [Vec<char>]) {
    let line_last_index = grid.len() - 1;
    loop {
        let mut modified = false;
        for y in 0..=line_last_index {
            for x in 0..=line_last_index {
                let char = grid[y][x];
                if char != '.' {
                    continue;
                }

                let mut new_chars: HashSet<char> = HashSet::from(['-', '|', 'F', '7', 'J', 'L']);
                for (dy, dx) in [(-1isize, 0), (1, 0), (0, -1isize), (0, 1)] {
                    let s_x = x as isize + dx;
                    let s_y = y as isize + dy;
                    let side_linked = (dy == 0 || s_y >= 0)
                        && (dy == 0 || s_y <= line_last_index as isize)
                        && (dx == 0 || s_x >= 0)
                        && (dx == 0 || s_x <= line_last_index as isize)
                        && can_link_side(&(dy, dx), grid[s_y as usize][s_x as usize], false);

                    let opposite_chars =
                        get_side_chars(&(0 - dy, 0 - dx)).expect("should be found");
                    if !side_linked {
                        // blocked side, char is not one of the opposite char
                        new_chars.retain(|c| !opposite_chars.contains(c));
                    } else if grid[s_y as usize][s_x as usize] != '.' {
                        // linked side, char is one of the opposite char
                        new_chars.retain(|c| opposite_chars.contains(c));
                    }
                }

                if new_chars.len() == 1 {
                    let new_char = *new_chars.iter().next().unwrap();
                    if grid[y][x] != new_char {
                        grid[y][x] = new_char;
                        modified = true;
                    }
                }
            }
        }
        if !modified {
            break;
        }
    }
}

fn count_chars_to_travel(grid: &[Vec<char>]) -> usize {
    let mut count = 0;
    for line in grid {
        for char in line {
            if *char == '#' {
                continue;
            }
            count += 1;
        }
    }
    count
}

fn travel_grid(
    grid: &mut [Vec<char>],
    y: usize,
    x: usize,
    from_side: &(isize, isize),
    to_ignore: &mut HashMap<(usize, usize), Vec<(isize, isize)>>,
    travelled: usize,
    to_travel: usize,
) -> bool {
    if travelled < to_travel && travelled > 0 && x == 0 && y == 0 {
        return false;
    }
    if travelled >= to_travel && x == 0 && y == 0 {
        return true;
    }
    let line_last_index = grid.len() - 1;

    if grid[y][x] != '.' {
        let (dy, dx) = get_side_of_char(grid[y][x], from_side);
        return travel_grid(
            grid,
            (y as isize + dy) as usize,
            (x as isize + dx) as usize,
            &(dy, dx),
            to_ignore,
            travelled + 1,
            to_travel,
        );
    }
    const ALL_SIDES: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

    // count required sides to go, if more than 1, we cancel this travel
    // if 1, we go, and if 0, we test every side
    let mut required_sides: HashSet<(isize, isize)> = HashSet::new();

    iterate_sides(
        &ALL_SIDES,
        y,
        x,
        from_side,
        line_last_index,
        |d, s_y, s_x| {
            let dir_char = grid[s_y][s_x];
            // if we can link directly to this side, it's a required side
            if can_link_side(d, dir_char, true) {
                required_sides.insert(*d);
                return None;
            }
            // if without linking this side, the neighbor has 1 or 0 possible links, it's a required side
            if should_link_side(grid, s_y, s_x, d, &ALL_SIDES, line_last_index) {
                required_sides.insert(*d);
            }
            None
        },
    );

    if required_sides.len() > 1 && (x != 0 || y != 0) {
        return false;
    } else if required_sides.len() == 1 {
        let side = required_sides.iter().next().unwrap();
        let s_x = x as isize + side.1;
        let s_y = y as isize + side.0;
        return place_char(
            grid,
            y,
            x,
            side,
            from_side,
            s_y as usize,
            s_x as usize,
            to_ignore,
            travelled,
            to_travel,
        );
    }
    if let Some(result) = iterate_sides(
        &ALL_SIDES,
        y,
        x,
        from_side,
        line_last_index,
        |d, s_y, s_x| {
            let dir_char = grid[s_y][s_x];
            if dir_char == '.'
                && place_char(
                    grid, y, x, d, from_side, s_y, s_x, to_ignore, travelled, to_travel,
                )
            {
                return Some(true);
            }
            None
        },
    ) {
        return result;
    }
    false
}

fn iterate_sides(
    sides: &[(isize, isize)],
    y: usize,
    x: usize,
    from_side: &(isize, isize),
    line_last_index: usize,
    mut f: impl FnMut(&(isize, isize), usize, usize) -> Option<bool>,
) -> Option<bool> {
    for (dy, dx) in sides.iter() {
        let s_x = x as isize + dx;
        let s_y = y as isize + dy;
        if 0 - dy == from_side.0 && 0 - dx == from_side.1 {
            continue;
        }
        if !(*dy == 0 || s_y >= 0)
            || !(*dy == 0 || s_y <= line_last_index as isize)
            || !(*dx == 0 || s_x >= 0)
            || !(*dx == 0 || s_x <= line_last_index as isize)
        {
            continue;
        }
        let r = f(&(*dy, *dx), s_y as usize, s_x as usize);

        if r.is_some() {
            return r;
        }
    }
    None
}

fn place_char(
    grid: &mut [Vec<char>],
    y: usize,
    x: usize,
    d: &(isize, isize),
    from_side: &(isize, isize),
    s_y: usize,
    s_x: usize,
    to_ignore: &mut HashMap<(usize, usize), Vec<(isize, isize)>>,
    travelled: usize,
    to_travel: usize,
) -> bool {
    let placed = if grid[y][x] == '.' {
        grid[y][x] = get_char_of_sides(from_side, d);
        true
    } else {
        false
    };
    let result = travel_grid(grid, s_y, s_x, d, to_ignore, travelled + 1, to_travel);
    if !result {
        if placed {
            grid[y][x] = '.'
        }
        to_ignore.entry((y, x)).or_default().push(*d);
    }
    result
}
