use std::{io, num::ParseIntError};

use thiserror::Error;

#[derive(Error, Debug)]
pub enum PuzzleError {
    #[error("io error")]
    IOError(#[from] io::Error),
    #[error("not an integer")]
    NotAnInteger(#[from] ParseIntError),
    #[error("{0}")]
    Invalid(String),
    #[error("{0}")]
    Unexpected(String),
}
