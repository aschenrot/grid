use crate::{DenseGrid2D, GridBounds, GridSample2D};
use grid_math::{GridCoord2, GridRect, GridSize2};
use std::collections::BTreeMap;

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
        let width = usize::try_from(i64::from(max.x) - i64::from(min.x)).ok()?;
        let height = usize::try_from(i64::from(max.y) - i64::from(min.y)).ok()?;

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
mod wide_bounds_tests {
    use super::*;

    #[test]
    fn distant_cells_have_representable_bounds() {
        let mut grid = ChunkedGrid2D::new(GridSize2::new(1, 1));
        assert_eq!(
            grid.set(GridCoord2::new(i32::MIN, 0), true, false),
            Some(false)
        );
        assert_eq!(
            grid.set(GridCoord2::new(i32::MAX - 1, 0), true, false),
            Some(false)
        );
        let rect = grid.try_rect().unwrap();
        assert_eq!(rect.origin, GridCoord2::new(i32::MIN, 0));
        assert_eq!(rect.size, GridSize2::new(u32::MAX as usize, 1));
        assert_eq!(
            rect.checked_max_exclusive(),
            Some(GridCoord2::new(i32::MAX, 1))
        );
    }
}
