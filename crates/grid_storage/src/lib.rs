//! Dense, sparse and chunked grid storage with explicit sampling contracts.

mod chunked;
mod dense;
mod sparse;
mod traits;

pub use chunked::{ChunkMut, ChunkedGrid2D};
pub use dense::{DenseGrid2D, DenseGrid3D};
pub use sparse::{SparseGrid2D, SparseGrid3D};
pub use traits::{GridBounds, GridRead, GridSample2D, GridWrite};

pub use grid_math::{
    ALL_NEIGHBORS_2D, GridBox, GridCoord2, GridCoord3, GridRect, GridSize2, GridSize3,
    ORTHOGONAL_NEIGHBORS_2D, coord_from_row_major_index, row_major_index, row_major_index_3d,
};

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

#[cfg(test)]
mod public_contract_tests {
    use super::*;

    #[test]
    fn sampling_contract_across_storage_backends() {
        fn sample<G: GridSample2D<Cell = u8>>(grid: &G, coord: GridCoord2) -> Option<u8> {
            grid.sample(coord).copied()
        }

        let dense = DenseGrid2D::new(2, 2, 7u8);
        let mut sparse = SparseGrid2D::new();
        let mut chunked = ChunkedGrid2D::new(GridSize2::new(2, 2));
        let coord = GridCoord2::new(-1, -1);
        sparse.set(coord, 7u8);
        assert_eq!(chunked.set(coord, 7u8, 0), Some(0));
        assert_eq!(sample(&dense, GridCoord2::ZERO), Some(7));
        assert_eq!(sample(&dense, coord), None);
        assert_eq!(sample(&sparse, coord), Some(7));
        assert_eq!(sample(&chunked, coord), Some(7));
        assert_eq!(sample(&sparse, GridCoord2::ZERO), None);
        assert_eq!(sample(&chunked, GridCoord2::ZERO), None);
    }
}
