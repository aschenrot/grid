use crate::{GridCoord2, GridRect, GridSize2};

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
        let width = usize::try_from(i64::from(max.x) - i64::from(min.x)).ok()?;
        let height = usize::try_from(i64::from(max.y) - i64::from(min.y)).ok()?;

        Some(GridRect::new(min, GridSize2::new(width, height)))
    }

    fn rect(&self) -> GridRect {
        self.try_rect()
            .expect("grid bounds max_exclusive must be greater than or equal to min")
    }

    fn max_inclusive(&self) -> Option<GridCoord2> {
        let max = self.try_max_exclusive()?;
        if max.x <= self.min().x || max.y <= self.min().y {
            return None;
        }

        Some(GridCoord2::new(max.x - 1, max.y - 1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_inclusive_bounds_respect_checked_exclusive_bounds() {
        struct Unrepresentable;
        impl GridBounds for Unrepresentable {
            fn min(&self) -> GridCoord2 {
                GridCoord2::ZERO
            }
            fn max_exclusive(&self) -> GridCoord2 {
                panic!("infallible bound must not be called")
            }
            fn try_max_exclusive(&self) -> Option<GridCoord2> {
                None
            }
        }
        assert_eq!(Unrepresentable.max_inclusive(), None);
        assert_eq!(Unrepresentable.try_rect(), None);
    }
}
