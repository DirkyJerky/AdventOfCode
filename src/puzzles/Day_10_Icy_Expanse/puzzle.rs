use crate::{error::PuzzleError, puzzles::Day_10_Icy_Expanse::parse::parse};

pub fn solve(input: Vec<String>) -> Result<(), PuzzleError> {
    let groups = parse(input)?;

    let mut normal_product: isize = 1;

    for group in groups.iter() {
        let total_steps = group.path_counts()?;
        println!("Steps: {total_steps:?}");
        normal_product *= total_steps.into_iter().sum::<isize>();
    }

    println!("Total normal product: {normal_product}");

    let mut broadcast_product: usize = 1;

    for group in groups.iter() {
        let broadcast_count = group.broadcast_count()?;
        println!("Steps: {broadcast_count:?}");
        broadcast_product *= broadcast_count;
    }

    println!("Total broadcast product: {broadcast_product}");

    Ok(())
}
