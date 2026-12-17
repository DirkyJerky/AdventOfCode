use std::fmt;

#[derive(Clone, PartialEq, Eq)]
pub struct Grid<T> {
    width: usize,
    height: usize,
    data: Vec<T>,
}

impl<T> Grid<T> {
    pub fn new(width: usize, height: usize, default_val: T) -> Self
    where
        T: Clone,
    {
        Self {
            width,
            height,
            data: vec![default_val; width * height],
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn get(&self, x: usize, y: usize) -> Option<&T> {
        if x < self.width && y < self.height {
            Some(&self.data[y * self.width + x])
        } else {
            None
        }
    }

    pub fn get_mut(&mut self, x: usize, y: usize) -> Option<&mut T> {
        if x < self.width && y < self.height {
            let idx = y * self.width + x;
            Some(&mut self.data[idx])
        } else {
            None
        }
    }

    pub fn set(&mut self, x: usize, y: usize, value: T) -> bool {
        if let Some(cell) = self.get_mut(x, y) {
            *cell = value;
            true
        } else {
            false
        }
    }

    pub fn rows(&self) -> impl Iterator<Item = &[T]> {
        (0..self.height).map(move |y| &self.data[y * self.width..(y + 1) * self.width])
    }

    pub fn copy_subgrid(&self, x: usize, y: usize, width: usize, height: usize) -> Option<Grid<T>>
    where
        T: Clone + Default,
    {
        if x + width > self.width || y + height > self.height {
            return None;
        }

        let mut grid = Grid::new(width, height, Default::default());

        for new_x in 0..width {
            for new_y in 0..height {
                grid.set(
                    new_x,
                    new_y,
                    self.get(x + new_x, y + new_y).unwrap().clone(),
                );
            }
        }

        Some(grid)
    }
}

impl<T: fmt::Debug> fmt::Debug for Grid<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in self.rows() {
            write!(f, "|")?;
            for val in row {
                write!(f, "{val:?}")?;
            }
            writeln!(f, "|")?;
        }

        Ok(())
    }
}

pub struct GridIterator<'a, T> {
    next_x: usize,
    next_y: usize,
    grid: &'a Grid<T>,
}

impl<'a, T> Iterator for GridIterator<'a, T> {
    type Item = (usize, usize, &'a T);

    fn next(&mut self) -> Option<Self::Item> {
        match self.grid.get(self.next_x, self.next_y) {
            Some(item) => {
                let x = self.next_x;
                let y = self.next_y;

                self.next_x += 1;
                if self.next_x >= self.grid.width {
                    self.next_x = 0;
                    self.next_y += 1;
                }
                Some((x, y, item))
            }
            None => None,
        }
    }
}

impl<T> Grid<T> {
    pub fn iter(&self) -> GridIterator<'_, T> {
        GridIterator {
            next_x: 0,
            next_y: 0,
            grid: self,
        }
    }
}

impl<'a, T> IntoIterator for &'a Grid<T> {
    type IntoIter = GridIterator<'a, T>;
    type Item = (usize, usize, &'a T);

    fn into_iter(self) -> Self::IntoIter {
        GridIterator {
            next_x: 0,
            next_y: 0,
            grid: self,
        }
    }
}
