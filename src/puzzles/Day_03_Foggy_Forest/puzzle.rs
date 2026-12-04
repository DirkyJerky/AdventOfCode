use super::forest::Forest;
use crate::error::PuzzleError;

pub fn solve(input: Vec<String>) -> Result<(), PuzzleError> {
    let repr: Forest = Forest::parse(input)?;
    let num_squares = repr.num_squares();

    println!("Number of squares: {num_squares}");

    let num_rotated_squares = repr.num_rotated_squares();

    println!("Number of rotated squares: {num_rotated_squares}");

    Ok(())
}
