use std::fmt::Debug;

use itertools::Itertools;

use crate::error::PuzzleError;

#[allow(non_camel_case_types)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Feature {
    Obstacle,
    Open,
    Left_Up,
    Left_Right,
    Left_Down,
    Up_Right,
    Up_Down,
    Right_Down,
}

impl Debug for Feature {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let chr: char = match self {
            Feature::Left_Down => '╗',
            Feature::Left_Right => '═',
            Feature::Left_Up => '╝',
            Feature::Obstacle => '▓',
            Feature::Open => '·',
            Feature::Right_Down => '╔',
            Feature::Up_Down => '║',
            Feature::Up_Right => '╚',
        };
        write!(f, "{}", chr)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Left,
    Up,
    Right,
    Down,
}

impl Direction {
    pub fn offset(&self) -> (isize, isize) {
        match self {
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
            Direction::Up => (0, -1),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Connection {
    Connected,
    Maybe,
    NotConnected,
}

impl TryFrom<char> for Feature {
    type Error = PuzzleError;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        Ok(match value {
            '#' => Feature::Obstacle,
            '.' => Feature::Open,
            'J' => Feature::Left_Up,
            '-' => Feature::Left_Right,
            '7' => Feature::Left_Down,
            'L' => Feature::Up_Right,
            '|' => Feature::Up_Down,
            'F' => Feature::Right_Down,
            _ => {
                return Err(PuzzleError::InvalidInput(format!(
                    "Invalid character for feature: {value}"
                )));
            }
        })
    }
}

impl Feature {
    pub fn value(&self) -> usize {
        match self {
            Feature::Obstacle | Feature::Open => 0,
            Feature::Up_Down => 2,
            Feature::Left_Right => 3,
            Feature::Right_Down => 5,
            Feature::Left_Down => 7,
            Feature::Up_Right => 11,
            Feature::Left_Up => 13,
        }
    }

    pub fn directions(&self) -> Vec<Direction> {
        match self {
            Feature::Open | Feature::Obstacle => vec![],
            Feature::Left_Down => vec![Direction::Left, Direction::Down],
            Feature::Left_Up => vec![Direction::Left, Direction::Up],
            Feature::Left_Right => vec![Direction::Left, Direction::Right],
            Feature::Up_Right => vec![Direction::Up, Direction::Right],
            Feature::Up_Down => vec![Direction::Up, Direction::Down],
            Feature::Right_Down => vec![Direction::Right, Direction::Down],
        }
    }

    pub fn from_directions(dir1: Direction, dir2: Direction) -> Self {
        match (dir1, dir2) {
            (Direction::Left, Direction::Up) | (Direction::Up, Direction::Left) => Self::Left_Up,
            (Direction::Left, Direction::Right) | (Direction::Right, Direction::Left) => {
                Self::Left_Right
            }
            (Direction::Left, Direction::Down) | (Direction::Down, Direction::Left) => {
                Self::Left_Down
            }
            (Direction::Up, Direction::Right) | (Direction::Right, Direction::Up) => Self::Up_Right,
            (Direction::Up, Direction::Down) | (Direction::Down, Direction::Up) => Self::Up_Down,
            (Direction::Right, Direction::Down) | (Direction::Down, Direction::Right) => {
                Self::Right_Down
            }
            _ => panic!("A pipe requires two distinct directions: {dir1:?}, {dir2:?}"),
        }
    }

    fn connects(&self, direction: Direction) -> Connection {
        match (direction, self) {
            (_, Feature::Open) => Connection::Maybe,
            (Direction::Left, Feature::Left_Down | Feature::Left_Right | Feature::Left_Up) => {
                Connection::Connected
            }
            (Direction::Up, Feature::Left_Up | Feature::Up_Down | Feature::Up_Right) => {
                Connection::Connected
            }
            (Direction::Right, Feature::Left_Right | Feature::Right_Down | Feature::Up_Right) => {
                Connection::Connected
            }
            (Direction::Down, Feature::Left_Down | Feature::Up_Down | Feature::Right_Down) => {
                Connection::Connected
            }
            (_, _) => Connection::NotConnected,
        }
    }

    pub fn possible_values(
        &self,
        left: Option<Feature>,
        up: Option<Feature>,
        right: Option<Feature>,
        down: Option<Feature>,
    ) -> Vec<Feature> {
        if *self != Feature::Open {
            return vec![*self];
        }

        let left_connect = left
            .map(|f| f.connects(Direction::Right))
            .unwrap_or(Connection::NotConnected);
        let up_connect = up
            .map(|f| f.connects(Direction::Down))
            .unwrap_or(Connection::NotConnected);
        let right_connect = right
            .map(|f| f.connects(Direction::Left))
            .unwrap_or(Connection::NotConnected);
        let down_connect = down
            .map(|f| f.connects(Direction::Up))
            .unwrap_or(Connection::NotConnected);

        let mut must_connect = Vec::with_capacity(4);
        let mut may_connect = Vec::with_capacity(4);

        for (dir, connect) in [
            (Direction::Left, left_connect),
            (Direction::Up, up_connect),
            (Direction::Right, right_connect),
            (Direction::Down, down_connect),
        ] {
            match connect {
                Connection::Connected => must_connect.push(dir),
                Connection::Maybe => may_connect.push(dir),
                Connection::NotConnected => {}
            }
        }

        if must_connect.len() > 2 {
            vec![]
        } else if let [dir1, dir2] = must_connect.as_slice() {
            vec![Feature::from_directions(*dir1, *dir2)]
        } else if let [dir1] = must_connect.as_slice() {
            may_connect
                .into_iter()
                .map(|dir2| Feature::from_directions(*dir1, dir2))
                .collect()
        } else {
            may_connect
                .iter()
                .array_combinations()
                .filter_map(|[dir1, dir2]| {
                    if dir1 != dir2 {
                        Some(Feature::from_directions(*dir1, *dir2))
                    } else {
                        None
                    }
                })
                .collect()
        }
    }

    /// Attempt to resolve what this location has to be, according to the value of its neighbors.
    /// Returns Ok(true) if the value was updated from Open to a specific value
    /// Returns Ok(false) if the value was not updated
    /// Returns Err(...) if an invalid state occurs
    pub fn attempt_resolve(
        &mut self,
        left: Option<Feature>,
        up: Option<Feature>,
        right: Option<Feature>,
        down: Option<Feature>,
    ) -> Result<bool, PuzzleError> {
        if *self != Feature::Open {
            return Ok(false);
        }

        let possible_values = self.possible_values(left, up, right, down);

        if possible_values.is_empty() {
            return Err(PuzzleError::UnexpectedSituation(format!(
                "No connections possible for location"
            )));
        }

        if let [feature] = possible_values.as_slice() {
            *self = *feature;
            Ok(true)
        } else {
            Ok(false)
        }
    }
}
