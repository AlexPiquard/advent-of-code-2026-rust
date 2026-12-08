use advent_of_code_2026_rust::read_lines;

fn main() {
    let lines = read_lines("inputs/day08.txt");
    let seed = lines[0].split_once(" ").expect("should be split").1;
    let pswd_start: usize = lines[1]
        .split_once(": ")
        .expect("should be split")
        .1
        .parse()
        .expect("should be a number");
    let pswd_len: usize = lines[2]
        .split_once(": ")
        .expect("should be split")
        .1
        .parse()
        .expect("should be a number");

    let first_pswd = password(seed, pswd_start, pswd_len);
    println!("first pswd={first_pswd}");

    let second_pswd = password(seed, pswd_start + 100000000000000, pswd_len);
    println!("second pswd={second_pswd}");
}

fn password(seed: &str, pswd_start: usize, pswd_len: usize) -> String {
    let mut pswd = "".to_string();
    for i in pswd_start..pswd_start + pswd_len {
        let char = char_from_i(i as i64 - 1, seed);
        pswd.push(char);
    }
    pswd
}

fn char_from_i(mut i: i64, seed: &str) -> char {
    while i >= seed.len() as i64 {
        let n = step_from_i(i, seed);
        let step_start = start_of_step(n, seed);
        // matching previous char = n + (start of step) + (n-1) - i - 1
        i = 2 * n + step_start - i - 2;
    }
    seed.chars().nth(i as usize).expect("should be found")
}

fn start_of_step(n: i64, seed: &str) -> i64 {
    seed.len() as i64 + (n * (n - 1)) / 2
}

/// find step (n) from a char index (i)
fn step_from_i(i: i64, seed: &str) -> i64 {
    let k = i - seed.len() as i64 + 1;
    // k=(n*(n+1))/2 so n=-1+sqrt(1+8*k)/2 using quadratic formula
    ((-1.0 + (1.0 + 8.0 * k as f32).sqrt().ceil()) / 2.0).ceil() as i64
}
