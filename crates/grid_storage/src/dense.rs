use crate::{GridBounds, GridRead, GridWrite};
use grid_math::{
    ALL_NEIGHBORS_2D, GridCoord2, GridCoord3, GridRect, GridSize2, GridSize3,
    ORTHOGONAL_NEIGHBORS_2D, coord_from_row_major_index, row_major_index, row_major_index_3d,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DenseGrid2D<T> {
    size: GridSize2,
    cells: Vec<T>,
}

impl<T: Clone> DenseGrid2D<T> {
    pub fn new(width: usize, height: usize, default: T) -> Self {
        Self::filled(GridSize2::new(width, height), default)
    }

    pub fn filled(size: GridSize2, default: T) -> Self {
        Self::try_filled(size, default).expect("invalid dense grid dimensions or allocation")
    }

    pub fn try_new(width: usize, height: usize, default: T) -> Option<Self> {
        Self::try_filled(GridSize2::new(width, height), default)
    }

    /// Returns None for invalid dimensions or failed allocation.
    pub fn try_filled(size: GridSize2, default: T) -> Option<Self> {
        if !size.fits_i32_coords() {
            return None;
        }
        let count = size.checked_area()?;
        let mut cells = Vec::new();
        cells.try_reserve_exact(count).ok()?;
        cells.resize(count, default);
        Some(Self { size, cells })
    }
}

impl<T> DenseGrid2D<T> {
    pub fn from_fn<F>(size: GridSize2, f: F) -> Self
    where
        F: FnMut(GridCoord2) -> T,
    {
        Self::try_from_fn(size, f).expect("invalid dense grid dimensions or allocation")
    }

    pub fn try_from_fn<F>(size: GridSize2, f: F) -> Option<Self>
    where
        F: FnMut(GridCoord2) -> T,
    {
        if !size.fits_i32_coords() {
            return None;
        }
        let mut cells = Vec::new();
        cells.try_reserve_exact(size.checked_area()?).ok()?;
        cells.extend(GridRect::from_size(size).try_iter()?.map(f));
        Some(Self { size, cells })
    }

    pub const fn size(&self) -> GridSize2 {
        self.size
    }

    pub const fn width(&self) -> usize {
        self.size.width
    }

    pub const fn height(&self) -> usize {
        self.size.height
    }

    pub fn len(&self) -> usize {
        self.cells.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    pub fn cells(&self) -> &[T] {
        &self.cells
    }

    pub fn cells_mut(&mut self) -> &mut [T] {
        &mut self.cells
    }

    pub fn index_of(&self, coord: GridCoord2) -> Option<usize> {
        row_major_index(coord, self.size)
    }

    pub fn coord_of_index(&self, index: usize) -> Option<GridCoord2> {
        coord_from_row_major_index(index, self.size)
    }

    pub fn get(&self, coord: GridCoord2) -> Option<&T> {
        self.index_of(coord).map(|index| &self.cells[index])
    }

    pub fn get_mut(&mut self, coord: GridCoord2) -> Option<&mut T> {
        self.index_of(coord).map(|index| &mut self.cells[index])
    }

    pub fn set(&mut self, coord: GridCoord2, value: T) -> bool {
        if let Some(index) = self.index_of(coord) {
            self.cells[index] = value;
            true
        } else {
            false
        }
    }

    pub fn contains(&self, coord: GridCoord2) -> bool {
        self.index_of(coord).is_some()
    }

    pub fn iter_cells(&self) -> impl Iterator<Item = (GridCoord2, &T)> {
        let size = self.size;
        self.cells
            .iter()
            .enumerate()
            .filter_map(move |(index, cell)| {
                coord_from_row_major_index(index, size).map(|c| (c, cell))
            })
    }

    pub fn iter_cells_mut(&mut self) -> impl Iterator<Item = (GridCoord2, &mut T)> {
        let size = self.size;
        self.cells
            .iter_mut()
            .enumerate()
            .filter_map(move |(index, cell)| {
                coord_from_row_major_index(index, size).map(|coord| (coord, cell))
            })
    }

    pub fn neighbors_8(&self, coord: GridCoord2) -> Vec<GridCoord2> {
        ALL_NEIGHBORS_2D
            .iter()
            .filter_map(|offset| coord.checked_add(*offset))
            .filter(|neighbor| self.contains(*neighbor))
            .collect()
    }

    pub fn neighbors_4(&self, coord: GridCoord2) -> Vec<GridCoord2> {
        ORTHOGONAL_NEIGHBORS_2D
            .iter()
            .filter_map(|offset| coord.checked_add(*offset))
            .filter(|neighbor| self.contains(*neighbor))
            .collect()
    }
}

impl<T> GridRead for DenseGrid2D<T> {
    type Cell = T;

    fn size(&self) -> GridSize2 {
        self.size
    }

    fn get(&self, coord: GridCoord2) -> Option<&Self::Cell> {
        DenseGrid2D::get(self, coord)
    }

    fn contains(&self, coord: GridCoord2) -> bool {
        DenseGrid2D::contains(self, coord)
    }
}

impl<T> GridWrite for DenseGrid2D<T> {
    fn get_mut(&mut self, coord: GridCoord2) -> Option<&mut Self::Cell> {
        DenseGrid2D::get_mut(self, coord)
    }

    fn set(&mut self, coord: GridCoord2, value: Self::Cell) -> bool {
        DenseGrid2D::set(self, coord, value)
    }
}

impl<T> GridBounds for DenseGrid2D<T> {
    fn min(&self) -> GridCoord2 {
        GridCoord2::ZERO
    }

    fn max_exclusive(&self) -> GridCoord2 {
        GridCoord2::new(
            i32::try_from(self.width()).expect("grid width exceeds i32::MAX"),
            i32::try_from(self.height()).expect("grid height exceeds i32::MAX"),
        )
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DenseGrid3D<T> {
    size: GridSize3,
    cells: Vec<T>,
}

impl<T: Clone> DenseGrid3D<T> {
    pub fn new(width: usize, height: usize, depth: usize, default: T) -> Self {
        Self::filled(GridSize3::new(width, height, depth), default)
    }

    pub fn filled(size: GridSize3, default: T) -> Self {
        Self::try_filled(size, default).expect("invalid dense grid dimensions or allocation")
    }

    pub fn try_new(width: usize, height: usize, depth: usize, default: T) -> Option<Self> {
        Self::try_filled(GridSize3::new(width, height, depth), default)
    }

    /// Returns None for invalid dimensions or failed allocation.
    pub fn try_filled(size: GridSize3, default: T) -> Option<Self> {
        if !size.fits_i32_coords() {
            return None;
        }
        let count = size.checked_volume()?;
        let mut cells = Vec::new();
        cells.try_reserve_exact(count).ok()?;
        cells.resize(count, default);
        Some(Self { size, cells })
    }
}

impl<T> DenseGrid3D<T> {
    pub const fn size(&self) -> GridSize3 {
        self.size
    }

    pub fn index_of(&self, coord: GridCoord3) -> Option<usize> {
        row_major_index_3d(coord, self.size)
    }

    pub fn get(&self, coord: GridCoord3) -> Option<&T> {
        self.index_of(coord).map(|index| &self.cells[index])
    }

    pub fn get_mut(&mut self, coord: GridCoord3) -> Option<&mut T> {
        self.index_of(coord).map(|index| &mut self.cells[index])
    }

    pub fn set(&mut self, coord: GridCoord3, value: T) -> bool {
        if let Some(index) = self.index_of(coord) {
            self.cells[index] = value;
            true
        } else {
            false
        }
    }
}
