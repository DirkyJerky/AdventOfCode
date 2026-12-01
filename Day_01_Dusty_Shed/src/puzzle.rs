use crate::error::PuzzleError;

/// Solve the puzzle!
pub(crate) fn solve(input: Vec<String>) -> Result<(), PuzzleError> {
    let numbers: Vec<u32> = input
        .into_iter()
        .map(|line| line.trim().parse::<u32>())
        .collect::<Result<Vec<_>, _>>()?;

    println!(
        "Found input with {} lines.  Will solve, I promise!",
        numbers.len(),
    );

    Ok(())
}
