use std::{collections::HashMap, hash::Hash};

use pathfinding::directed::fringe::fringe;

use crate::{
    error::PuzzleError,
    puzzles::Day_10_Icy_Expanse::{
        grid::Grid,
        maze::{Direction, GridEntry, Maze, MazeLocation},
    },
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MazeGroup {
    mazes: Vec<(Maze, HashMap<(usize, usize), usize>)>,
}

impl MazeGroup {
    pub fn from_combined_grid(grid: Grid<GridEntry>) -> Result<Self, PuzzleError> {
        let mut robot_idxs = Vec::new();

        for robot_row_x in 0..grid.width() {
            if *grid.get(robot_row_x, 1).unwrap() == GridEntry::RobotStart {
                robot_idxs.push(robot_row_x)
            }
        }

        let mut maze_edge_idx = Vec::new();
        maze_edge_idx.extend(robot_idxs.into_iter().map(|v| v - 1));
        maze_edge_idx.push(grid.width() - 1);

        let mazes = maze_edge_idx
            .windows(2)
            .map(|pairs| {
                let left = pairs[0];
                let right = pairs[1];
                let new_grid = grid
                    .copy_subgrid(left, 0, right - left + 1, grid.height())
                    .ok_or_else(|| PuzzleError::UnexpectedSituation("Invalid grid".to_owned()))?;

                let maze = Maze::new(new_grid)?;
                let heuristic = maze.goal_heuristic();
                Ok((maze, heuristic))
            })
            .collect::<Result<Vec<_>, PuzzleError>>()?;

        Ok(MazeGroup { mazes })
    }

    pub fn path_counts(&self) -> Result<Vec<isize>, PuzzleError> {
        self.mazes
            .iter()
            .map(|(maze, _)| maze.distance_from_start_to_finish())
            .collect::<Result<Vec<_>, _>>()
    }

    pub fn start(&self) -> MazeGroupLocation<'_> {
        MazeGroupLocation {
            group: self,
            locations: self.mazes.iter().map(|(maze, _)| maze.start()).collect(),
        }
    }

    pub fn broadcast_count(&self) -> Result<usize, PuzzleError> {
        let start = self.start();

        let res = fringe(
            &start,
            |locs| locs.succ().into_iter().map(|l| (l, 1)),
            |locs| {
                locs.locations
                    .iter()
                    .zip(&locs.group.mazes)
                    .map(|(loc, (_, heuristic))| {
                        *heuristic
                            .get(&(loc.x(), loc.y()))
                            .expect("Robot position must be reachable from its goal")
                    })
                    .max()
                    .unwrap_or(0)
            },
            |locs| locs.is_goal(),
        );

        match res {
            Some((_path, cost)) => Ok(cost),
            None => Err(PuzzleError::UnexpectedSituation(
                "Unsolvable maze".to_owned(),
            )),
        }
    }
}

#[derive(Debug, Clone)]
pub struct MazeGroupLocation<'a> {
    group: &'a MazeGroup,
    locations: Vec<MazeLocation<'a>>,
}

impl<'a> PartialEq for MazeGroupLocation<'a> {
    fn eq(&self, other: &Self) -> bool {
        self.locations == other.locations
    }
}

impl<'a> Eq for MazeGroupLocation<'a> {}

impl<'a> Hash for MazeGroupLocation<'a> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.locations.hash(state);
    }
}

impl<'a> MazeGroupLocation<'a> {
    pub fn succ(&self) -> Vec<MazeGroupLocation<'a>> {
        [
            Direction::Down,
            Direction::Left,
            Direction::Right,
            Direction::Up,
        ]
        .into_iter()
        .map(|dir| MazeGroupLocation {
            group: self.group,
            locations: self.locations.iter().map(|loc| loc.do_move(dir)).collect(),
        })
        .filter(|group| group != self)
        .collect()
    }

    pub fn is_goal(&self) -> bool {
        self.locations.iter().all(|loc| loc.is_goal())
    }
}
