use crate::{
    error::PuzzleError,
    puzzles::Day_06_Obscured_Airfield::grid::{
        GridLightAssociationMap, GridLightDefinition, LightGrid,
    },
};

use std::str::FromStr;

pub fn solve(input: Vec<String>) -> Result<(), PuzzleError> {
    let defns = input
        .into_iter()
        .map(|line| GridLightDefinition::from_str(line.as_str()))
        .collect::<Result<Vec<_>, _>>()?;

    let map = GridLightAssociationMap::new(defns)?;

    let mut lights_grid = LightGrid::try_from(map)?;

    let middle = lights_grid
        .get_center()
        .ok_or_else(|| PuzzleError::UnexpectedSituation("Could not find middle".to_owned()))?;

    println!("Middle of grid is {middle}");

    let alignment_points = vec![(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
    lights_grid.align(&alignment_points)?;

    const TARGET: u32 = 2026;
    let (x, y) = lights_grid.get_coord(TARGET).ok_or_else(|| {
        PuzzleError::UnexpectedSituation(format!("Missing coordinate for {}", TARGET))
    })?;
    println!("Coordinates of 2026 is ({x}, {y})");

    Ok(())
}
