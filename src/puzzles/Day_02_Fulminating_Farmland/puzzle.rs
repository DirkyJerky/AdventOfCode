use crate::error::PuzzleError::{self, InvalidInput, UnexpectedSituation};

fn map_index(chr: char) -> Result<i8, PuzzleError> {
    let val = match chr {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => return Err(InvalidInput(format!("Invalid waypoint char: {}", chr))),
    };

    Ok(val)
}

pub fn solve(input: Vec<String>) -> Result<(), PuzzleError> {
    solution(input)?;

    Ok(())
}

/// Solve the puzzle!
///
/// Part 1:  Calculate sequential differences in character indexes, starting at 0 and wrapping at 6.
/// Part 2:  Rearrange the provided sequence to maximize the sequential differences, returning the total.
fn solution(input: Vec<String>) -> Result<(u32, u32), PuzzleError> {
    let [line] = input.as_slice() else {
        return Err(InvalidInput(format!(
            "Expected 1 line, found {} lines.",
            input.len()
        )));
    };

    fn total_seq_differences(str: &String) -> Result<u32, PuzzleError> {
        let char_indicies = str
            .chars()
            .map(|chr| map_index(chr))
            .collect::<Result<Vec<_>, _>>()?;

        let mut running_total: u32 = 0;
        let mut last_index: i8 = 0;

        for idx in char_indicies {
            let mut diff: i8 = idx - last_index;
            if diff <= 0 {
                diff += 6;
            }

            running_total += u32::try_from(diff).map_err(|_| {
                UnexpectedSituation(format!("Unexpected negative diff value: {diff}"))
            })?;

            last_index = idx
        }

        Ok(running_total)
    }

    let total = total_seq_differences(line)?;

    println!("Robot will take this many moves: {}", total);

    // Maximize by grouping all values, in the order `r,v,b,g,y,o`
    let mut chars = line.chars().collect::<Vec<_>>();

    chars.sort_by(|a, b| {
        let mut a = map_index(*a).expect("should have been valid earlier");
        let mut b = map_index(*b).expect("should have been valid earlier");

        if a == 0 {
            a = 6
        }

        if b == 0 {
            b = 6
        }

        b.cmp(&a)
    });

    let as_string: String = chars.into_iter().collect();

    let max_total = total_seq_differences(&as_string)?;

    println!(
        "Robot will take this many moves when rearranged: {}",
        max_total
    );

    Ok((total, max_total))
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::*;
    use crate::error::PuzzleError;

    #[test]
    fn test_good_part1() {
        let expected: [(&'static str, u32); _] = [
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ];

        for (str, val) in expected {
            assert_eq!(solution(vec![str.to_owned()]).unwrap().0, val);
        }
    }

    #[test]
    fn test_good_part2() {
        let expected: [(&'static str, u32); _] = [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];

        for (str, val) in expected {
            assert_eq!(solution(vec![str.to_owned()]).unwrap().1, val);
        }
    }

    #[test]
    fn test_bad() {
        assert_matches!(solve(vec![]), Err(PuzzleError::InvalidInput(_)));
        assert_matches!(
            solution(vec!["".to_owned(), "".to_owned()]),
            Err(PuzzleError::InvalidInput(_))
        );
        assert_matches!(
            solution(vec!["a".to_owned()]),
            Err(PuzzleError::InvalidInput(_))
        );
    }
}
