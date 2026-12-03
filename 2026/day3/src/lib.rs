struct Map {
    length: usize,
    width: usize,
    flatted_tree_map: Vec<bool>,
}

impl From<&str> for Map {
    fn from(value: &str) -> Self {
        let mut length = 0;
        let mut width = 0;
        let mut flatted_tree_map = vec![];

        for line in value.lines() {
            length += 1;
            if width == 0 {
                width = line.len();
            }
            for position in line.chars() {
                flatted_tree_map.push(position == '#');
            }
        }

        Self {
            length,
            width,
            flatted_tree_map,
        }
    }
}

#[must_use]
pub fn solve_part_1(map: &str) -> u64 {
    let map = Map::from(map);
    let mut squares = 0;

    for (index, tree) in map.flatted_tree_map.iter().enumerate() {
        let x = index % map.width;
        let y = index / map.width;

        if *tree {
            let remaining_width = map.width - x - 1;
            let remaining_length = map.length - y - 1;
            let longest_side = remaining_width.min(remaining_length);
            for side in 1..=longest_side {
                if map.flatted_tree_map[y * map.width + x + side]
                    && map.flatted_tree_map[(y + side) * map.width + x]
                    && map.flatted_tree_map[(y + side) * map.width + x + side]
                {
                    squares += 1;
                }
            }
        }
    }

    squares
}

#[must_use]
pub fn solve_part_2(map: &str) -> u64 {
    let map = Map::from(map);
    let mut squares = 0;

    for (index, _tree) in map.flatted_tree_map.iter().enumerate() {
        let x = index % map.width;
        let y = index / map.width;
        let remaining_width = map.width - x - 1;
        let remaining_length = map.length - y - 1;
        let longest_side = remaining_width.min(remaining_length);

        for side in 1..=longest_side {
            for rotation in 0..side {
                if map.flatted_tree_map[y * map.width + x + rotation]
                    && map.flatted_tree_map[(y + rotation) * map.width + x + side]
                    && map.flatted_tree_map[(y + side - rotation) * map.width + x]
                    && map.flatted_tree_map[(y + side) * map.width + x + side - rotation]
                {
                    squares += 1;
                }
            }
        }
    }

    squares
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_solve_part_1() {
        // 1
        let input = "#...#
.....
.....
.....
#...#";
        let result = solve_part_1(input);
        assert_eq!(result, 1);
        let input = ".#..#
.....
.....
.#..#
.....";
        let result = solve_part_1(input);
        assert_eq!(result, 1);
        let input = ".....
.....
.##..
.##..
.....";
        let result = solve_part_1(input);
        assert_eq!(result, 1);
        let input = "#.###
.##.#
##.##
.#.#.
.##.#";
        let result = solve_part_1(input);
        assert_eq!(result, 1);
        // 2
        let input = "#..#
.##.
.##.
#..#";
        let result = solve_part_1(input);
        assert_eq!(result, 2);
        let input = "#...#
.....
..#.#
.....
#.#.#";
        let result = solve_part_1(input);
        assert_eq!(result, 2);
        let input = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
        let result = solve_part_1(input);
        assert_eq!(result, 2);
        let input = ".##..
.##.#
.....
#.##.
..##.";
        let result = solve_part_1(input);
        assert_eq!(result, 2);
        // 5
        let input = "#.#.#
.....
#.#.#
.....
#.#.#";
        let result = solve_part_1(input);
        assert_eq!(result, 5);
        // 30
        let input = "#####
#####
#####
#####
#####";
        let result = solve_part_1(input);
        assert_eq!(result, 30);
    }

    #[test]
    fn example_solve_part_2() {
        // 1
        let input = "#...#
.....
.....
.....
#...#";
        let result = solve_part_2(input);
        assert_eq!(result, 1);
        let input = ".#...
....#
.....
#....
...#.";
        let result = solve_part_2(input);
        assert_eq!(result, 1);
        let input = "..#..
.....
#...#
.....
..#..";
        let result = solve_part_2(input);
        assert_eq!(result, 1);
        let input = "....#..
.......
#......
.......
......#
.......
..#....";
        let result = solve_part_2(input);
        assert_eq!(result, 1);
        // 6
        let input = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
        let result = solve_part_2(input);
        assert_eq!(result, 6);
        let input = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
        let result = solve_part_2(input);
        assert_eq!(result, 6);
        // 5
        let input = "#.###
.##.#
##.##
.#.#.
.##.#";
        let result = solve_part_2(input);
        assert_eq!(result, 5);
        // 196
        let input = "#######
#######
#######
#######
#######
#######
#######";
        let result = solve_part_2(input);
        assert_eq!(result, 196);
    }
}
