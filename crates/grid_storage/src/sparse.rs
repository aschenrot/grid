use crate::{GridBounds, GridSample2D};
use grid_math::{GridCoord2, GridCoord3, GridRect, GridSize2};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SparseGrid2D<T> {
    cells: BTreeMap<GridCoord2, T>,
}

impl<T> SparseGrid2D<T> {
    pub fn new() -> Self {
        Self {
            cells: BTreeMap::new(),
        }
    }

    pub fn get(&self, coord: GridCoord2) -> Option<&T> {
        self.cells.get(&coord)
    }

    pub fn get_mut(&mut self, coord: GridCoord2) -> Option<&mut T> {
        self.cells.get_mut(&coord)
    }

    pub fn set(&mut self, coord: GridCoord2, value: T) -> Option<T> {
        self.cells.insert(coord, value)
    }

    pub fn remove(&mut self, coord: GridCoord2) -> Option<T> {
        self.cells.remove(&coord)
    }

    pub fn contains(&self, coord: GridCoord2) -> bool {
        self.cells.contains_key(&coord)
    }

    pub fn len(&self) -> usize {
        self.cells.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    pub fn clear(&mut self) {
        self.cells.clear();
    }

    pub fn bounds_rect(&self) -> Option<GridRect> {
        self.try_rect()
    }

    pub fn iter_cells(&self) -> impl Iterator<Item = (GridCoord2, &T)> {
        self.cells.iter().map(|(coord, cell)| (*coord, cell))
    }
}

impl<T> GridSample2D for SparseGrid2D<T> {
    type Cell = T;

    fn sample(&self, coord: GridCoord2) -> Option<&T> {
        self.get(coord)
    }
}

impl<T> GridBounds for SparseGrid2D<T> {
    fn min(&self) -> GridCoord2 {
        let mut iter = self.cells.keys();
        let Some(first) = iter.next() else {
            return GridCoord2::ZERO;
        };

        iter.fold(*first, |min, coord| {
            GridCoord2::new(min.x.min(coord.x), min.y.min(coord.y))
        })
    }

    fn max_exclusive(&self) -> GridCoord2 {
        self.try_max_exclusive()
            .expect("sparse bounds exceed coordinate range")
    }

    fn try_max_exclusive(&self) -> Option<GridCoord2> {
        match self.max_inclusive() {
            Some(max) => max.checked_offset(1, 1),
            None => Some(GridCoord2::ZERO),
        }
    }

    fn max_inclusive(&self) -> Option<GridCoord2> {
        self.cells
            .keys()
            .copied()
            .reduce(|max, coord| GridCoord2::new(max.x.max(coord.x), max.y.max(coord.y)))
    }

    fn try_rect(&self) -> Option<GridRect> {
        if self.is_empty() {
            return None;
        }

        let min = self.min();
        let max = GridCoord2::new(
            self.cells
                .keys()
                .map(|coord| coord.x)
                .max()?
                .checked_add(1)?,
            self.cells
                .keys()
                .map(|coord| coord.y)
                .max()?
                .checked_add(1)?,
        );
        let width = usize::try_from(i64::from(max.x) - i64::from(min.x)).ok()?;
        let height = usize::try_from(i64::from(max.y) - i64::from(min.y)).ok()?;

        Some(GridRect::new(min, GridSize2::new(width, height)))
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SparseGrid3D<T> {
    cells: BTreeMap<GridCoord3, T>,
}

impl<T> SparseGrid3D<T> {
    pub fn new() -> Self {
        Self {
            cells: BTreeMap::new(),
        }
    }

    pub fn get(&self, coord: GridCoord3) -> Option<&T> {
        self.cells.get(&coord)
    }

    pub fn get_mut(&mut self, coord: GridCoord3) -> Option<&mut T> {
        self.cells.get_mut(&coord)
    }

    pub fn set(&mut self, coord: GridCoord3, value: T) -> Option<T> {
        self.cells.insert(coord, value)
    }

    pub fn remove(&mut self, coord: GridCoord3) -> Option<T> {
        self.cells.remove(&coord)
    }

    pub fn contains(&self, coord: GridCoord3) -> bool {
        self.cells.contains_key(&coord)
    }

    pub fn len(&self) -> usize {
        self.cells.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    pub fn clear(&mut self) {
        self.cells.clear();
    }

    pub fn iter_cells(&self) -> impl Iterator<Item = (GridCoord3, &T)> {
        self.cells.iter().map(|(coord, cell)| (*coord, cell))
    }
}

#[cfg(test)]
mod wide_bounds_tests {
    use super::*;

    #[test]
    fn distant_cells_have_representable_bounds() {
        let mut grid = SparseGrid2D::new();
        grid.set(GridCoord2::new(i32::MIN, 0), true);
        grid.set(GridCoord2::new(i32::MAX - 1, 0), true);
        let rect = grid.try_rect().unwrap();
        assert_eq!(rect.origin, GridCoord2::new(i32::MIN, 0));
        assert_eq!(rect.size, GridSize2::new(u32::MAX as usize, 1));
        assert_eq!(
            rect.checked_max_exclusive(),
            Some(GridCoord2::new(i32::MAX, 1))
        );
    }
}
