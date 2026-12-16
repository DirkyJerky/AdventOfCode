use std::collections::HashSet;

use crate::{
    error::PuzzleError,
    puzzles::Day_09_Peaceful_Parlor::{grid_feature::Feature, parse::parse},
};

pub fn solve(input: Vec<String>) -> Result<(), PuzzleError> {
    let mut grid = parse(input)?;

    let mut points_to_check: HashSet<(usize, usize)> = HashSet::new();

    for (x, y, item) in &grid {
        if *item == Feature::Open {
            points_to_check.insert((x, y));
        }
    }

    println!("Grid before resolution:");
    println!("{grid:?}");

    while let Some((x, y)) = points_to_check.iter().next().copied() {
        points_to_check.take(&(x, y));

        if grid.get(x, y).is_none() {
            continue;
        }

        let left = x
            .checked_sub(1)
            .map(|x_m1| grid.get(x_m1, y))
            .flatten()
            .copied();
        let up = y
            .checked_sub(1)
            .map(|y_m1| grid.get(x, y_m1))
            .flatten()
            .copied();
        let right = grid.get(x + 1, y).copied();
        let down = grid.get(x, y + 1).copied();

        let did_change = grid
            .get_mut(x, y)
            .unwrap()
            .attempt_resolve(left, up, right, down)?;

        if did_change {
            if left.is_some() {
                points_to_check.insert((x - 1, y));
            }
            if up.is_some() {
                points_to_check.insert((x, y - 1));
            }
            points_to_check.insert((x + 1, y));
            points_to_check.insert((x, y + 1));
        }
    }

    println!("Grid after resolution:");
    println!("{grid:?}");

    let total_value: usize = grid
        .iter()
        .map(|(x, y, item)| (1 + y + x * 1000) * item.value())
        .sum();

    println!("Grid value: {total_value}");

    Ok(())
}
