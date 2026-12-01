use std::collections::HashMap;

#[must_use]
pub fn solve_part_1(ids: Vec<u128>) -> u128 {
    let mut map_id: HashMap<u128, u128> = HashMap::new();

    for id in ids {
        *map_id.entry(id).or_insert(0) += 1;
    }

    let mut vec_id: Vec<_> = map_id.iter().collect();
    vec_id.sort_by(|a, b| a.1.cmp(b.1));
    let start = vec_id.len().saturating_sub(3);
    let result = &vec_id[start..];
    let result: u128 = result.iter().map(|&(id, _)| id).product();

    result
}

#[must_use]
pub fn solve_part_2(ids: Vec<u128>) -> u128 {
    let mut map_id: HashMap<u128, u128> = HashMap::new();

    for id in ids {
        *map_id.entry(id).or_insert(0) += 1;
    }

    let mut vec_id: Vec<_> = map_id.iter().collect();
    vec_id.sort_by(|a, b| a.1.cmp(b.1));
    let result = &vec_id[..3];
    let result: u128 = result.iter().map(|&(id, _)| id).product();

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_solve_part_1() {
        let input = vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];
        let result = solve_part_1(input);
        assert_eq!(result, 76 * 57 * 43);
    }

    #[test]
    fn example_solve_part_2() {
        let input = vec![
            57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
        ];
        let result = solve_part_2(input);
        assert_eq!(result, 45 * 78 * 55);
    }
}
