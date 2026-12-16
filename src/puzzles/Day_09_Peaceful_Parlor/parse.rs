use crate::{
    error::PuzzleError,
    puzzles::Day_09_Peaceful_Parlor::{grid::Grid, grid_feature::Feature},
};

pub fn parse(input: Vec<String>) -> Result<Grid<Feature>, PuzzleError> {
    let Some(width) = input.get(0).map(|s| s.len()) else {
        return Err(PuzzleError::InvalidInput("Missing input".to_owned()));
    };

    let mut grid: Grid<Feature> = Grid::new(width, input.len(), Feature::Obstacle);

    for (y, line) in input.into_iter().enumerate() {
        for (x, char) in line.chars().enumerate() {
            let feature = Feature::try_from(char)?;
            grid.set(x, y, feature);
        }
    }

    Ok(grid)
}
