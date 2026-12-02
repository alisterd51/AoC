#[must_use]
pub fn solve_part_1(program: &str) -> usize {
    const WAYPOINTS: &str = "roygbv";
    let mut distance = 0;

    for intruction in program.chars() {
        if let Some(next_position) = WAYPOINTS.find(intruction) {
            let current_position = distance % WAYPOINTS.len();

            distance += if next_position > current_position {
                next_position - current_position
            } else {
                next_position + WAYPOINTS.len() - current_position
            }
        }
    }

    distance
}

#[must_use]
pub fn solve_part_2(program: &str) -> usize {
    const OPTIMIZED_WAYPOINTS: &str = "oygbvr";
    let mut new_program = String::new();

    for color in OPTIMIZED_WAYPOINTS.chars().rev() {
        let this_color: String = program.chars().filter(|&c| c == color).collect();
        new_program.push_str(&this_color);
    }

    solve_part_1(&new_program)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_solve_part_1() {
        let input = "obbvb";
        let result = solve_part_1(input);
        assert_eq!(result, 16);
        let input = "roygbv";
        let result = solve_part_1(input);
        assert_eq!(result, 11);
        let input = "vbgyor";
        let result = solve_part_1(input);
        assert_eq!(result, 30);
        let input = "vvvvvv";
        let result = solve_part_1(input);
        assert_eq!(result, 35);
    }

    #[test]
    fn example_solve_part_2() {
        let input = "rybryb";
        let result = solve_part_2(input);
        assert_eq!(result, 32);
        let input = "vrvbvg";
        let result = solve_part_2(input);
        assert_eq!(result, 33);
        let input = "groovyyoyo";
        let result = solve_part_2(input);
        assert_eq!(result, 55);
        let input = "roygbvroygbvroygbv";
        let result = solve_part_2(input);
        assert_eq!(result, 103);
    }
}
