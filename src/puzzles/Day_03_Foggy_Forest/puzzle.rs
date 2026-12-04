use super::forest::Forest;
use crate::error::PuzzleError;

pub fn solve(input: Vec<String>) -> Result<(), PuzzleError> {
    let repr: Forest = Forest::parse(input)?;
    let num_squares = repr.num_squares();

    println!("Number of squares: {num_squares}");

    Ok(())
}
