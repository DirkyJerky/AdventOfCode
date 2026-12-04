use crate::{error::PuzzleError, puzzles::Day_04_Perilous_Pier::barcodes::BrokenBarcode};

pub fn solve(input: Vec<String>) -> Result<(), PuzzleError> {
    let mut num_instructions: usize = 0;

    let barcodes: Vec<BrokenBarcode> = input
        .iter()
        .cloned()
        .map(BrokenBarcode::new)
        .collect::<Result<Vec<_>, _>>()?;

    barcodes
        .iter()
        .for_each(|barcode| num_instructions += barcode.smallest_matching_pattern());

    println!("Number of instructions: {num_instructions}");

    let big_barcode = BrokenBarcode::new(input.join(""))?;

    println!(
        "Number of instructions for big barcode: {}",
        big_barcode.smallest_matching_pattern()
    );

    Ok(())
}
