use std::cmp::max;
use std::collections::{HashMap, HashSet};

use advent_of_code_2026_rust::read_lines;

type Rotations = Vec<Box<dyn Fn(usize, usize, usize) -> (usize, usize)>>;

fn main() {
    let lines = read_lines("inputs/day06.txt");
    let mut count_links: HashMap<i16, i16> = HashMap::new();
    let mut links: HashMap<i16, Vec<i16>> = HashMap::new();
    for line in lines {
        let Some((nbr_a, rest)) = line.split_once("-") else {
            continue;
        };
        let Ok(nbr_a) = nbr_a.parse::<i16>() else {
            continue;
        };
        let Ok(nbrs_b) = rest
            .split(",")
            .map(|s| s.parse::<i16>())
            .collect::<Result<Vec<i16>, _>>()
        else {
            continue;
        };
        for nbr_b in nbrs_b {
            *count_links.entry(nbr_b).or_insert(0) += 1;
            *count_links.entry(nbr_a).or_insert(0) += 1;
            links.entry(nbr_b).or_insert(vec![]).push(nbr_a);
            links.entry(nbr_a).or_insert(vec![]).push(nbr_b);
        }
    }
    let corners: HashSet<i16> = count_links
        .iter()
        .filter(|(_, v)| **v == 2)
        .map(|(k, _)| *k)
        .collect();

    let border_len = links.keys().len().isqrt();
    let grid = create_grid(&links, &count_links, &corners, border_len);
    if border_len < 10 {
        print_grid(&grid);
    }

    println!(
        "the ID in the middle of the grid is {} (by creating the grid)",
        grid[border_len / 2][border_len / 2]
    );

    let mut numbers: HashSet<i16> = links.keys().copied().collect();
    let res = find_center(&links, &corners, &mut numbers);
    println!(
        "the ID in the middle of the grid is {} (with recursive exclusion)",
        res
    );

    let known_points: HashMap<i16, (i16, i16)> =
        HashMap::from([(1, (47, 30)), (2, (29, 59)), (3, (56, 35))]);
    let to_find = 2026;

    // determine position by testing the distance with other points : returns more than one position
    let mut good_points: HashSet<(i16, i16)> = HashSet::new();
    for (i, (point, (x, y))) in known_points.iter().enumerate() {
        let way = find_way_to(
            &links,
            &HashSet::from([*point]),
            &HashSet::from([to_find]),
            &mut vec![],
            &mut vec![],
        );

        let coo = coordinates_at_distance(*x, *y, way.len() - 1);
        if i == 0 {
            good_points = coo.clone();
        } else {
            good_points.retain(|p| coo.contains(p));
        }
    }
    println!(
        "possible coordinates of {to_find} are {}",
        good_points
            .iter()
            .map(|(x, y)| format!("({x},{y})"))
            .collect::<Vec<String>>()
            .join(", ")
    );

    // working method: test every rotation
    let rotations: Rotations = vec![
        Box::new(|x, y, _| (x, y)),
        Box::new(|x, y, n| (n - 1 - y, x)),
        Box::new(|x, y, n| (n - 1 - x, n - 1 - y)),
        Box::new(|x, y, n| (y, n - 1 - x)),
        Box::new(|x, y, n| (n - 1 - x, y)),
        Box::new(|x, y, _| (y, x)),
        Box::new(|x, y, n| (n - 1 - y, n - 1 - x)),
    ];
    for rotation in rotations {
        let rotated_grid = rotate_grid(&grid, border_len, rotation);
        if let Some((dx, dy)) = test_rotated_grid(&rotated_grid, &known_points) {
            for (y, line) in rotated_grid.iter().enumerate() {
                for (x, number) in line.iter().enumerate() {
                    if *number == to_find {
                        let to_find_x = x as i16 + dx;
                        let to_find_y = y as i16 + dy;
                        println!(
                            "found corresponding rotation for grid, position of {to_find} is ({to_find_x},{to_find_y})"
                        );
                        break;
                    }
                }
            }
            break;
        }
    }
}

fn rotate_grid(
    grid: &[Vec<i16>],
    border_len: usize,
    f: impl Fn(usize, usize, usize) -> (usize, usize),
) -> Vec<Vec<i16>> {
    let mut new_grid: Vec<Vec<i16>> = vec![vec![0; border_len]; border_len];
    for (y, line) in grid.iter().enumerate() {
        for (x, number) in line.iter().enumerate() {
            let (rx, ry) = f(x, y, border_len);
            new_grid[rx][ry] = *number
        }
    }
    new_grid
}

fn test_rotated_grid(
    grid: &[Vec<i16>],
    known_points: &HashMap<i16, (i16, i16)>,
) -> Option<(i16, i16)> {
    let mut dx: Option<i16> = None;
    let mut dy: Option<i16> = None;
    for (y, line) in grid.iter().enumerate() {
        for (x, number) in line.iter().enumerate() {
            if let Some((known_x, known_y)) = known_points.get(number) {
                if dx.is_none() && dy.is_none() {
                    dx = Some(*known_x - x as i16);
                    dy = Some(*known_y - y as i16);
                } else if *known_x != x as i16 + dx.unwrap() || *known_y != y as i16 + dy.unwrap() {
                    return None;
                }
            }
        }
    }
    Some((dx.unwrap(), dy.unwrap()))
}

fn print_grid(grid: &Vec<Vec<i16>>) {
    for line in grid {
        for number in line {
            print!("{number:5}");
        }
        println!();
    }
}

fn create_grid(
    links: &HashMap<i16, Vec<i16>>,
    count_links: &HashMap<i16, i16>,
    corners: &HashSet<i16>,
    border_len: usize,
) -> Vec<Vec<i16>> {
    let mut grid: Vec<Vec<i16>> = vec![vec![0; border_len]; border_len];
    grid[0][0] = *corners.iter().next().expect("should have corners");

    for x in 1..border_len - 1 {
        grid[0][x] = find_neighbor_of(links, count_links, grid[0][x - 1], 3, &grid[0]);
    }

    grid[0][border_len - 1] =
        find_neighbor_of(links, count_links, grid[0][border_len - 2], 2, &grid[0]);

    for y in 1..border_len {
        for x in 0..border_len {
            grid[y][x] = find_number_at(links, count_links, &grid, border_len, x, y)
        }
    }
    grid
}

fn find_number_at(
    links: &HashMap<i16, Vec<i16>>,
    count_links: &HashMap<i16, i16>,
    grid: &[Vec<i16>],
    border_len: usize,
    x: usize,
    y: usize,
) -> i16 {
    let mut possible = HashSet::new();
    for (linked_x, linked_y) in [(-1isize, 0), (1, 0), (0, 1), (0, -1isize)] {
        if x as isize + linked_x < 0
            || y as isize + linked_y < 0
            || x as isize + linked_x > border_len as isize - 1
            || y as isize + linked_y > border_len as isize - 1
        {
            continue;
        }
        let l_x = (x as isize + linked_x) as usize;
        let l_y = (y as isize + linked_y) as usize;
        let neighbor = grid[l_y][l_x];
        if neighbor == 0 {
            continue;
        }
        let linked: HashSet<i16> = links
            .get(&neighbor)
            .expect("should exist")
            .iter()
            .filter(|n| {
                let count_neighbors = *count_links.get(*n).expect("should be defined");
                if (x == 0 || x == border_len - 1) && (y == 0 || y == border_len - 1) {
                    count_neighbors == 2
                } else if x == 0 || y == 0 || x == border_len - 1 || y == border_len - 1 {
                    count_neighbors == 3
                } else {
                    count_neighbors == 4
                }
            })
            .copied()
            .collect();
        if linked_x == 0 && linked_y == -1 {
            // first iteration
            possible = linked;
        } else {
            possible.retain(|n| linked.contains(n));
        }
    }
    for line in grid {
        for n in line {
            if possible.contains(n) {
                possible.remove(n);
            }
        }
    }
    *possible.iter().next().expect("shouldn't be empty")
}

fn find_neighbor_of(
    links: &HashMap<i16, Vec<i16>>,
    count_links: &HashMap<i16, i16>,
    of: i16,
    links_of_linked: i16,
    to_ignore: &[i16],
) -> i16 {
    *links
        .get(&of)
        .unwrap_or_else(|| panic!("cant find linked number for {of}",))
        .iter()
        .find(|n| {
            *count_links.get(n).expect("should exist") == links_of_linked && !to_ignore.contains(*n)
        })
        .unwrap_or_else(|| panic!("cant find linked number for {of} with {links_of_linked} links",))
}

fn coordinates_at_distance(x: i16, y: i16, distance: usize) -> HashSet<(i16, i16)> {
    if distance == 0 {
        return HashSet::from([(x, y)]);
    }
    let coordinates = coordinates_at_distance(x, y, distance - 1);
    let mut vec = HashSet::new();
    for (cx, cy) in coordinates.iter() {
        for (i, j) in [(-1, 0), (1, 0), (0, 1), (0, -1)] {
            let co = (cx + i, cy + j);
            if coordinates.contains(&co)
                || (((*cx).min(x)..=x.max(*cx)).contains(&co.0)
                    && ((*cy).min(y)..=y.max(*cy)).contains(&co.1))
            {
                continue;
            }
            vec.insert(co);
        }
    }
    vec
}

fn find_way_to(
    links: &HashMap<i16, Vec<i16>>,
    from: &HashSet<i16>,
    to: &HashSet<i16>,
    from_ancestors: &mut Vec<i16>,
    to_ancestors: &mut Vec<i16>,
) -> Vec<i16> {
    for f in from.iter().chain(from_ancestors.iter()) {
        for t in to.iter().chain(to_ancestors.iter()) {
            if *f == *t {
                return vec![*f];
            }
        }
    }
    let mut linked_from: HashSet<i16> = HashSet::new();
    for f in from {
        for linked in links.get(f).expect("should be linked") {
            if from_ancestors.contains(linked) {
                continue;
            }
            linked_from.insert(*linked);
        }
    }
    let mut linked_to: HashSet<i16> = HashSet::new();
    for t in to {
        for linked in links.get(t).expect("should be linked") {
            if to_ancestors.contains(linked) {
                continue;
            }
            linked_to.insert(*linked);
        }
    }

    from_ancestors.extend(from);
    to_ancestors.extend(to);

    let mut vec = find_way_to(
        links,
        &linked_from,
        &linked_to,
        from_ancestors,
        to_ancestors,
    );

    let mut reverse_from = None;
    if from.len() > 1 || vec[0] != *from.iter().next().unwrap() {
        'search: for f2 in links.get(&vec[0]).expect("should be linked") {
            for f in from {
                if *f2 == *f {
                    reverse_from = Some(*f);
                    break 'search;
                }
            }
        }
        if let Some(reverse_from) = reverse_from {
            vec.insert(0, reverse_from);
        }
    }

    let mut reverse_to = None;
    let last_in_vec = vec[max(0, vec.len() - 1)];
    if to.len() > 1 || last_in_vec != *to.iter().next().unwrap() {
        'search: for t2 in links.get(&last_in_vec).expect("should be linked") {
            for t in to {
                if *t2 == *t {
                    reverse_to = Some(*t);
                    break 'search;
                }
            }
        }
        if let Some(reverse_to) = reverse_to {
            vec.insert(vec.len(), reverse_to);
        }
    }

    vec
}

fn find_center(
    links: &HashMap<i16, Vec<i16>>,
    current: &HashSet<i16>,
    numbers: &mut HashSet<i16>,
) -> i16 {
    let mut to_iterate: HashSet<i16> = HashSet::new();
    for nbr in current {
        numbers.remove(nbr);
        for link in links.get(nbr).expect("should be linked") {
            to_iterate.insert(*link);
        }
    }
    if numbers.len() == 1 {
        return *numbers.iter().next().unwrap();
    }
    find_center(links, &to_iterate, numbers)
}
