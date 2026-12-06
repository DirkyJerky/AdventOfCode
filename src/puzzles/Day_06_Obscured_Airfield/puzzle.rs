use crate::{
    error::PuzzleError,
    puzzles::Day_06_Obscured_Airfield::grid_lights::{GridLightDefinition, GridLights},
};

use std::str::FromStr;

pub fn solve(input: Vec<String>) -> Result<(), PuzzleError> {
    let mut grid_lights = GridLights::new();

    for line in input {
        let defn = GridLightDefinition::from_str(line.as_str())?;

        grid_lights.add(&defn);
    }

    let middle = grid_lights.find_center()?;

    println!("Middle of grid is {middle}");

    Ok(())
}
