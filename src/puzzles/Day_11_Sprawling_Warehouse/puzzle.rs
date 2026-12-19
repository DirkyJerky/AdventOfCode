use crate::{
    error::PuzzleError,
    puzzles::Day_11_Sprawling_Warehouse::{int_set::IntegerSet, operation::Operation},
};

fn chain(val: i64, ops: &Vec<Operation>) -> i64 {
    ops.iter().fold(val, |acc, op| op.go(acc))
}

fn rev_chain(val: i64, ops: &Vec<Operation>) -> Result<IntegerSet<i64>, PuzzleError> {
    let mut current = IntegerSet::from_iter([val]);
    let mut count = 0usize;
    for op in ops.iter().rev() {
        println!("{}/{}", count, ops.len());
        count += 1;
        current = op.inverse_go(current)?;
        if current.is_empty() {
            break;
        }
    }
    Ok(current)
}

pub fn solve(input: Vec<String>) -> Result<(), PuzzleError> {
    let ops = input
        .into_iter()
        .map(Operation::try_from)
        .collect::<Result<Vec<_>, _>>()?;

    println!("Operator chain for 2026: {}", chain(2026, &ops));
    println!(
        "Reverse perator chain counts for 2026: {:?}",
        rev_chain(2026, &ops)?.len()
    );

    Ok(())
}
