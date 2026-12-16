use std::collections::HashSet;

use crate::{
    error::PuzzleError,
    puzzles::Day_09_Peaceful_Parlor::{grid::Grid, grid_feature::Feature, parse::parse},
};

fn simple_resolution(
    grid: &mut Grid<Feature>,
    localized_to: Option<(usize, usize)>,
) -> Result<HashSet<(usize, usize)>, PuzzleError> {
    let mut points_to_check: HashSet<(usize, usize)> = HashSet::new();
    let mut modified_points = HashSet::new();

    match localized_to {
        Some((x, y)) => {
            for offset in [(-1, 0), (1, 0), (0, -1), (0, 1), (0, 0)] {
                if let (Some(x_off), Some(y_off)) = (
                    x.checked_add_signed(offset.0),
                    y.checked_add_signed(offset.1),
                ) {
                    points_to_check.insert((x_off, y_off));
                }
            }
        }
        None => {
            for (x, y, item) in &*grid {
                if *item == Feature::Open {
                    points_to_check.insert((x, y));
                }
            }
        }
    }

    while let Some((x, y)) = points_to_check.iter().next().copied() {
        points_to_check.take(&(x, y));

        if grid.get(x, y) != Some(&Feature::Open) {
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

            modified_points.insert((x, y));
        }
    }

    Ok(modified_points)
}

/// Returns all the points on a trace, and whether the loop is closed or not
fn trace(
    grid: &Grid<Feature>,
    at: (usize, usize),
) -> Result<(HashSet<(usize, usize)>, bool), PuzzleError> {
    let mut is_closed = true;
    let mut visited_points = HashSet::new();
    let mut next_points = HashSet::with_capacity(2);
    next_points.insert(at);

    while let Some(next) = next_points.iter().next().copied() {
        next_points.take(&next);
        visited_points.insert(next);
        let feature = grid
            .get(next.0, next.1)
            .ok_or_else(|| PuzzleError::UnexpectedSituation("Bad arg".to_owned()))?;

        if *feature == Feature::Obstacle || *feature == Feature::Open {
            is_closed = false;
        }

        for direction in feature.directions() {
            let offset = direction.offset();

            if let (Some(next_x), Some(next_y)) = (
                next.0.checked_add_signed(offset.0),
                next.1.checked_add_signed(offset.1),
            ) {
                if !visited_points.contains(&(next_x, next_y)) {
                    next_points.insert((next_x, next_y));
                }
            }
        }
    }

    Ok((visited_points, is_closed))
}

fn advanced_resolution(grid: &mut Grid<Feature>) -> Result<usize, PuzzleError> {
    let mut points_changed = 0;
    let mut points_to_check: HashSet<(usize, usize)> = HashSet::new();
    for (x, y, item) in &*grid {
        if *item == Feature::Open {
            points_to_check.insert((x, y));
        }
    }

    let total_valid_points = &grid
        .iter()
        .filter(|(_, _, v)| **v != Feature::Obstacle)
        .count();

    while let Some((x, y)) = points_to_check.iter().next().copied() {
        points_to_check.take(&(x, y));

        if grid.get(x, y) != Some(&Feature::Open) {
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

        let possible_values = grid
            .get(x, y)
            .unwrap()
            .possible_values(left, up, right, down);

        let valid_values: Vec<_> = possible_values
            .iter()
            .filter(|value| {
                let mut new_grid = grid.clone();
                new_grid.set(x, y, **value);
                let simple_resolution = simple_resolution(&mut new_grid, Some((x, y)));

                let Ok(mut changed_points) = simple_resolution else {
                    return false;
                };

                while let Some(changed_point) = changed_points.iter().next().copied() {
                    let Ok((traced_points, is_closed)) = trace(&new_grid, changed_point) else {
                        return false;
                    };

                    changed_points.retain(|v| !traced_points.contains(v));

                    if is_closed && traced_points.len() < *total_valid_points {
                        return false;
                    }
                }

                true
            })
            .collect();

        if let [valid_value] = valid_values.as_slice() {
            grid.set(x, y, **valid_value);
            points_changed += 1;

            if left.is_some() {
                points_to_check.insert((x - 1, y));
            }
            if up.is_some() {
                points_to_check.insert((x, y - 1));
            }
            points_to_check.insert((x + 1, y));
            points_to_check.insert((x, y + 1));
        };
    }

    Ok(points_changed)
}

pub fn solve(input: Vec<String>) -> Result<(), PuzzleError> {
    let mut grid = parse(input)?;

    fn value(grid: &Grid<Feature>) -> usize {
        grid.iter()
            .map(|(x, y, item)| (1 + y + x * 1000) * item.value())
            .sum()
    }

    println!("Grid before resolution, with value:");
    println!("Value: {}", value(&grid));
    println!("{grid:?}");

    let _ = simple_resolution(&mut grid, None)?;

    println!("Grid after simple resolution:");
    println!("Value: {}", value(&grid));
    println!("{grid:?}");

    while advanced_resolution(&mut grid)? > 0 {}

    println!("Grid after advanced resolution:");
    println!("Value: {}", value(&grid));
    println!("{grid:?}");

    Ok(())
}
