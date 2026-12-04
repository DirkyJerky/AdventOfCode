use crate::{error::PuzzleError, puzzles::Day_04_Perilous_Pier::barcodes::BrokenBarcode};

pub fn solve(input: Vec<String>) -> Result<(), PuzzleError> {
    let mut num_instructions: usize = 0;

    let barcodes: Vec<BrokenBarcode> = input
        .into_iter()
        .map(BrokenBarcode::new)
        .collect::<Result<Vec<_>, _>>()?;

    barcodes
        .iter()
        .for_each(|barcode| num_instructions += barcode.smallest_matching_pattern());

    println!("Number of instructions: {num_instructions}");

    Ok(())
}
