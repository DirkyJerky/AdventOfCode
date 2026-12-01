use std::{io, num::ParseIntError};

use thiserror::Error;

#[derive(Error, Debug)]
pub enum PuzzleError {
    #[error("input error")]
    InptuError(#[from] io::Error),
    #[error("not an integer")]
    NotAnInteger(#[from] ParseIntError),
}
