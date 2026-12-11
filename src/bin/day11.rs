use std::collections::HashSet;

use advent_of_code_2026_rust::read_lines;

type Cond = (bool, i64);
type Instructions = Vec<(String, String, Option<Cond>)>;

fn main() {
    let lines = read_lines("inputs/day11.txt");
    let mut instructions: Instructions = vec![];
    for line in lines {
        let (_, line) = line.split_once(" = ").expect("should be found");
        let mut cond: Option<Cond> = None;
        let (modifier, cond_str) = line.split_once(" if ").unwrap_or((line, ""));
        let (a, b) = if let Some(pos) = modifier
            .get(1..)
            .and_then(|s| s.find(['+', '-']))
            .map(|i| i + 1)
        {
            let sign = &modifier[pos..pos + 1];
            let mut b = modifier[pos + 1..].trim().to_string();
            if sign == "-" {
                if &b[0..1] == "-" {
                    b.remove(0);
                } else {
                    b.insert(0, '-');
                }
            }
            (modifier[..pos].trim().to_string(), b.to_string())
        } else {
            panic!("unknown operation {line}");
        };
        if !cond_str.is_empty() {
            let c;
            let d;
            if let Some((a, b)) = cond_str.split_once(" < ") {
                c = match parse_number(a, 0) {
                    0 => parse_number(b, 0),
                    n => n,
                };
                d = false;
            } else if let Some((a, b)) = cond_str.split_once(" >") {
                c = match parse_number(a, 0) {
                    0 => parse_number(b, 0),
                    n => n,
                };
                d = true;
            } else {
                panic!("unknown condition {line}");
            }
            cond = Some((d, c));
        }
        instructions.push((a, b, cond));
    }

    let item = 2026;

    let acc = execute_instructions(item, &instructions);
    println!("first location ID from item {item} is {acc}");

    let mut intervals: Vec<(i64, i64)> = vec![];
    reverse_intervals(&mut intervals, item, &instructions);

    let mut sum = 0;
    for &(a, b) in intervals.iter() {
        sum += b - a + 1;
    }

    println!("{sum} locations IDS are producing item number {item}");
}

fn parse_number(n: &str, acc: i64) -> i64 {
    if n.contains("acc") {
        if n.contains("-") { -acc } else { acc }
    } else {
        n.trim()
            .parse()
            .unwrap_or_else(|_| panic!("'{n}' is not a number"))
    }
}

fn reverse_instruction(a: &str, b: &str, acc: i64) -> i64 {
    match parse_number(a, 0) {
        0 => {
            if a == "-acc" {
                parse_number(b, acc) - acc
            } else {
                -parse_number(b, acc) + acc
            }
        }
        n => {
            if b == "-acc" {
                n - acc
            } else {
                -n + acc
            }
        }
    }
}

fn execute_instructions(mut acc: i64, instructions: &Instructions) -> i64 {
    for (a, b, cond) in instructions {
        if let Some((cmp, n)) = cond
            && ((*cmp && acc <= *n) || (!cmp && acc >= *n))
        {
            continue;
        }
        acc = parse_number(a, acc) + parse_number(b, acc);
    }
    acc
}

fn reverse_instructions(acc: i64, instructions: &Instructions, ids: &mut HashSet<i64>) {
    ids.insert(acc);
    let mut to_insert: Vec<i64> = vec![];
    for (a, b, cond) in instructions.iter().rev() {
        to_insert.clear();
        ids.retain(|acc| {
            let i = reverse_instruction(a, b, *acc);
            if let Some((cmp, n)) = cond {
                // if previous acc passes the cond, we accept it
                if (*cmp && i > *n) || (!cmp && i < *n) {
                    to_insert.push(i);
                }
                // if current acc fails the cond, we accept it
                (*cmp && *acc <= *n) || (!cmp && *acc >= *n)
            } else {
                to_insert.push(i);
                false
            }
        });
        ids.extend(to_insert.clone());
    }
}

fn reverse_intervals(intervals: &mut Vec<(i64, i64)>, acc: i64, instructions: &Instructions) {
    intervals.push((acc, acc));

    for (a, b, cond) in instructions.iter().rev() {
        let mut next = Vec::with_capacity(intervals.len() * 2);

        for &(lo, hi) in intervals.iter() {
            let i1 = reverse_instruction(a, b, lo);
            let i2 = reverse_instruction(a, b, hi);
            let (rev_lo, rev_hi) = (i1.min(i2), i1.max(i2));

            if let Some((is_gt, n)) = cond {
                if *is_gt {
                    // if cond true : acc > n  =>  [max(rev_lo, n + 1), rev_hi]
                    let t_lo = rev_lo.max(*n + 1);
                    if t_lo <= rev_hi {
                        next.push((t_lo, rev_hi));
                    }
                    // if cond false : acc <= n  =>  [lo, min(hi, n)]
                    let f_hi = hi.min(*n);
                    if lo <= f_hi {
                        next.push((lo, f_hi));
                    }
                } else {
                    // if cond true : acc < n  =>  [rev_lo, min(rev_hi, n - 1)]
                    let t_hi = rev_hi.min(*n - 1);
                    if rev_lo <= t_hi {
                        next.push((rev_lo, t_hi));
                    }
                    // if cond false : acc >= n  =>  [max(lo, n), hi]
                    let f_lo = lo.max(*n);
                    if f_lo <= hi {
                        next.push((f_lo, hi));
                    }
                }
            } else {
                next.push((rev_lo, rev_hi));
            }
        }

        *intervals = next;
        merge_intervals(intervals);
    }
}

fn merge_intervals(intervals: &mut Vec<(i64, i64)>) {
    intervals.sort_unstable();
    let mut merged = vec![intervals[0]];

    for &(a, b) in &intervals[1..] {
        let last = merged.last_mut().unwrap();
        if a <= last.1.saturating_add(1) {
            last.1 = last.1.max(b);
        } else {
            merged.push((a, b))
        }
    }

    *intervals = merged;
}
