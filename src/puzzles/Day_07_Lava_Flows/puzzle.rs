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

    let shovel = map
        .get("SHOVEL")
        .map(|(x, y)| format!("({x},{y})"))
        .unwrap_or("<not found>".to_owned());
    let x = map
        .get("X")
        .map(|(x, y)| format!("({x},{y})"))
        .unwrap_or("<not found>".to_owned());

    println!("Shovel coordinates: {shovel}");
    println!("X coordinates: {x}");

    Ok(())
}
