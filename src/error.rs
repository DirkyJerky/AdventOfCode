use std::{io, num::ParseIntError};

use thiserror::Error;

#[derive(Error, Debug)]
pub enum PuzzleError {
    #[error("IO error")]
    IOError(#[from] io::Error),
    #[error("Invalid input recieved: {0}")]
    InvalidInput(String),
    #[error("Something strange has occurred! Reason: {0}")]
    UnexpectedSituation(String),
    #[error("not an integer")]
    NotAnInteger(#[from] ParseIntError),
}
