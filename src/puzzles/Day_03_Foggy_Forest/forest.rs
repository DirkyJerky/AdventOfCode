use crate::error::PuzzleError;
use bitvec::prelude::*;

pub struct Forest {
    width: usize,
    height: usize,
    rows: Vec<BitVec>,
}

impl Forest {
    pub fn parse(input: Vec<String>) -> Result<Self, PuzzleError> {
        let Some(width) = input.get(0).map(|s| s.len()) else {
            return Err(PuzzleError::InvalidInput(
                "Missing rows of the forest".to_owned(),
            ));
        };

        let height = input.len();

        let mut rows = Vec::with_capacity(input.len());

        for line in input {
            if line.len() != width {
                return Err(PuzzleError::InvalidInput(format!(
                    "Unexpected row length in the forest.  Expected {}, found {}",
                    width,
                    line.len()
                )));
            }
            rows.push(
                line.chars()
                    .map(|chr| match chr {
                        '#' => Ok(true),
                        '.' => Ok(false),
                        _ => Err(PuzzleError::InvalidInput(format!(
                            "Unexpected character found: {chr}"
                        ))),
                    })
                    .collect::<Result<BitVec<_>, _>>()?,
            )
        }

        Ok(Forest {
            width,
            height,
            rows,
        })
    }

    // Find the number of squares that exist.
    //
    // Squares are found by two steps of bitwise and operations.
    // The first merge combines rows, filtering for any viable pair of upper/lower corners that exist in both rows
    // The second merge combines the intermediate combined row with itself on an offset, filtering for viable pairs of upper/lower corner pairs.
    // Any ones in the final merge corresponds to a valid square.
    pub fn num_squares(&self) -> usize {
        let mut num_squares = 0;

        for first_row_idx in 0..self.height {
            for second_row_idx in (first_row_idx + 1)..self.height {
                let row_diff = second_row_idx - first_row_idx;

                let mut merged = self.rows[first_row_idx].clone() & &self.rows[second_row_idx];

                let mut shifted = merged.clone();
                shifted.shift_end(row_diff);

                merged &= shifted;

                num_squares += merged.count_ones();
            }
        }

        num_squares
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_squares() {
        // 2x2
        assert_eq!(
            Forest::parse(vec!["##".to_owned(), "##".to_owned()])
                .unwrap()
                .num_squares(),
            1
        );
        // 2x4
        assert_eq!(
            Forest::parse(vec!["####".to_owned(), "####".to_owned()])
                .unwrap()
                .num_squares(),
            3
        );
        // 3x3
        assert_eq!(
            Forest::parse(vec!["###".to_owned(), "###".to_owned(), "###".to_owned()])
                .unwrap()
                .num_squares(),
            5
        );
        // 4x4
        assert_eq!(
            Forest::parse(vec![
                "####".to_owned(),
                "####".to_owned(),
                "####".to_owned(),
                "####".to_owned()
            ])
            .unwrap()
            .num_squares(),
            14
        );
    }
}
