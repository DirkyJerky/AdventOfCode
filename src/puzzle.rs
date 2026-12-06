#![allow(non_camel_case_types)]
use clap::ValueEnum;

use crate::{error::PuzzleError, puzzles};

#[derive(ValueEnum, Clone, Debug, PartialEq)]
pub enum Puzzles {
    Day_01_Dusty_Shed,
    Day_02_Fulminating_Farmland,
    Day_03_Foggy_Forest,
    Day_04_Perilous_Pier,
    Day_05_Rhythmic_Factory,
    Day_06_Obscured_Airfield,
}

impl Puzzles {
    pub fn solve(&self, input: Vec<String>) -> Result<(), PuzzleError> {
        match self {
            Puzzles::Day_01_Dusty_Shed => puzzles::Day_01_Dusty_Shed::solve(input),
            Puzzles::Day_02_Fulminating_Farmland => {
                puzzles::Day_02_Fulminating_Farmland::solve(input)
            }
            Puzzles::Day_03_Foggy_Forest => puzzles::Day_03_Foggy_Forest::solve(input),
            Puzzles::Day_04_Perilous_Pier => puzzles::Day_04_Perilous_Pier::solve(input),
            Puzzles::Day_05_Rhythmic_Factory => puzzles::Day_05_Rhythmic_Factory::solve(input),
            Puzzles::Day_06_Obscured_Airfield => puzzles::Day_06_Obscured_Airfield::solve(input),
        }
    }
}
