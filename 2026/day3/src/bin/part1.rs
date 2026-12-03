use std::io::{self, Read};

use day3::solve_part_1;

fn get_input() -> String {
    let mut buf = String::new();
    let _ = io::stdin().read_to_string(&mut buf);

    buf
}

fn main() {
    let input = get_input();
    let result = solve_part_1(&input);
    println!("{result}");
}
