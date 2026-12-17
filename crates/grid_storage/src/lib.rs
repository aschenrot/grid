use std::collections::BTreeMap;

pub use grid_math::{
    ALL_NEIGHBORS_2D, GridBox, GridCoord2, GridCoord3, GridRect, GridSize2, GridSize3,
    ORTHOGONAL_NEIGHBORS_2D, coord_from_row_major_index, row_major_index, row_major_index_3d,
};

/// Read access for finite, zero-origin, rectangular 2D grids.
///
/// Coordinates accepted by this trait are local to the grid bounds:
/// `0..size.width` and `0..size.height`. World-space or sparse containers with
/// negative/offset coordinates should expose explicit accessors and
/// [`GridBounds`] instead of pretending to be zero-origin dense storage.
pub trait GridRead {
    type Cell;

    fn size(&self) -> GridSize2;
    fn get(&self, coord: GridCoord2) -> Option<&Self::Cell>;

    fn contains(&self, coord: GridCoord2) -> bool {
        self.get(coord).is_some()
    }
}

/// Samples cells in the coordinate space of a storage provider.
/// Missing cells return None; no finite extent is required.
pub trait GridSample2D {
    type Cell;

    fn sample(&self, coord: GridCoord2) -> Option<&Self::Cell>;
}

/// Every finite grid can also be sampled in its zero-origin coordinate space.
impl<G: GridRead + ?Sized> GridSample2D for G {
    type Cell = G::Cell;

    fn sample(&self, coord: GridCoord2) -> Option<&Self::Cell> {
        self.get(coord)
    }
}

/// Write access for finite, zero-origin, rectangular 2D grids.
pub trait GridWrite: GridRead {
    fn get_mut(&mut self, coord: GridCoord2) -> Option<&mut Self::Cell>;
    fn set(&mut self, coord: GridCoord2, value: Self::Cell) -> bool;
}

/// World-space 2D bounds for storage that can report an occupied extent.
pub trait GridBounds {
    fn min(&self) -> GridCoord2;
    fn max_exclusive(&self) -> GridCoord2;

    /// Checked exclusive bound. Providers with unrepresentable extents must override this.
    fn try_max_exclusive(&self) -> Option<GridCoord2> {
        Some(self.max_exclusive())
    }

    fn try_rect(&self) -> Option<GridRect> {
        let min = self.min();
        let max = self.try_max_exclusive()?;
        let width = usize::try_from(max.x.checked_sub(min.x)?).ok()?;
        let height = usize::try_from(max.y.checked_sub(min.y)?).ok()?;

        Some(GridRect::new(min, GridSize2::new(width, height)))
    }

    fn rect(&self) -> GridRect {
        self.try_rect()
            .expect("grid bounds max_exclusive must be greater than or equal to min")
    }

    fn max_inclusive(&self) -> Option<GridCoord2> {
        let max = self.max_exclusive();
        if max.x <= self.min().x || max.y <= self.min().y {
            return None;
        }

        Some(GridCoord2::new(max.x - 1, max.y - 1))
    }
}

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
        let width = usize::try_from(max.x.checked_sub(min.x)?).ok()?;
        let height = usize::try_from(max.y.checked_sub(min.y)?).ok()?;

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChunkedGrid2D<T> {
    chunk_size: GridSize2,
    chunks: BTreeMap<GridCoord2, DenseGrid2D<T>>,
}

impl<T> ChunkedGrid2D<T> {
    pub fn new(chunk_size: GridSize2) -> Self {
        assert!(
            chunk_size.width > 0 && chunk_size.height > 0,
            "chunk size must be non-zero"
        );
        assert!(
            chunk_size.fits_i32_coords(),
            "chunk dimensions must fit in i32 coordinates"
        );

        Self {
            chunk_size,
            chunks: BTreeMap::new(),
        }
    }

    pub const fn chunk_size(&self) -> GridSize2 {
        self.chunk_size
    }

    pub fn chunks(&self) -> &BTreeMap<GridCoord2, DenseGrid2D<T>> {
        &self.chunks
    }

    pub fn len_chunks(&self) -> usize {
        self.chunks.len()
    }

    pub fn is_empty(&self) -> bool {
        self.chunks.is_empty()
    }

    pub fn clear(&mut self) {
        self.chunks.clear();
    }

    pub fn chunk_coord_for(&self, coord: GridCoord2) -> GridCoord2 {
        GridCoord2::new(
            coord.x.div_euclid(usize_to_i32(self.chunk_size.width)),
            coord.y.div_euclid(usize_to_i32(self.chunk_size.height)),
        )
    }

    pub fn local_coord_for(&self, coord: GridCoord2) -> GridCoord2 {
        GridCoord2::new(
            coord.x.rem_euclid(usize_to_i32(self.chunk_size.width)),
            coord.y.rem_euclid(usize_to_i32(self.chunk_size.height)),
        )
    }

    pub fn get(&self, coord: GridCoord2) -> Option<&T> {
        let chunk_coord = self.chunk_coord_for(coord);
        let local_coord = self.local_coord_for(coord);

        self.chunks
            .get(&chunk_coord)
            .and_then(|chunk| chunk.get(local_coord))
    }

    pub fn get_mut(&mut self, coord: GridCoord2) -> Option<&mut T> {
        let chunk_coord = self.chunk_coord_for(coord);
        let local_coord = self.local_coord_for(coord);

        self.chunks
            .get_mut(&chunk_coord)
            .and_then(|chunk| chunk.get_mut(local_coord))
    }

    pub fn contains_chunk(&self, chunk_coord: GridCoord2) -> bool {
        self.chunks.contains_key(&chunk_coord)
    }

    pub fn remove_chunk(&mut self, chunk_coord: GridCoord2) -> Option<DenseGrid2D<T>> {
        self.chunks.remove(&chunk_coord)
    }

    pub fn iter_chunks(&self) -> impl Iterator<Item = (GridCoord2, &DenseGrid2D<T>)> {
        self.chunks.iter().map(|(coord, chunk)| (*coord, chunk))
    }

    pub fn iter_cells(&self) -> impl Iterator<Item = (GridCoord2, &T)> {
        let chunk_size = self.chunk_size;
        self.chunks.iter().flat_map(move |(chunk_coord, chunk)| {
            chunk.iter_cells().map(move |(local_coord, cell)| {
                (
                    global_coord_from_chunk(*chunk_coord, local_coord, chunk_size),
                    cell,
                )
            })
        })
    }
}

impl<T> GridSample2D for ChunkedGrid2D<T> {
    type Cell = T;

    fn sample(&self, coord: GridCoord2) -> Option<&T> {
        self.get(coord)
    }
}

impl<T> GridBounds for ChunkedGrid2D<T> {
    fn min(&self) -> GridCoord2 {
        let mut iter = self.chunks.keys();
        let Some(first) = iter.next() else {
            return GridCoord2::ZERO;
        };

        iter.fold(chunk_origin(*first, self.chunk_size), |min, chunk_coord| {
            let origin = chunk_origin(*chunk_coord, self.chunk_size);
            GridCoord2::new(min.x.min(origin.x), min.y.min(origin.y))
        })
    }

    fn max_exclusive(&self) -> GridCoord2 {
        let mut iter = self.chunks.keys();
        let Some(first) = iter.next() else {
            return GridCoord2::ZERO;
        };

        iter.fold(
            chunk_max_exclusive(*first, self.chunk_size),
            |max, chunk_coord| {
                let chunk_max = chunk_max_exclusive(*chunk_coord, self.chunk_size);
                GridCoord2::new(max.x.max(chunk_max.x), max.y.max(chunk_max.y))
            },
        )
    }

    fn try_rect(&self) -> Option<GridRect> {
        if self.is_empty() {
            return None;
        }

        let mut min_x = i64::MAX;
        let mut min_y = i64::MAX;
        let mut max_x = i64::MIN;
        let mut max_y = i64::MIN;
        let width = i64::from(usize_to_i32(self.chunk_size.width));
        let height = i64::from(usize_to_i32(self.chunk_size.height));
        for coord in self.chunks.keys() {
            let x = i64::from(coord.x) * width;
            let y = i64::from(coord.y) * height;
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x + width);
            max_y = max_y.max(y + height);
        }
        let min = GridCoord2::new(i32::try_from(min_x).ok()?, i32::try_from(min_y).ok()?);
        let max = GridCoord2::new(i32::try_from(max_x).ok()?, i32::try_from(max_y).ok()?);
        let width = usize::try_from(max.x.checked_sub(min.x)?).ok()?;
        let height = usize::try_from(max.y.checked_sub(min.y)?).ok()?;

        Some(GridRect::new(min, GridSize2::new(width, height)))
    }
}

/// Mutable cell access to a chunk without allowing its dimensions to change.
pub struct ChunkMut<'a, T> {
    grid: &'a mut DenseGrid2D<T>,
}

impl<T> ChunkMut<'_, T> {
    pub fn size(&self) -> GridSize2 {
        self.grid.size()
    }

    pub fn get(&self, coord: GridCoord2) -> Option<&T> {
        self.grid.get(coord)
    }

    pub fn get_mut(&mut self, coord: GridCoord2) -> Option<&mut T> {
        self.grid.get_mut(coord)
    }

    pub fn set(&mut self, coord: GridCoord2, value: T) -> bool {
        self.grid.set(coord, value)
    }

    pub fn cells_mut(&mut self) -> &mut [T] {
        self.grid.cells_mut()
    }
}

impl<T: Clone> ChunkedGrid2D<T> {
    /// Returns None if the complete chunk extent cannot fit in i32 coordinates.
    /// Returns None also if dense cell allocation fails.
    pub fn try_ensure_chunk(
        &mut self,
        chunk_coord: GridCoord2,
        default: T,
    ) -> Option<ChunkMut<'_, T>> {
        let width = i64::from(usize_to_i32(self.chunk_size.width));
        let height = i64::from(usize_to_i32(self.chunk_size.height));
        let x = i64::from(chunk_coord.x) * width;
        let y = i64::from(chunk_coord.y) * height;
        i32::try_from(x).ok()?;
        i32::try_from(y).ok()?;
        i32::try_from(x + width).ok()?;
        i32::try_from(y + height).ok()?;
        let grid = match self.chunks.entry(chunk_coord) {
            std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::btree_map::Entry::Vacant(entry) => {
                entry.insert(DenseGrid2D::try_filled(self.chunk_size, default)?)
            }
        };
        Some(ChunkMut { grid })
    }

    /// Panics if the complete chunk extent is not representable.
    pub fn ensure_chunk(&mut self, chunk_coord: GridCoord2, default: T) -> ChunkMut<'_, T> {
        self.try_ensure_chunk(chunk_coord, default)
            .expect("invalid chunk extent or dense allocation")
    }

    /// Returns None without inserting a chunk if its extent is not representable.
    pub fn set(&mut self, coord: GridCoord2, value: T, default: T) -> Option<T> {
        let chunk_coord = self.chunk_coord_for(coord);
        let local_coord = self.local_coord_for(coord);
        let mut chunk = self.try_ensure_chunk(chunk_coord, default)?;
        let old = chunk.get(local_coord).cloned();
        chunk.set(local_coord, value);
        old
    }
}

fn usize_to_i32(value: usize) -> i32 {
    i32::try_from(value).expect("dimension exceeds i32::MAX")
}

fn global_coord_from_chunk(
    chunk_coord: GridCoord2,
    local_coord: GridCoord2,
    chunk_size: GridSize2,
) -> GridCoord2 {
    let origin = chunk_origin(chunk_coord, chunk_size);
    GridCoord2::new(origin.x + local_coord.x, origin.y + local_coord.y)
}

fn chunk_origin(chunk_coord: GridCoord2, chunk_size: GridSize2) -> GridCoord2 {
    GridCoord2::new(
        chunk_coord
            .x
            .checked_mul(usize_to_i32(chunk_size.width))
            .expect("chunk origin x overflows i32"),
        chunk_coord
            .y
            .checked_mul(usize_to_i32(chunk_size.height))
            .expect("chunk origin y overflows i32"),
    )
}

fn chunk_max_exclusive(chunk_coord: GridCoord2, chunk_size: GridSize2) -> GridCoord2 {
    let origin = chunk_origin(chunk_coord, chunk_size);
    GridCoord2::new(
        origin
            .x
            .checked_add(usize_to_i32(chunk_size.width))
            .expect("chunk max x overflows i32"),
        origin
            .y
            .checked_add(usize_to_i32(chunk_size.height))
            .expect("chunk max y overflows i32"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exhaustive_chunk_decomposition_and_storage_equivalence() {
        for w in 1..=5 {
            for h in 1..=5 {
                let mut chunks = ChunkedGrid2D::new(GridSize2::new(w, h));
                let mut sparse = SparseGrid2D::new();
                for y in -12..=12 {
                    for x in -12..=12 {
                        let coord = GridCoord2::new(x, y);
                        let chunk = chunks.chunk_coord_for(coord);
                        let local = chunks.local_coord_for(coord);
                        assert!(GridSize2::new(w, h).contains(local));
                        assert_eq!(
                            i64::from(chunk.x) * w as i64 + i64::from(local.x),
                            i64::from(x)
                        );
                        assert_eq!(
                            i64::from(chunk.y) * h as i64 + i64::from(local.y),
                            i64::from(y)
                        );
                        let value = x + 31 * y;
                        sparse.set(coord, value);
                        assert!(chunks.set(coord, value, 0).is_some());
                    }
                }
                for (coord, value) in sparse.iter_cells() {
                    assert_eq!(chunks.get(coord), Some(value));
                }
            }
        }
    }

    #[test]
    fn dense_grid_rejects_negative_and_out_of_range_coords() {
        let grid = DenseGrid2D::new(2, 2, 0);

        assert_eq!(grid.get(GridCoord2::new(-1, 0)), None);
        assert_eq!(grid.get(GridCoord2::new(0, -1)), None);
        assert_eq!(grid.get(GridCoord2::new(2, 0)), None);
        assert_eq!(grid.get(GridCoord2::new(0, 2)), None);
    }

    #[test]
    fn dense_grid_sets_and_reads_cells() {
        let mut grid = DenseGrid2D::new(3, 2, 0);

        assert!(grid.set(GridCoord2::new(2, 1), 7));
        assert_eq!(grid.get(GridCoord2::new(2, 1)), Some(&7));
        assert_eq!(grid.index_of(GridCoord2::new(2, 1)), Some(5));
        assert_eq!(grid.coord_of_index(5), Some(GridCoord2::new(2, 1)));
        assert!(!grid.set(GridCoord2::new(3, 1), 9));
    }

    #[test]
    fn dense_grid_iterates_in_row_major_order() {
        let grid = DenseGrid2D::from_fn(GridSize2::new(2, 2), |coord| coord.x + coord.y * 10);
        let values: Vec<_> = grid.iter_cells().collect();

        assert_eq!(
            values,
            vec![
                (GridCoord2::new(0, 0), &0),
                (GridCoord2::new(1, 0), &1),
                (GridCoord2::new(0, 1), &10),
                (GridCoord2::new(1, 1), &11),
            ]
        );
    }

    #[test]
    fn dense_grid_neighbors_stay_in_bounds() {
        let grid = DenseGrid2D::new(3, 3, 0);

        assert_eq!(
            grid.neighbors_4(GridCoord2::new(0, 0)),
            vec![GridCoord2::new(1, 0), GridCoord2::new(0, 1)]
        );
        assert_eq!(grid.neighbors_8(GridCoord2::new(1, 1)).len(), 8);
    }

    #[test]
    fn dense_grid_3d_indexes_rows_then_layers() {
        let mut grid = DenseGrid3D::new(2, 2, 2, 0);

        assert!(grid.set(GridCoord3::new(0, 0, 1), 5));
        assert_eq!(grid.index_of(GridCoord3::new(0, 0, 1)), Some(4));
        assert_eq!(grid.get(GridCoord3::new(0, 0, 1)), Some(&5));
        assert_eq!(grid.get(GridCoord3::new(-1, 0, 0)), None);
    }

    #[test]
    fn sparse_grid_2d_tracks_bounds_and_traits() {
        let mut grid = SparseGrid2D::new();

        assert!(grid.is_empty());
        assert_eq!(grid.set(GridCoord2::new(-2, 3), "a"), None);
        assert_eq!(grid.set(GridCoord2::new(4, -1), "b"), None);

        assert_eq!(grid.len(), 2);
        assert_eq!(grid.get(GridCoord2::new(-2, 3)), Some(&"a"));
        assert_eq!(grid.min(), GridCoord2::new(-2, -1));
        assert_eq!(grid.max_exclusive(), GridCoord2::new(5, 4));
        assert_eq!(
            grid.bounds_rect(),
            Some(GridRect::new(GridCoord2::new(-2, -1), GridSize2::new(7, 5)))
        );
        assert_eq!(grid.remove(GridCoord2::new(-2, 3)), Some("a"));
        grid.clear();
        assert_eq!(grid.bounds_rect(), None);
    }

    #[test]
    fn sparse_grid_3d_sets_removes_and_iterates() {
        let mut grid = SparseGrid3D::new();

        grid.set(GridCoord3::new(1, 2, 3), 7);
        assert!(grid.contains(GridCoord3::new(1, 2, 3)));
        assert_eq!(grid.get_mut(GridCoord3::new(1, 2, 3)), Some(&mut 7));
        assert_eq!(
            grid.iter_cells().collect::<Vec<_>>(),
            vec![(GridCoord3::new(1, 2, 3), &7)]
        );
        assert_eq!(grid.remove(GridCoord3::new(1, 2, 3)), Some(7));
        assert!(grid.is_empty());
    }

    #[test]
    fn chunked_grid_maps_negative_coordinates_with_floor_division() {
        let mut grid = ChunkedGrid2D::new(GridSize2::new(4, 4));

        assert_eq!(
            grid.chunk_coord_for(GridCoord2::new(-1, -1)),
            GridCoord2::new(-1, -1)
        );
        assert_eq!(
            grid.local_coord_for(GridCoord2::new(-1, -1)),
            GridCoord2::new(3, 3)
        );

        assert_eq!(grid.set(GridCoord2::new(-1, -1), 9, 0), Some(0));
        assert_eq!(grid.get(GridCoord2::new(-1, -1)), Some(&9));
        assert!(grid.contains_chunk(GridCoord2::new(-1, -1)));
        assert_eq!(grid.len_chunks(), 1);
        assert_eq!(grid.min(), GridCoord2::new(-4, -4));
        assert_eq!(grid.max_exclusive(), GridCoord2::new(0, 0));
        assert_eq!(
            grid.iter_cells()
                .find(|(coord, _)| *coord == GridCoord2::new(-1, -1)),
            Some((GridCoord2::new(-1, -1), &9))
        );
    }
}

#[cfg(test)]
mod coordinate_limit_tests {
    use super::*;

    #[test]
    fn chunk_local_coordinates_at_integer_limits() {
        let grid = ChunkedGrid2D::<u8>::new(GridSize2::new(3, 3));
        let coord = GridCoord2::new(i32::MIN, i32::MAX);
        assert_eq!(grid.local_coord_for(coord), GridCoord2::new(1, 1));
    }

    #[test]
    fn chunk_insertion_rejects_unrepresentable_extent() {
        let mut grid = ChunkedGrid2D::new(GridSize2::new(3, 3));
        assert!(
            grid.try_ensure_chunk(GridCoord2::new(i32::MAX, 0), 0u8)
                .is_none()
        );
        assert_eq!(grid.set(GridCoord2::new(i32::MIN, 0), 1, 0), None);
        assert_eq!(grid.set(GridCoord2::new(i32::MAX, 0), 1, 0), None);
        assert!(grid.is_empty());
        assert_eq!(grid.try_rect(), None);
    }

    #[test]
    fn sparse_bounds_reject_unrepresentable_exclusive_maximum() {
        let mut grid = SparseGrid2D::new();
        grid.set(GridCoord2::new(i32::MAX, 0), 1);
        assert_eq!(grid.try_rect(), None);
    }
}

#[cfg(test)]
mod dense_constructor_tests {
    use super::*;

    #[test]
    fn invalid_dimensions_are_rejected_before_allocation() {
        assert!(DenseGrid2D::try_new(usize::MAX, 1, 0u8).is_none());
        assert!(DenseGrid3D::try_new(1, 1, usize::MAX, 0u8).is_none());
        assert!(
            DenseGrid2D::<u8>::try_from_fn(GridSize2::new(usize::MAX, 1), |_| panic!(
                "unexpected callback"
            ))
            .is_none()
        );
    }

    #[test]
    fn checked_constructors_and_extreme_neighbors() {
        let grid = DenseGrid2D::try_new(2, 2, 7).unwrap();
        assert_eq!(grid.cells(), &[7; 4]);
        assert!(grid.neighbors_8(GridCoord2::new(i32::MAX, 0)).is_empty());
        assert!(grid.neighbors_4(GridCoord2::new(i32::MIN, 0)).is_empty());
        assert_eq!(
            DenseGrid3D::try_new(1, 1, 1, 7)
                .unwrap()
                .get(GridCoord3::ZERO),
            Some(&7)
        );
    }
}

#[cfg(test)]
mod chunk_mut_tests {
    use super::*;

    #[test]
    fn chunk_mutation_preserves_dimensions() {
        let mut grid = ChunkedGrid2D::new(GridSize2::new(2, 3));
        let mut chunk = grid.try_ensure_chunk(GridCoord2::ZERO, 0).unwrap();
        assert_eq!(chunk.size(), GridSize2::new(2, 3));
        assert!(chunk.set(GridCoord2::new(1, 2), 7));
        assert!(!chunk.set(GridCoord2::new(2, 2), 9));
        assert_eq!(grid.get(GridCoord2::new(1, 2)), Some(&7));
        assert_eq!(grid.iter_cells().count(), 6);
    }

    #[test]
    fn impossible_dense_chunk_allocation_is_rejected() {
        let mut grid = ChunkedGrid2D::new(GridSize2::new(i32::MAX as usize, i32::MAX as usize));
        assert!(grid.try_ensure_chunk(GridCoord2::ZERO, 0u64).is_none());
        assert!(grid.is_empty());
    }
}

#[cfg(test)]
mod sparse_bound_invariant_tests {
    use super::*;
    #[test]
    fn inclusive_bounds_support_maximum_coordinate() {
        let mut grid = SparseGrid2D::new();
        let coord = GridCoord2::new(i32::MAX, i32::MAX);
        grid.set(coord, true);
        assert_eq!(grid.max_inclusive(), Some(coord));
        assert_eq!(grid.try_max_exclusive(), None);
        assert_eq!(grid.try_rect(), None);
    }
}
