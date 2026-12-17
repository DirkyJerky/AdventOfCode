use crate::{
    error::PuzzleError,
    puzzles::Day_10_Icy_Expanse::{grid::Grid, maze::GridEntry, maze_group::MazeGroup},
};

pub fn parse(input: Vec<String>) -> Result<Vec<MazeGroup>, PuzzleError> {
    let entry_lines: Vec<Vec<GridEntry>> = input
        .into_iter()
        .map(|str| {
            str.chars()
                .map(GridEntry::try_from)
                .collect::<Result<Vec<_>, _>>()
        })
        .collect::<Result<Vec<_>, _>>()?;

    let mut entry_line_iter = entry_lines.into_iter().peekable();

    let mut group: Vec<MazeGroup> = Vec::new();

    while entry_line_iter.peek().is_some() {
        let next_lines: Vec<_> = entry_line_iter
            .by_ref()
            .take_while(|line| line.len() > 0)
            .collect();
        if next_lines.len() == 0 {
            continue;
        }

        let width = next_lines[0].len();

        if !(next_lines.iter().all(|line| line.len() == width)) {
            return Err(PuzzleError::InvalidInput(
                "Mismatching line lengths for group".to_owned(),
            ));
        }

        let mut new_grid = Grid::new(width, next_lines.len(), GridEntry::Wall);

        for (y, line) in next_lines.into_iter().enumerate() {
            for (x, entry) in line.into_iter().enumerate() {
                new_grid.set(x, y, entry);
            }
        }

        let maze = MazeGroup::from_combined_grid(new_grid)?;

        group.push(maze);
    }

    Ok(group)
}
