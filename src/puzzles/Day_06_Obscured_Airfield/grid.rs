use std::{
    collections::{HashMap, HashSet},
    str::FromStr,
};

use nom::{
    Finish, IResult, Parser,
    character::complete::{char, u32 as parse_u32},
    combinator::{all_consuming, map},
    multi::separated_list0,
    sequence::separated_pair,
};

use itertools::Itertools;

use crate::error::PuzzleError;

/// A grid light and starting connections
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GridLightDefinition {
    from: u32,
    to: Vec<u32>,
}

impl FromStr for GridLightDefinition {
    type Err = PuzzleError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        fn parse(input: &str) -> IResult<&str, GridLightDefinition> {
            all_consuming(map(
                separated_pair(parse_u32, char('-'), separated_list0(char(','), parse_u32)),
                |(from, to)| GridLightDefinition { from, to },
            ))
            .parse(input)
        }

        parse(s)
            .finish()
            .map(|(_, def)| def)
            .map_err(|err| PuzzleError::InvalidInput(format!("Parse error: {}", err.to_string())))
    }
}

/// A full set of grid lights and with all resolved connections
#[derive(Debug, Clone)]
pub struct GridLightAssociationMap {
    connection_map: HashMap<u32, HashSet<u32>>,
    #[allow(dead_code)]
    corner_values: (u32, u32, u32, u32),
    border_values: Vec<u32>,
    edge_lengths: (usize, usize),
}

impl GridLightAssociationMap {
    pub fn new(defns: Vec<GridLightDefinition>) -> Result<Self, PuzzleError> {
        let mut connection_map = HashMap::with_capacity(defns.len());

        for defn in defns {
            connection_map
                .entry(defn.from)
                .or_insert_with(|| HashSet::with_capacity(4))
                .extend(defn.to.iter().copied());

            for to in defn.to {
                connection_map
                    .entry(to)
                    .or_insert_with(|| HashSet::with_capacity(4))
                    .insert(defn.from);
            }
        }

        Self::validate_connections(connection_map)
    }

    /// Check that
    /// - Every node has exactly 2 (corner), 3 (edge), or 4 (inner) connections
    /// - Exactly four corner nodes exist
    /// - All edge and corner nodes are connected in a single loop, and they form a "rectangle" of consistant side lengths
    ///
    /// Returns the 4 corner values
    fn validate_connections(
        connection_map: HashMap<u32, HashSet<u32>>,
    ) -> Result<Self, PuzzleError> {
        let mut corners = Vec::with_capacity(4);

        let Some(first_corner_val) = connection_map
            .iter()
            .filter(|(_, connections)| connections.len() == 2)
            .map(|(k, _)| k)
            .next()
        else {
            return Err(PuzzleError::UnexpectedSituation(format!(
                "Did not find a corner"
            )));
        };

        corners.push(*first_corner_val);

        let next_val = connection_map
            .get(first_corner_val)
            .unwrap()
            .iter()
            .next()
            .expect("checked corner is missing connections");

        if first_corner_val == next_val {
            return Err(PuzzleError::UnexpectedSituation(format!(
                "First corner references itself"
            )));
        }

        let mut edge_lengths = Vec::with_capacity(4);
        let mut snake_iter: (u32, u32) = (*first_corner_val, *next_val);
        let mut border_vals_set: HashSet<u32> = HashSet::new();
        let mut border_vals_list: Vec<u32> = Vec::new();
        let mut current_edge_length: usize = 1;

        loop {
            let (base, next) = snake_iter;
            if border_vals_set.contains(&base) {
                break;
            } else {
                border_vals_list.push(base);
                border_vals_set.insert(base);
            }

            current_edge_length += 1;

            let next_connections = connection_map.get(&next).unwrap();

            let mut next_next_iter = next_connections
                .iter()
                .filter(|v| **v != base && **v != next)
                .filter(|v| matches!(connection_map.get(&v).unwrap().len(), 2 | 3));

            let (Some(next_next), None) = (next_next_iter.next(), next_next_iter.next()) else {
                return Err(PuzzleError::UnexpectedSituation(format!(
                    "Border value {} has more than 1 next value",
                    next
                )));
            };

            match next_connections.len() {
                2 => {
                    edge_lengths.push(current_edge_length);
                    current_edge_length = 1;
                    if Some(&next) != corners.get(0) {
                        corners.push(next)
                    }
                }
                3 => {}
                _ => {
                    return Err(PuzzleError::UnexpectedSituation(format!(
                        "Border value with unexpected connection count {}",
                        next_connections.len()
                    )));
                }
            }

            snake_iter = (next, *next_next);
        }

        for (key, connections) in connection_map.iter() {
            match connections.len() {
                2 | 3 => {
                    if !border_vals_set.contains(&key) {
                        return Err(PuzzleError::UnexpectedSituation(format!(
                            "Found value not on traversed border, with value {}",
                            key
                        )));
                    }
                }
                4 => {}
                _ => {
                    return Err(PuzzleError::UnexpectedSituation(format!(
                        "Connection map found unexpected conn count, expected 2-4, found {}",
                        connections.len()
                    )));
                }
            }
        }

        let [e1, e2, e3, e4] = edge_lengths.as_slice() else {
            return Err(PuzzleError::UnexpectedSituation(format!(
                "Unexpected edge length count, expected 4, found {}",
                edge_lengths.len()
            )));
        };

        if e1 != e3 {
            return Err(PuzzleError::UnexpectedSituation(format!(
                "First and third edge length differ: {} {}",
                e1, e3
            )));
        }

        if e2 != e4 {
            return Err(PuzzleError::UnexpectedSituation(format!(
                "Second and fourth edge length differ: {} {}",
                e2, e4
            )));
        }

        let [c1, c2, c3, c4] = corners.as_slice() else {
            return Err(PuzzleError::UnexpectedSituation(format!(
                "Unexpected number of corners found, expected 4, found {}",
                corners.len()
            )));
        };

        Ok(GridLightAssociationMap {
            connection_map,
            corner_values: (*c1, *c2, *c3, *c4),
            border_values: border_vals_list,
            edge_lengths: (*e1, *e2),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid<T> {
    _width: usize,
    _height: usize,
    data: Vec<T>,
    transposed: bool,
}

impl<T> Grid<T> {
    pub fn new(width: usize, height: usize, default_val: T) -> Self
    where
        T: Clone,
    {
        Self {
            _width: width,
            _height: height,
            data: vec![default_val; width * height],
            transposed: false,
        }
    }

    pub fn width(&self) -> usize {
        if self.transposed {
            self._height
        } else {
            self._width
        }
    }

    pub fn height(&self) -> usize {
        if self.transposed {
            self._width
        } else {
            self._height
        }
    }

    fn inner_get(&self, x: usize, y: usize) -> Option<&T> {
        if x < self._width && y < self._height {
            Some(&self.data[y * self._width + x])
        } else {
            None
        }
    }

    pub fn get(&self, x: usize, y: usize) -> Option<&T> {
        let (x, y) = if self.transposed { (y, x) } else { (x, y) };
        self.inner_get(x, y)
    }

    fn inner_get_mut(&mut self, x: usize, y: usize) -> Option<&mut T> {
        if x < self._width && y < self._height {
            let idx = y * self._width + x;
            Some(&mut self.data[idx])
        } else {
            None
        }
    }

    pub fn get_mut(&mut self, x: usize, y: usize) -> Option<&mut T> {
        let (x, y) = if self.transposed { (y, x) } else { (x, y) };
        self.inner_get_mut(x, y)
    }

    pub fn set(&mut self, x: usize, y: usize, value: T) -> bool {
        if let Some(cell) = self.get_mut(x, y) {
            *cell = value;
            true
        } else {
            false
        }
    }

    fn inner_flip_horizontally(&mut self) {
        for row_idx in 0..self._height {
            let start = row_idx * self._width;
            self.data[start..start + self._width].reverse();
        }
    }

    fn inner_flip_vertically(&mut self) {
        for col_idx in 0..self._width {
            for row_idx in 0..(self._height / 2) {
                let opp_row_idx = self._height - 1 - row_idx;

                self.data.swap(
                    col_idx + row_idx * self._width,
                    col_idx + opp_row_idx * self._width,
                );
            }
        }
    }

    pub fn flip_horizontally(&mut self) {
        if self.transposed {
            self.inner_flip_vertically();
        } else {
            self.inner_flip_horizontally();
        }
    }

    pub fn flip_vertically(&mut self) {
        if self.transposed {
            self.inner_flip_horizontally();
        } else {
            self.inner_flip_vertically();
        }
    }

    pub fn flip_diagonally(&mut self) {
        self.transposed = !self.transposed;
    }
}

pub struct LightGrid {
    basis: (isize, isize),
    // Outer is by-row, inner is by column
    lights: Grid<u32>,
    coordinate_map: HashMap<u32, (isize, isize)>,
}

impl TryFrom<GridLightAssociationMap> for LightGrid {
    type Error = PuzzleError;

    fn try_from(map: GridLightAssociationMap) -> Result<Self, PuzzleError> {
        fn to_isize(val: usize) -> Result<isize, PuzzleError> {
            isize::try_from(val).map_err(|_| {
                PuzzleError::UnexpectedSituation(format!("Value not an isize: {}", val))
            })
        }

        let width = map.edge_lengths.0;
        let height = map.edge_lengths.1;
        let mut lights: Grid<u32> = Grid::new(width, height, 0);
        let mut coordinate_map: HashMap<u32, (isize, isize)> =
            HashMap::with_capacity(width * height);

        // Build first row
        let mut first_row_vals = map.border_values.iter().copied().take(width);
        for col_idx in 0..width {
            let val = first_row_vals.next().unwrap();
            lights.set(col_idx, 0, val);
            coordinate_map.insert(val, (to_isize(col_idx)?, 0));
        }

        // Build first column
        let mut first_col_vals_except_first =
            map.border_values.iter().rev().copied().take(height - 1);
        for row_idx in 1..height {
            let val = first_col_vals_except_first.next().unwrap();
            lights.set(0, row_idx, val);
            coordinate_map.insert(val, (0, to_isize(row_idx)?));
        }

        // Build subsequent rows, one at a time
        for row_idx in 1..height {
            for col_idx in 1..width {
                // Find the value at the coordinate pair.
                // It will be the single value that is
                // - Adjacent to the (filled) grid item above
                // - Adjacent to the (filled) grid item to the left
                // - Not equal to the (filled) grid item to the above+left
                let above_val = *lights.get(col_idx, row_idx - 1).unwrap();
                let left_val = *lights.get(col_idx - 1, row_idx).unwrap();
                let above_left_val = *lights.get(col_idx - 1, row_idx - 1).unwrap();

                let mut possible_vals = map
                    .connection_map
                    .get(&above_val)
                    .unwrap_or_else(|| panic!("Missing value for {above_val}. left_val = {left_val}, above_left_val = {above_left_val}, row_idx = {row_idx}, col_idx = {col_idx}"))
                    .intersection(map.connection_map.get(&left_val).unwrap())
                    .into_iter()
                    .filter(|v| **v != above_left_val);

                let (Some(expected_val), None) = (possible_vals.next(), possible_vals.next())
                else {
                    return Err(PuzzleError::UnexpectedSituation(format!(
                        "Multiple possible values for grid value at ({}, {})",
                        col_idx, row_idx
                    )));
                };

                lights.set(col_idx, row_idx, *expected_val);
                coordinate_map.insert(*expected_val, (to_isize(col_idx)?, to_isize(row_idx)?));
            }
        }

        Ok(LightGrid {
            basis: (0, 0),
            coordinate_map,
            lights,
        })
    }
}

impl LightGrid {
    // Get the center of this grid
    // Returns None an exact center cannot be located, which occurs
    // when either `width` or `height` is even
    pub fn get_center(&self) -> Option<u32> {
        if self.lights.width() % 2 == 0 || self.lights.height() % 2 == 0 {
            None
        } else {
            let x_midpoint = self.lights.width() / 2;
            let y_midpoint = self.lights.height() / 2;
            Some(*self.lights.get(x_midpoint, y_midpoint).unwrap())
        }
    }

    pub fn align(&mut self, points: &Vec<(u32, (isize, isize))>) -> Result<(), PuzzleError> {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        struct AlignmentPoint {
            val: u32,
            expected_point: (isize, isize),
            current_point: (isize, isize),
        }

        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        struct AlignmentPointDifference {
            vals: (u32, u32),
            expected_diff: (isize, isize),
            current_diff: (isize, isize),
        }

        let alignment_points = points
            .iter()
            .copied()
            .map(|(val, expected_point)| {
                let current_point = self
                    .coordinate_map
                    .get(&val)
                    .ok_or_else(|| {
                        PuzzleError::UnexpectedSituation(format!(
                            "Missing coordinate for point {}",
                            val
                        ))
                    })?
                    .clone();
                Ok(AlignmentPoint {
                    val,
                    expected_point,
                    current_point,
                })
            })
            .collect::<Result<Vec<AlignmentPoint>, PuzzleError>>()?;

        let alignment_pairs = alignment_points
            .iter()
            .cartesian_product(alignment_points.iter())
            .filter(|(a, b)| a != b)
            .map(|(point1, point2)| {
                let expected_diff = (
                    point2
                        .expected_point
                        .0
                        .checked_sub(point1.expected_point.0)?,
                    point2
                        .expected_point
                        .1
                        .checked_sub(point1.expected_point.1)?,
                );
                let current_diff = (
                    point2.current_point.0.checked_sub(point1.current_point.0)?,
                    point2.current_point.1.checked_sub(point1.current_point.1)?,
                );

                Some(AlignmentPointDifference {
                    vals: (point1.val, point2.val),
                    expected_diff,
                    current_diff,
                })
            })
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| PuzzleError::UnexpectedSituation("Invalid difference".to_owned()))?;

        if alignment_pairs.is_empty() {
            return Err(PuzzleError::UnexpectedSituation(
                "Not enough alignment points".to_owned(),
            ));
        }

        #[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
        struct NeededFlips {
            /// x <-> y
            diagonal: Option<bool>,
            /// x = !x
            horizontal: Option<bool>,
            /// y = !y
            vertical: Option<bool>,
        }

        impl NeededFlips {
            fn merge(self, other: Self) -> Option<Self> {
                fn compose(a: Option<bool>, b: Option<bool>) -> Option<Option<bool>> {
                    match (a, b) {
                        (Some(a), Some(b)) if a == b => Some(Some(a)),
                        (Some(a), Some(b)) if a != b => None,
                        (Some(a), None) => Some(Some(a)),
                        (None, Some(b)) => Some(Some(b)),
                        (None, None) => Some(None),
                        _ => unreachable!(),
                    }
                }
                Some(NeededFlips {
                    diagonal: compose(self.diagonal, other.diagonal)?,
                    horizontal: compose(self.horizontal, other.horizontal)?,
                    vertical: compose(self.vertical, other.vertical)?,
                })
            }
        }

        let mut needed_flips = NeededFlips::default();

        for pair in &alignment_pairs {
            let current = (pair.current_diff.0.abs(), pair.current_diff.1.abs());
            let expected = (pair.expected_diff.0.abs(), pair.expected_diff.1.abs());
            let diagonal = match (current == expected, current == (expected.1, expected.0)) {
                (true, true) => None,
                (true, false) => Some(false),
                (false, true) => Some(true),
                (false, false) => {
                    return Err(PuzzleError::UnexpectedSituation(
                        "Transformation not possible: Points unalignable".to_owned(),
                    ));
                }
            };
            needed_flips = needed_flips
                .merge(NeededFlips {
                    diagonal,
                    ..Default::default()
                })
                .ok_or_else(|| {
                    PuzzleError::UnexpectedSituation(
                        "Transformation not possible: Conflicting necessary flips".to_owned(),
                    )
                })?;
        }

        let Some(flip_diagonal) = needed_flips.diagonal else {
            return Err(PuzzleError::UnexpectedSituation(
                "Unable to align: Cannot determine necessity of diagonal flip".to_owned(),
            ));
        };

        // Reflections are measured in the axes after the diagonal flip.
        for pair in &alignment_pairs {
            let current = if flip_diagonal {
                (pair.current_diff.1, pair.current_diff.0)
            } else {
                pair.current_diff
            };
            let expected = pair.expected_diff;
            needed_flips = needed_flips
                .merge(NeededFlips {
                    diagonal: Some(flip_diagonal),
                    horizontal: (current.0 != 0).then_some(current.0 != expected.0),
                    vertical: (current.1 != 0).then_some(current.1 != expected.1),
                })
                .ok_or_else(|| {
                    PuzzleError::UnexpectedSituation(
                        "Transformation not possible: Conflicting necessary flips".to_owned(),
                    )
                })?;
        }

        let Some(flip_horizontal) = needed_flips.horizontal else {
            return Err(PuzzleError::UnexpectedSituation(
                "Unable to align: Cannot determine necessity of horizontal flip".to_owned(),
            ));
        };

        let Some(flip_vertical) = needed_flips.vertical else {
            return Err(PuzzleError::UnexpectedSituation(
                "Unable to align: Cannot determine necessity of vertical flip".to_owned(),
            ));
        };

        if flip_diagonal {
            self.lights.flip_diagonally();
            self.coordinate_map
                .values_mut()
                .for_each(|v| *v = (v.1, v.0));
        }

        // `as isize` is assumed safe here
        if flip_horizontal {
            self.lights.flip_horizontally();
            self.coordinate_map
                .values_mut()
                .for_each(|v| *v = (self.lights.width() as isize - 1 - v.0, v.1));
        }

        if flip_vertical {
            self.lights.flip_vertically();
            self.coordinate_map
                .values_mut()
                .for_each(|v| *v = (v.0, self.lights.height() as isize - 1 - v.1));
        }

        let (first_id, expected) = points[0];
        let actual = self.coordinate_map[&first_id];
        let basis = (
            expected.0.checked_sub(actual.0).ok_or_else(|| {
                PuzzleError::UnexpectedSituation("Overflow calculating alignment basis".to_owned())
            })?,
            expected.1.checked_sub(actual.1).ok_or_else(|| {
                PuzzleError::UnexpectedSituation("Overflow calculating alignment basis".to_owned())
            })?,
        );

        self.coordinate_map
            .values_mut()
            .for_each(|v| *v = (v.0 + basis.0, v.1 + basis.1));

        self.basis = basis;

        for (val, expected) in points {
            if self.get_coord(*val) != Some(expected) {
                return Err(PuzzleError::UnexpectedSituation(format!(
                    "Alignment validation failed for point {val}"
                )));
            }
        }

        Ok(())
    }

    pub fn get_coord(&self, val: u32) -> Option<&(isize, isize)> {
        self.coordinate_map.get(&val)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_alignment_all_orientations() {
        for diagonal in [false, true] {
            for horizontal in [false, true] {
                for vertical in [false, true] {
                    let mut lights = Grid::new(4, 3, 0);
                    let mut coordinate_map = HashMap::new();
                    for y in 0..3 {
                        for x in 0..4 {
                            let val = (y * 4 + x + 1) as u32;
                            lights.set(x, y, val);
                            coordinate_map.insert(val, (x as isize, y as isize));
                        }
                    }
                    let mut grid = LightGrid {
                        basis: (0, 0),
                        lights,
                        coordinate_map,
                    };
                    let (width, height) = if diagonal { (3, 4) } else { (4, 3) };
                    let transform = |x: isize, y: isize| {
                        let (x, y) = if diagonal { (y, x) } else { (x, y) };
                        let x = if horizontal { width - 1 - x } else { x };
                        let y = if vertical { height - 1 - y } else { y };
                        (x + 47, y - 30)
                    };

                    let points = vec![
                        (1, transform(0, 0)),
                        (4, transform(3, 0)),
                        (9, transform(0, 2)),
                    ];
                    grid.align(&points).unwrap();
                    for y in 0..3 {
                        for x in 0..4 {
                            let val = (y * 4 + x + 1) as u32;
                            let expected = transform(x, y);
                            assert_eq!(grid.get_coord(val), Some(&expected));
                            assert_eq!(
                                grid.lights.get(
                                    (expected.0 - grid.basis.0) as usize,
                                    (expected.1 - grid.basis.1) as usize,
                                ),
                                Some(&val),
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn test_example() {
        let connections: [&'static str; _] =
            ["7-8", "6-9,8", "1-4,6", "5-7,6,2", "9-2,4", "3-1", "8-3"];

        let grid = GridLightAssociationMap::new(
            connections
                .into_iter()
                .map(|v| GridLightDefinition::from_str(v))
                .collect::<Result<Vec<_>, _>>()
                .unwrap(),
        );

        let grid = match grid {
            Ok(grid) => grid,
            Err(err) => panic!("Error parsing grid: {:?}", err),
        };

        assert_eq!(
            HashSet::from([
                grid.corner_values.0,
                grid.corner_values.1,
                grid.corner_values.2,
                grid.corner_values.3
            ]),
            HashSet::from([2, 3, 4, 7])
        );

        assert_eq!(
            grid.border_values.iter().copied().collect::<HashSet<_>>(),
            HashSet::from([1, 2, 3, 4, 5, 7, 8, 9])
        );

        assert_eq!(grid.edge_lengths, (3, 3));
    }

    #[test]
    fn test_small() {
        let connections: [&'static str; _] = ["1-2,3", "2-4", "3-4"];

        let grid = GridLightAssociationMap::new(
            connections
                .into_iter()
                .map(|v| GridLightDefinition::from_str(v))
                .collect::<Result<Vec<_>, _>>()
                .unwrap(),
        );

        let grid = match grid {
            Ok(grid) => grid,
            Err(err) => panic!("Error parsing grid: {:?}", err),
        };

        assert_eq!(
            HashSet::from([
                grid.corner_values.0,
                grid.corner_values.1,
                grid.corner_values.2,
                grid.corner_values.3
            ]),
            HashSet::from([1, 2, 3, 4])
        );

        assert_eq!(
            grid.border_values.iter().copied().collect::<HashSet<_>>(),
            HashSet::from([1, 2, 3, 4])
        );

        assert_eq!(grid.edge_lengths, (2, 2));
    }
}
