use std::fs;

fn fits(barcode: &str, pattern_length: usize) -> bool {
    let symbols: Vec<char> = barcode.chars().collect();
      for instruction in 0..pattern_length {
        let mut seen = None;
        for position in (instruction..symbols.len()).step_by(pattern_length) {
            if symbols[position] == '?' {
                continue;
            }

            if let Some(colour) = seen {
                if colour != symbols[position] { return false; }
            }
            seen = Some(symbols[position]);
        }
    }
    true
}

fn min_instructions(barcode: &str) -> usize {
    for pattern_length in 1..=barcode.len() {
        if fits(barcode, pattern_length) {
            return pattern_length;
        }
    }
    barcode.len()
}

fn part_one(input: &str) -> usize {
    let mut total_instructions = 0;
    for barcode in input.lines() {
        total_instructions += min_instructions(barcode);
    }
    total_instructions
}

fn main() {
    // println!("Hello, world!");

    let input = fs::read_to_string("input.txt").unwrap();

    println!("{}", fits("o??v???y", 3));   // false
    println!("{}", fits("o??v???y", 5));   // true

    println!("{}", min_instructions("o??v???y"));     // 5
    println!("{}", min_instructions("???"));          // 1
    println!("{}", min_instructions("rgbrgbrgbr"));   // 3

    println!("{}", part_one(&input));


}
