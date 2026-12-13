use crate::{
    error::PuzzleError,
    puzzles::Day_07_Lava_Flows::location::{LocationMap, LocationSpecification},
};

pub fn solve(input: Vec<String>) -> Result<(), PuzzleError> {
    let defns = input
        .iter()
        .map(|line| LocationSpecification::parse(line.as_str()))
        .collect::<Result<Vec<_>, _>>()?;

    let mut map = LocationMap::new(defns);

    map.resolve()?;

    let (x, y) = map.get("SHOVEL").unwrap();

    println!("Shovel coordinates: ({x}, {y})");

    Ok(())
}
