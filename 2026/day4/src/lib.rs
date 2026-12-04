#[must_use]
pub fn solve_part_1(barcodes: &[String]) -> usize {
    let mut result = 0;

    'main: for barcode in barcodes {
        'size: for chunk_size in 1..=barcode.len() {
            let mut pattern = vec![b'?'; chunk_size];

            for chunk in barcode.as_bytes().chunks(chunk_size) {
                for (index, &c) in chunk.iter().enumerate() {
                    if c != b'?' {
                        if pattern[index] == b'?' {
                            pattern[index] = c;
                        } else if pattern[index] != c {
                            continue 'size;
                        }
                    }
                }
            }

            result += chunk_size;
            continue 'main;
        }
    }

    result
}

#[must_use]
pub fn solve_part_2(barcodes: &[String]) -> usize {
    solve_part_1(&[barcodes.concat()])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_solve_part_1() {
        let input = ["rgbrgbrgbr".to_string()];
        let result = solve_part_1(&input);
        assert_eq!(result, 3);
        let input = ["?rv".to_string()];
        let result = solve_part_1(&input);
        assert_eq!(result, 2);
        let input = ["o??v???y".to_string()];
        let result = solve_part_1(&input);
        assert_eq!(result, 5);
        let input = ["??bg?v??".to_string()];
        let result = solve_part_1(&input);
        assert_eq!(result, 4);
        let input = ["??b?????".to_string()];
        let result = solve_part_1(&input);
        assert_eq!(result, 1);
        let input = ["???".to_string()];
        let result = solve_part_1(&input);
        assert_eq!(result, 1);
        let input = [
            "rgbrgbrgbr".to_string(),
            "?rv".to_string(),
            "o??v???y".to_string(),
            "??bg?v??".to_string(),
            "??b?????".to_string(),
            "???".to_string(),
        ];
        let result = solve_part_1(&input);
        assert_eq!(result, 3 + 2 + 5 + 4 + 1 + 1);
    }

    #[test]
    fn example_solve_part_2() {
        let input = [
            "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r".to_string(),
        ];
        let result = solve_part_1(&input);
        assert_eq!(result, 16);
        let input = [
            "rro??".to_string(),
            "?g".to_string(),
            "?g???".to_string(),
            "??r?????".to_string(),
            "??g?".to_string(),
            "??".to_string(),
            "yy?v?o".to_string(),
            "???v".to_string(),
            "b?g??".to_string(),
            "?y??v?or".to_string(),
            "????r?o".to_string(),
            "??".to_string(),
            "?????".to_string(),
            "?r??v?r".to_string(),
        ];
        let result = solve_part_2(&input);
        assert_eq!(result, 16);
    }
}
