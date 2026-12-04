#![allow(non_camel_case_types)]
use clap::ValueEnum;

use crate::{error::PuzzleError, puzzles};

#[derive(ValueEnum, Clone, Debug, PartialEq)]
pub enum Puzzles {
    Day_01_Dusty_Shed,
    Day_02_Fulminating_Farmland,
    Day_03_Foggy_Forest,
}

impl Puzzles {
    pub fn solve(&self, input: Vec<String>) -> Result<(), PuzzleError> {
        match self {
            Puzzles::Day_01_Dusty_Shed => puzzles::Day_01_Dusty_Shed::solve(input),
            Puzzles::Day_02_Fulminating_Farmland => {
                puzzles::Day_02_Fulminating_Farmland::solve(input)
            }
            Puzzles::Day_03_Foggy_Forest => puzzles::Day_03_Foggy_Forest::solve(input),
        }
    }
}
