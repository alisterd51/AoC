use std::io::{self, Read};

use day1::solve_part_1;

fn parse_ids(str: &str) -> Vec<u128> {
    let mut parsed_id = vec![];

    for word in str.split_whitespace() {
        parsed_id.push(word.parse().unwrap());
    }
    parsed_id
}

fn get_input() -> Vec<u128> {
    let mut buf = String::new();
    let _ = io::stdin().read_to_string(&mut buf);

    parse_ids(&buf)
}

fn main() {
    let input = get_input();
    let result = solve_part_1(input);
    println!("{result}");
}
