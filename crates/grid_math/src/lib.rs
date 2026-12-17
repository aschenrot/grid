//! Checked grid coordinates, dimensions, spatial bounds and indexing.

mod bounds;
mod coord;
mod direction;
#[cfg(feature = "glam")]
mod glam_impl;
mod index;
mod size;

pub use bounds::{GridBox, GridRect, GridRectIter};
pub use coord::{GridCoord2, GridCoord3};
pub use direction::{
    AFFECTED_CORNER_OFFSETS, ALL_NEIGHBORS_2D, DIAGONAL_NEIGHBORS_2D, DUAL_GRID_CORNER_OFFSETS,
    GridAxis, GridDirection2, GridDirection3, ORTHOGONAL_NEIGHBORS_2D,
    affected_corners_for_logic_cell, logic_cells_for_corner,
};
pub use index::{coord_from_row_major_index, row_major_index, row_major_index_3d};
pub use size::{GridSize2, GridSize3};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exhaustive_index_round_trips() {
        for w in 0..=16 {
            for h in 0..=16 {
                let size = GridSize2::new(w, h);
                for (index, coord) in GridRect::from_size(size).iter().enumerate() {
                    assert!(size.contains(coord));
                    assert_eq!(row_major_index(coord, size), Some(index));
                    assert_eq!(coord_from_row_major_index(index, size), Some(coord));
                }
                assert_eq!(coord_from_row_major_index(size.area(), size), None);
                for x in -2..=18 {
                    for y in -2..=18 {
                        let coord = GridCoord2::new(x, y);
                        assert_eq!(size.contains(coord), row_major_index(coord, size).is_some());
                    }
                }
            }
        }
    }

    #[test]
    fn checked_coordinate_arithmetic_rejects_overflow() {
        let max = GridCoord2::new(i32::MAX, 0);
        let min = GridCoord2::new(i32::MIN, 0);
        assert_eq!(max.checked_offset(1, 0), None);
        assert_eq!(min.checked_sub(GridCoord2::new(1, 0)), None);
        assert_eq!(min.checked_sub(min), Some(GridCoord2::ZERO));
        assert_eq!(
            GridCoord3::new(0, 0, i32::MAX).checked_offset(0, 0, 1),
            None
        );
    }

    #[test]
    #[should_panic(expected = "grid coordinate overflow")]
    fn coordinate_operator_rejects_overflow_in_all_profiles() {
        let _ = GridCoord2::new(i32::MAX, 0) + GridCoord2::new(1, 0);
    }

    #[test]
    fn indexing_rejects_arithmetic_overflow() {
        assert_eq!(
            row_major_index(GridCoord2::new(1, 1), GridSize2::new(usize::MAX, 2)),
            None
        );
        assert_eq!(
            row_major_index_3d(GridCoord3::new(1, 0, 1), GridSize3::new(usize::MAX, 1, 2)),
            None
        );
    }

    #[test]
    fn rect_contains_handles_extreme_coordinates() {
        let rect = GridRect::new(GridCoord2::new(i32::MIN, 0), GridSize2::new(2, 1));
        assert!(!rect.contains(GridCoord2::new(i32::MAX, 0)));
    }

    #[test]
    fn row_major_index_rejects_negative_and_out_of_range_coords() {
        let size = GridSize2::new(3, 2);

        assert_eq!(row_major_index(GridCoord2::new(-1, 0), size), None);
        assert_eq!(row_major_index(GridCoord2::new(0, -1), size), None);
        assert_eq!(row_major_index(GridCoord2::new(3, 0), size), None);
        assert_eq!(row_major_index(GridCoord2::new(0, 2), size), None);
    }

    #[test]
    fn row_major_index_maps_valid_coords() {
        let size = GridSize2::new(3, 2);

        assert_eq!(row_major_index(GridCoord2::new(0, 0), size), Some(0));
        assert_eq!(row_major_index(GridCoord2::new(2, 0), size), Some(2));
        assert_eq!(row_major_index(GridCoord2::new(0, 1), size), Some(3));
        assert_eq!(row_major_index(GridCoord2::new(2, 1), size), Some(5));
        assert_eq!(
            coord_from_row_major_index(5, size),
            Some(GridCoord2::new(2, 1))
        );
    }

    #[test]
    fn checked_box_rejects_invalid_extent() {
        let size = GridSize3::new(1, 1, 1);
        assert_eq!(
            GridBox::try_new(GridCoord3::new(0, 0, i32::MAX), size),
            None
        );
        let origin = GridCoord3::new(i32::MIN, 0, 0);
        let bounds = GridBox::try_new(origin, size).unwrap();
        assert!(bounds.contains(origin));
        assert!(!bounds.contains(GridCoord3::new(i32::MAX, 0, 0)));
    }

    #[test]
    fn checked_rect_rejects_invalid_extent() {
        let origin = GridCoord2::new(i32::MAX, 0);
        let size = GridSize2::new(1, 1);
        assert_eq!(GridRect::try_new(origin, size), None);
        assert!(GridRect::new(origin, size).try_iter().is_none());
        let valid = GridRect::try_new(GridCoord2::new(i32::MAX - 1, 0), size).unwrap();
        assert_eq!(valid.iter().count(), 1);
    }

    #[test]
    fn grid_rect_iterates_exclusive_bounds() {
        let rect = GridRect::new(GridCoord2::new(1, 2), GridSize2::new(2, 2));
        let coords: Vec<_> = rect.iter().collect();

        assert_eq!(
            coords,
            vec![
                GridCoord2::new(1, 2),
                GridCoord2::new(2, 2),
                GridCoord2::new(1, 3),
                GridCoord2::new(2, 3),
            ]
        );
    }

    #[test]
    fn corner_and_dirty_helpers_preserve_contract() {
        let corner = GridCoord2::new(4, 7);

        assert_eq!(
            logic_cells_for_corner(corner),
            [
                GridCoord2::new(3, 6),
                GridCoord2::new(4, 6),
                GridCoord2::new(3, 7),
                GridCoord2::new(4, 7),
            ]
        );

        assert_eq!(
            affected_corners_for_logic_cell(GridCoord2::new(4, 7)),
            [
                GridCoord2::new(4, 7),
                GridCoord2::new(5, 7),
                GridCoord2::new(4, 8),
                GridCoord2::new(5, 8),
            ]
        );
    }

    #[test]
    fn row_major_index_3d_maps_depth_after_rows() {
        let size = GridSize3::new(3, 2, 2);

        assert_eq!(row_major_index_3d(GridCoord3::new(0, 0, 0), size), Some(0));
        assert_eq!(row_major_index_3d(GridCoord3::new(2, 1, 0), size), Some(5));
        assert_eq!(row_major_index_3d(GridCoord3::new(0, 0, 1), size), Some(6));
        assert_eq!(row_major_index_3d(GridCoord3::new(-1, 0, 0), size), None);
    }

    #[test]
    fn checked_size_helpers_reject_overflowing_dimensions() {
        assert_eq!(GridSize2::new(usize::MAX, 2).checked_area(), None);
        assert_eq!(GridSize3::new(usize::MAX, 2, 2).checked_volume(), None);
        let too_wide = usize::try_from(i32::MAX).unwrap() + 1;
        assert!(!GridSize2::new(too_wide, 1).fits_i32_coords());
    }
}

#[cfg(test)]
mod size_invariant_tests {
    use super::*;
    #[test]
    fn containment_does_not_depend_on_index_capacity() {
        let size = GridSize2::new(usize::MAX, 3);
        let coord = GridCoord2::new(1, 2);
        assert!(size.contains(coord));
        assert_eq!(row_major_index(coord, size), None);
        let size = GridSize3::new(usize::MAX, 3, 3);
        let coord = GridCoord3::new(1, 2, 2);
        assert!(size.contains(coord));
        assert_eq!(row_major_index_3d(coord, size), None);
        assert_eq!(GridSize3::new(usize::MAX, 2, 0).checked_volume(), Some(0));
    }
}

#[cfg(all(test, feature = "glam"))]
mod glam_tests {
    use super::*;

    #[test]
    fn signed_coordinate_round_trips() {
        let two = GridCoord2::new(i32::MIN, i32::MAX);
        let three = GridCoord3::new(i32::MAX, -7, i32::MIN);
        assert_eq!(GridCoord2::from(glam::IVec2::from(two)), two);
        assert_eq!(GridCoord3::from(glam::IVec3::from(three)), three);
    }
}
