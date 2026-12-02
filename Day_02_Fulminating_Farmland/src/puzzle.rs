use crate::error::PuzzleError::{self, Invalid, Unexpected};

fn map_index(chr: char) -> Result<i8, PuzzleError> {
    let val = match chr {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => return Err(Invalid(format!("Invalid waypoint char: {}", chr))),
    };

    Ok(val)
}

/// Solve the puzzle!
///
/// Part 1:  Calculate sequential differences in character indexes, starting at 0 and wrapping at 6.
pub(crate) fn solve(input: Vec<String>) -> Result<(u32,), PuzzleError> {
    let [line] = input.as_slice() else {
        return Err(Invalid(format!(
            "Expected 1 line, found {} lines.",
            input.len()
        )));
    };

    let char_indicies = line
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

        running_total += u32::try_from(diff)
            .map_err(|_| Unexpected(format!("Unexpected negative diff value: {diff}")))?;

        last_index = idx
    }

    println!("Robot will take this many moves: {}", running_total);

    Ok((running_total,))
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::*;
    use crate::error::PuzzleError;

    #[test]
    fn test_good() {
        let expected: [(&'static str, u32); _] = [
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ];

        for (str, val) in expected {
            assert_eq!(solve(vec![str.to_owned()]).unwrap().0, val);
        }
    }

    #[test]
    fn test_bad() {
        assert_matches!(solve(vec![]), Err(PuzzleError::Invalid(_)));
        assert_matches!(
            solve(vec!["".to_owned(), "".to_owned()]),
            Err(PuzzleError::Invalid(_))
        );
        assert_matches!(solve(vec!["a".to_owned()]), Err(PuzzleError::Invalid(_)));
    }
}
