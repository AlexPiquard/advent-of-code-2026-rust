use advent_of_code_2026_rust::read_lines;

fn main() {
    let lines = read_lines("inputs/day03.txt");
    let line_len = lines.first().expect("should have at least one line").len();

    let mut squares = 0;
    for y in 0..lines.len() {
        let line = &lines[y];
        for x in 0..line_len {
            let mut char = line.chars().nth(x).expect("should be in the line");
            if char != '#' {
                continue;
            }
            for (y2, line2) in lines.iter().enumerate().skip(y + 1) {
                let diff = y2 - y;
                char = line2.chars().nth(x).expect("should be in the line");
                if char != '#' || x + diff >= line_len {
                    continue;
                }
                char = line2.chars().nth(x + diff).expect("should be in the line");
                if char != '#' {
                    continue;
                }
                char = line.chars().nth(x + diff).expect("should be in the line");
                if char == '#' {
                    squares += 1;
                }
            }
        }
    }

    println!("there are {} squares", squares);

    squares = 0;
    for y in 0..lines.len() {
        let line = &lines[y];
        for x in 0..line_len {
            let mut char = line.chars().nth(x).expect("should be in the line");
            if char != '#' {
                continue;
            }

            for y2 in y + 1..lines.len() {
                for x2 in x..line_len {
                    let diff_x = x2 as isize - x as isize;
                    let diff_y = y2 as isize - y as isize;
                    let mut line2 = &lines[y2];
                    char = line2.chars().nth(x2).expect("should be in the line");
                    if char != '#'
                        || y2 as isize - diff_x >= lines.len() as isize
                        || x2 as isize + diff_y >= line_len as isize
                        || y2 as isize - diff_x - diff_y >= lines.len() as isize
                        || x2 as isize + diff_y - diff_x >= line_len as isize
                        || y2 as isize - diff_x < 0isize
                        || x2 as isize + diff_y < 0isize
                        || y2 as isize - diff_x - diff_y < 0isize
                        || x2 as isize + diff_y - diff_x < 0isize
                    {
                        continue;
                    }

                    line2 = &lines[(y2 as isize - diff_x) as usize];
                    char = line2
                        .chars()
                        .nth((x2 as isize + diff_y) as usize)
                        .expect("should be in the line");
                    if char != '#' {
                        continue;
                    }

                    line2 = &lines[(y2 as isize - diff_x - diff_y) as usize];
                    char = line2
                        .chars()
                        .nth((x2 as isize + diff_y - diff_x) as usize)
                        .expect("should be in the line");
                    if char == '#' {
                        squares += 1;
                    }
                }
            }
        }
    }

    println!("there are {} squares at any rotation", squares);
}
