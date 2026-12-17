use crate::{error::PuzzleError, puzzles::Day_11_Sprawling_Warehouse::operation::Operation};

fn chain(val: i64, ops: &Vec<Operation>) -> i64 {
    ops.iter().fold(val, |acc, op| op.go(acc))
}

pub fn solve(input: Vec<String>) -> Result<(), PuzzleError> {
    let ops = input
        .into_iter()
        .map(Operation::try_from)
        .collect::<Result<Vec<_>, _>>()?;

    println!("Operator chain for 2026: {}", chain(2026, &ops));

    Ok(())
}
