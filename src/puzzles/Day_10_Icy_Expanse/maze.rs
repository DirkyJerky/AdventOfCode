use std::{collections::HashMap, hash::Hash};

use pathfinding::directed::dijkstra::{dijkstra, dijkstra_all};

use crate::{error::PuzzleError, puzzles::Day_10_Icy_Expanse::grid::Grid};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GridEntry {
    Wall,
    Open,
    RobotStart,
    Goal,
}

impl Default for GridEntry {
    fn default() -> Self {
        GridEntry::Wall
    }
}

impl TryFrom<char> for GridEntry {
    type Error = PuzzleError;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        Ok(match value {
            '#' => GridEntry::Wall,
            '.' => GridEntry::Open,
            '@' => GridEntry::RobotStart,
            'S' => GridEntry::Goal,
            _ => {
                return Err(PuzzleError::InvalidInput(format!(
                    "Invalid char for grid: {value}"
                )));
            }
        })
    }
}

impl GridEntry {
    pub fn is_open(&self) -> bool {
        match self {
            GridEntry::Goal | GridEntry::Open | GridEntry::RobotStart => true,
            GridEntry::Wall => false,
        }
    }

    pub fn is_goal(&self) -> bool {
        match self {
            GridEntry::Goal => true,
            _ => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Maze {
    grid: Grid<GridEntry>,
}

#[derive(Debug, Clone, Copy)]
pub struct MazeLocation<'a> {
    maze: &'a Maze,
    x: usize,
    y: usize,
}

impl Maze {
    pub fn new(grid: Grid<GridEntry>) -> Result<Maze, PuzzleError> {
        if !&grid.iter().all(|(x, y, entry)| match (x, y) {
            (0, _) | (_, 0) => *entry == GridEntry::Wall,
            (1, 1) => *entry == GridEntry::RobotStart,
            (x, y) => {
                if x == 0 || x == grid.width() - 1 || y == 0 || y == grid.height() - 1 {
                    *entry == GridEntry::Wall
                } else if x == grid.width() - 2 && y == grid.height() - 2 {
                    *entry == GridEntry::Goal
                } else {
                    *entry == GridEntry::Wall || *entry == GridEntry::Open
                }
            }
        }) {
            return Err(PuzzleError::InvalidInput(
                "Invalid maze structure".to_owned(),
            ));
        } else {
            Ok(Maze { grid })
        }
    }

    pub fn start(&self) -> MazeLocation<'_> {
        MazeLocation {
            maze: &self,
            x: 1,
            y: 1,
        }
    }

    pub fn end(&self) -> MazeLocation<'_> {
        MazeLocation {
            maze: &self,
            x: self.grid.width() - 2,
            y: self.grid.height() - 2,
        }
    }

    pub fn goal_heuristic(&self) -> HashMap<(usize, usize), usize> {
        let goal = self.end();

        let visitor = dijkstra_all(&goal, |loc| loc.succ().into_iter().map(|l| (l, 1)));

        let mut distances = visitor
            .into_iter()
            .map(|(loc, (_, distance))| ((loc.x, loc.y), distance))
            .collect::<HashMap<_, _>>();

        distances.insert((goal.x(), goal.y()), 0);
        distances
    }

    pub fn distance_from_start_to_finish(&self) -> Result<isize, PuzzleError> {
        let start = self.start();

        let res = dijkstra(
            &start,
            |loc| loc.succ().into_iter().map(|l| (l, 1)),
            |loc| loc.is_goal(),
        );

        match res {
            Some((_path, cost)) => Ok(cost),
            None => Err(PuzzleError::UnexpectedSituation(
                "Unsolvable maze".to_owned(),
            )),
        }
    }
}

impl<'a> PartialEq for MazeLocation<'a> {
    fn eq(&self, other: &Self) -> bool {
        self.x == other.x && self.y == other.y
    }
}

impl<'a> Eq for MazeLocation<'a> {}

impl<'a> Hash for MazeLocation<'a> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.x.hash(state);
        self.y.hash(state);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}

impl Direction {
    fn offset(&self) -> (isize, isize) {
        match self {
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
        }
    }
}

impl<'a> MazeLocation<'a> {
    pub fn succ(&self) -> Vec<MazeLocation<'a>> {
        let mut succ = Vec::with_capacity(4);
        for (x, y) in [
            (self.x - 1, self.y),
            (self.x, self.y - 1),
            (self.x + 1, self.y),
            (self.x, self.y + 1),
        ] {
            if self.maze.grid.get(x, y).unwrap().is_open() {
                succ.push(MazeLocation {
                    maze: self.maze,
                    x,
                    y,
                })
            }
        }
        succ
    }

    pub fn is_goal(&self) -> bool {
        self.maze.grid.get(self.x, self.y).unwrap().is_goal()
    }

    pub fn do_move(&self, dir: Direction) -> MazeLocation<'a> {
        let offset = dir.offset();
        let (new_x, new_y) = (
            self.x.strict_add_signed(offset.0),
            self.y.strict_add_signed(offset.1),
        );
        if self.maze.grid.get(new_x, new_y).unwrap().is_open() {
            MazeLocation {
                maze: self.maze,
                x: new_x,
                y: new_y,
            }
        } else {
            self.clone()
        }
    }

    pub fn x(&self) -> usize {
        self.x
    }

    pub fn y(&self) -> usize {
        self.y
    }
}
