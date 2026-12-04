use advent_of_code_2026_rust::read_lines;

fn main() {
    let barcodes = read_lines("inputs/day04.txt");
    let mut sum = 0;
    for barcode in barcodes.iter() {
        if barcode.trim().is_empty() {
            continue;
        }

        if let Some(instructions) = find_instructions(barcode) {
            sum += instructions.len();
        } else {
            eprintln!("no valid instructions found for barcode {}", barcode);
        }
    }

    println!("total number of instructions is {sum}");

    let long_barcode = barcodes.into_iter().collect::<String>();
    if let Some(instructions) = find_instructions(&long_barcode) {
        println!(
            "fewest number of instructions required for the long barcode is {}",
            instructions.len(),
        );
    } else {
        eprintln!("no valid instructions found for the long barcode");
    }
}

fn find_instructions(barcode: &str) -> Option<Vec<char>> {
    'main: for i in 1..=barcode.len() {
        let mut instructions = vec!['?'; i];
        for (j, char) in barcode.chars().enumerate() {
            if char == '?' {
                continue;
            }
            let current = instructions.get(j % i);
            if let Some(current) = current
                && *current != '?'
                && *current != char
            {
                continue 'main;
            }
            instructions[j % i] = char;
        }
        return Some(instructions);
    }
    None
}
