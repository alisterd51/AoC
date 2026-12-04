use std::io::{self, Read};

use day4::solve_part_2;

fn parse_barcodes(file: &str) -> Vec<String> {
    let mut barcodes = vec![];

    for line in file.lines() {
        barcodes.push(line.to_string());
    }

    barcodes
}

fn get_input() -> Vec<String> {
    let mut buf = String::new();
    let _ = io::stdin().read_to_string(&mut buf);

    parse_barcodes(&buf)
}

fn main() {
    let input = get_input();
    let result = solve_part_2(&input);
    println!("{result}");
}
