use std::{
    fs::File,
    io::{BufRead, BufReader},
    path::PathBuf,
};

use clap::Parser;

mod puzzle;
use puzzle::solve;

mod error;
use error::PuzzleError;

/// Check if a file exist at the provided path
fn file_exists(path_str: &str) -> Result<PathBuf, String> {
    let path = PathBuf::from(path_str);
    if path.is_file() {
        Ok(path)
    } else {
        Err(format!("File does not exist: {}", path_str))
    }
}

/// Accepts the puzzle input as a command line argument
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// File containing puzzle input
    #[arg(short, long, value_parser = file_exists)]
    file: PathBuf,
}

/// Read the input file and pass the input to the puzzle
fn main() -> Result<(), PuzzleError> {
    let args = Args::parse();

    let file = File::open(args.file)?;

    let lines = BufReader::new(file)
        .lines()
        .collect::<Result<Vec<_>, _>>()?;

    solve(lines)?;

    Ok(())
}
