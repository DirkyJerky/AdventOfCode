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
    Day_07_Lava_Flows,
    Day_08_Word_Pass,
    Day_09_Peaceful_Parlor,
    Day_10_Icy_Expanse,
    Day_11_Sprawling_Warehouse,
    Day_12_Unfathomable_Workshop,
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
            Puzzles::Day_07_Lava_Flows => puzzles::Day_07_Lava_Flows::solve(input),
            Puzzles::Day_08_Word_Pass => puzzles::Day_08_Word_Pass::solve(input),
            Puzzles::Day_09_Peaceful_Parlor => puzzles::Day_09_Peaceful_Parlor::solve(input),
            Puzzles::Day_10_Icy_Expanse => puzzles::Day_10_Icy_Expanse::solve(input),
            Puzzles::Day_11_Sprawling_Warehouse => {
                puzzles::Day_11_Sprawling_Warehouse::solve(input)
            }
            Puzzles::Day_12_Unfathomable_Workshop => {
                puzzles::Day_12_Unfathomable_Workshop::solve(input)
            }
        }
    }
}
