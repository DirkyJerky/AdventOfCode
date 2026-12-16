use std::fmt::Debug;

use crate::error::PuzzleError;

#[derive(Clone, Copy, PartialEq, Eq)]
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Connection {
    Connected,
    Maybe,
    NotConnected,
}

impl Connection {
    fn connections_min_max(&self) -> (usize, usize) {
        match self {
            Connection::Connected => (1, 1),
            Connection::Maybe => (0, 1),
            Connection::NotConnected => (0, 0),
        }
    }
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

        let left_connects = left
            .map(|f| f.connects(Direction::Right))
            .unwrap_or(Connection::NotConnected);
        let up_connects = up
            .map(|f| f.connects(Direction::Down))
            .unwrap_or(Connection::NotConnected);
        let right_connects = right
            .map(|f| f.connects(Direction::Left))
            .unwrap_or(Connection::NotConnected);
        let down_connects = down
            .map(|f| f.connects(Direction::Up))
            .unwrap_or(Connection::NotConnected);

        let (min_conns, max_conns) = [left_connects, up_connects, right_connects, down_connects]
            .into_iter()
            .map(|c| c.connections_min_max())
            .fold((0, 0), |acc, item| (acc.0 + item.0, acc.1 + item.1));

        if max_conns < 2 || min_conns > 2 {
            return Err(PuzzleError::UnexpectedSituation(format!(
                "Invalid connection range ({min_conns}, {max_conns})"
            )));
        }

        if max_conns == 2 {
            let new_self = match (left_connects, up_connects, right_connects, down_connects) {
                (
                    Connection::Maybe | Connection::Connected,
                    Connection::Maybe | Connection::Connected,
                    Connection::NotConnected,
                    Connection::NotConnected,
                ) => Feature::Left_Up,
                (
                    Connection::Maybe | Connection::Connected,
                    Connection::NotConnected,
                    Connection::Maybe | Connection::Connected,
                    Connection::NotConnected,
                ) => Feature::Left_Right,
                (
                    Connection::Maybe | Connection::Connected,
                    Connection::NotConnected,
                    Connection::NotConnected,
                    Connection::Maybe | Connection::Connected,
                ) => Feature::Left_Down,
                (
                    Connection::NotConnected,
                    Connection::Maybe | Connection::Connected,
                    Connection::Maybe | Connection::Connected,
                    Connection::NotConnected,
                ) => Feature::Up_Right,
                (
                    Connection::NotConnected,
                    Connection::Maybe | Connection::Connected,
                    Connection::NotConnected,
                    Connection::Maybe | Connection::Connected,
                ) => Feature::Up_Down,
                (
                    Connection::NotConnected,
                    Connection::NotConnected,
                    Connection::Maybe | Connection::Connected,
                    Connection::Maybe | Connection::Connected,
                ) => Feature::Right_Down,
                _ => unreachable!(),
            };

            *self = new_self;
            Ok(true)
        } else if min_conns == 2 {
            let new_self = match (left_connects, up_connects, right_connects, down_connects) {
                (
                    Connection::Connected,
                    Connection::Connected,
                    Connection::Maybe | Connection::NotConnected,
                    Connection::Maybe | Connection::NotConnected,
                ) => Feature::Left_Up,
                (
                    Connection::Connected,
                    Connection::Maybe | Connection::NotConnected,
                    Connection::Connected,
                    Connection::Maybe | Connection::NotConnected,
                ) => Feature::Left_Right,
                (
                    Connection::Connected,
                    Connection::Maybe | Connection::NotConnected,
                    Connection::Maybe | Connection::NotConnected,
                    Connection::Connected,
                ) => Feature::Left_Down,
                (
                    Connection::Maybe | Connection::NotConnected,
                    Connection::Connected,
                    Connection::Connected,
                    Connection::Maybe | Connection::NotConnected,
                ) => Feature::Up_Right,
                (
                    Connection::Maybe | Connection::NotConnected,
                    Connection::Connected,
                    Connection::Maybe | Connection::NotConnected,
                    Connection::Connected,
                ) => Feature::Up_Down,
                (
                    Connection::Maybe | Connection::NotConnected,
                    Connection::Maybe | Connection::NotConnected,
                    Connection::Connected,
                    Connection::Connected,
                ) => Feature::Right_Down,
                _ => unreachable!(),
            };

            *self = new_self;
            Ok(true)
        } else {
            Ok(false)
        }
    }
}
