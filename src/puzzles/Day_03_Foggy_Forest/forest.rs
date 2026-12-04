use crate::error::PuzzleError;
use bitvec::prelude::*;
use itertools::Itertools;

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

    /// Check if a tree exists at the provided coordinates.
    /// Returns true if the row/col coordinate pair is within the grid and is a tree, false otherwise.
    /// Returns Some(true) if the specified coordinate is a true, Some(false) otherwise.
    pub fn is_tree(&self, row: usize, col: usize) -> bool {
        self.rows
            .get(row)
            .map(|row| row.get(col).as_deref().copied().unwrap_or(false))
            .unwrap_or(false)
    }

    // Find the number of rotated squares that exist.
    //
    // Iterates over all possible combinations of squares, by iterating over every combination of "first" and "second" corners.
    // The third and fourth corners are calculated from the first two, being the next two corners counterclockwise in order from the first two.
    //
    // The "first" corner is picked arbitrarily from all available options
    // The second corner is picked arbitarily from all options that exist in the "3-oclock" up to (but not including) the "6-oclock" region relative to the first corner.
    //
    // These unique constraints during the selection process will ensure that every generated square is picked exactly once.
    pub fn num_rotated_squares(&self) -> usize {
        let mut num_rotated_squares = 0;

        for (first_row, first_col) in (0..self.height).cartesian_product(0..self.width) {
            if !self.is_tree(first_row, first_col) {
                continue;
            }

            // All entries relative to the first, in the "3-oclock" (inclusive) to "6-oclock" (exclusive) region
            for (second_row, second_col) in
                ((first_row)..self.height).cartesian_product((first_col + 1)..self.width)
            {
                if !self.is_tree(second_row, second_col) {
                    continue;
                }

                let row_diff = second_row - first_row;
                let col_diff = second_col - first_col;

                // Third and fourth corners are built from the above differences,
                // translated 90 degress and applied to the first and second corners to get the fourth and third corners respectively
                //
                // applied_row_diff = +col_diff
                // applied_col_diff = -row_diff

                let third_row = second_row + col_diff;
                let Some(third_col) = second_col.checked_sub(row_diff) else {
                    continue;
                };

                let fourth_row = first_row + col_diff;
                let Some(fourth_col) = first_col.checked_sub(row_diff) else {
                    continue;
                };

                if !self.is_tree(third_row, third_col) {
                    continue;
                }

                if !self.is_tree(fourth_row, fourth_col) {
                    continue;
                }

                num_rotated_squares += 1
            }
        }

        num_rotated_squares
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_squares() {
        let two_by_two = Forest::parse(vec!["##".to_owned(), "##".to_owned()]).unwrap();
        let two_by_four = Forest::parse(vec!["####".to_owned(), "####".to_owned()]).unwrap();
        let three_by_three =
            Forest::parse(vec!["###".to_owned(), "###".to_owned(), "###".to_owned()]).unwrap();
        let four_by_four = Forest::parse(vec![
            "####".to_owned(),
            "####".to_owned(),
            "####".to_owned(),
            "####".to_owned(),
        ])
        .unwrap();

        // 2x2
        assert_eq!(two_by_two.num_squares(), 1);
        assert_eq!(two_by_two.num_rotated_squares(), 1);
        // 2x4
        assert_eq!(two_by_four.num_squares(), 3);
        assert_eq!(two_by_four.num_rotated_squares(), 3);
        // 3x3
        assert_eq!(three_by_three.num_squares(), 5);
        assert_eq!(three_by_three.num_rotated_squares(), 6);
        // 4x4
        assert_eq!(four_by_four.num_squares(), 14);
        assert_eq!(four_by_four.num_rotated_squares(), 20);
    }
}
