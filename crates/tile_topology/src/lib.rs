//! Engine-independent dual-grid topology and visual tile resolution.

mod coord;
mod mask;
mod occupancy;
mod resolver;
mod rule;
mod tile;

pub use coord::{
    DualGridCorner, LogicCellCoord, VisualCornerCoord, affected_visual_corners_for_logic_cell,
    affected_visual_corners_for_logic_cells, checked_affected_visual_corners_for_logic_cell,
    checked_logic_cells_for_visual_corner, logic_cells_for_visual_corner,
};
pub use mask::{
    DualGridMask, TileMask4, dual_grid_mask_at, dual_grid_mask_for_block_origin,
    try_dual_grid_mask_for_block_origin,
};
pub use occupancy::{CellType, Occupancy};
pub use resolver::{
    DualGridResolver, form_visual_tiles, form_visual_tiles_with_rule, try_form_visual_region,
    try_form_visual_region_with_rule, try_form_visual_tiles, try_form_visual_tiles_with_rule,
};
pub use rule::{StandardTileRule, TileRule};
pub use tile::{
    TileClass, VisualTile, VisualTileDescriptor, VisualTileKind, VisualTileRotation,
    VisualTileVariant, visual_tile_kind, visual_tile_rotation,
};

pub use grid_math::GridCoord2;
pub use grid_storage::{DenseGrid2D, GridRead, GridSample2D};

#[cfg(test)]
use grid_math::GridSize2;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exhaustive_single_cell_edits_match_rebuild() {
        let resolver = DualGridResolver::default();
        for bits in 0u16..512 {
            let grid = DenseGrid2D::from_fn(GridSize2::new(3, 3), |coord| {
                bits & (1 << (coord.y * 3 + coord.x)) != 0
            });
            for (coord, value) in grid.iter_cells() {
                let mut edited = grid.clone();
                assert!(edited.set(coord, !*value));
                let mut visual = resolver.form_visual_tiles(&grid);
                for tile in resolver.resolve_logic_cells(&edited, [LogicCellCoord::new(coord)]) {
                    assert!(visual.set(tile.visual_corner_coord().coord(), tile));
                }
                assert_eq!(
                    visual,
                    resolver.form_visual_tiles(&edited),
                    "bits={bits}, coord={coord:?}"
                );
            }
        }
    }

    const SINGLE_WALL_FIXTURE: &str =
        include_str!("../../../tests/fixtures/dual_grid_single_wall.txt");

    fn grid_from_walls(width: usize, height: usize, walls: &[GridCoord2]) -> DenseGrid2D<CellType> {
        let mut grid = DenseGrid2D::new(width, height, CellType::Empty);
        for &wall in walls {
            assert!(grid.set(wall, CellType::Wall));
        }
        grid
    }

    fn fixture_section<'a>(fixture: &'a str, section: &str) -> Vec<&'a str> {
        let heading = format!("[{section}]");
        let mut in_section = false;
        let mut lines = Vec::new();

        for line in fixture.lines().map(str::trim) {
            if line.starts_with('[') && line.ends_with(']') {
                in_section = line == heading;
                continue;
            }

            if in_section && !line.is_empty() {
                lines.push(line);
            }
        }

        lines
    }

    fn grid_from_logic_fixture(lines: &[&str]) -> DenseGrid2D<CellType> {
        let height = lines.len();
        let width = lines.first().map_or(0, |line| line.chars().count());

        DenseGrid2D::from_fn(GridSize2::new(width, height), |coord| {
            let y = usize::try_from(coord.y).expect("fixture y must be non-negative");
            let x = usize::try_from(coord.x).expect("fixture x must be non-negative");
            match lines[y].as_bytes()[x] {
                b'#' => CellType::Wall,
                b'.' => CellType::Empty,
                other => panic!("unsupported fixture logic cell byte {other}"),
            }
        })
    }

    fn coord_from_fixture_line(line: &str) -> GridCoord2 {
        let mut parts = line.split_whitespace();
        let x = parts
            .next()
            .expect("fixture coord x")
            .parse()
            .expect("fixture coord x must be i32");
        let y = parts
            .next()
            .expect("fixture coord y")
            .parse()
            .expect("fixture coord y must be i32");
        assert!(parts.next().is_none(), "fixture coord has extra values");

        GridCoord2::new(x, y)
    }

    #[test]
    fn extreme_corner_sampling_preserves_bit_order() {
        let corner = VisualCornerCoord::from_xy(i32::MIN, i32::MIN);
        assert_eq!(
            checked_logic_cells_for_visual_corner(corner),
            [
                None,
                None,
                None,
                Some(LogicCellCoord::from_xy(i32::MIN, i32::MIN))
            ]
        );
        let grid = DenseGrid2D::new(1, 1, true);
        assert_eq!(dual_grid_mask_at(&grid, corner), TileMask4::EMPTY);
        let cell = LogicCellCoord::from_xy(i32::MAX, i32::MAX);
        let tiles = DualGridResolver::default().resolve_logic_cell_checked(&grid, cell);
        assert!(tiles[0].is_some());
        assert!(tiles[1..].iter().all(Option::is_none));
        assert_eq!(try_dual_grid_mask_for_block_origin(&grid, cell), None);
    }

    #[test]
    fn sampling_across_negative_chunk_boundary_matches_sparse_storage() {
        use grid_storage::{ChunkedGrid2D, SparseGrid2D};
        let mut sparse = SparseGrid2D::new();
        let mut chunked = ChunkedGrid2D::new(GridSize2::new(2, 2));
        for coord in [GridCoord2::new(-1, -1), GridCoord2::new(0, 0)] {
            sparse.set(coord, true);
            chunked.set(coord, true, false);
        }
        let corner = VisualCornerCoord::ZERO;
        assert_eq!(dual_grid_mask_at(&sparse, corner).bits(), 0b1001);
        assert_eq!(
            dual_grid_mask_at(&chunked, corner),
            dual_grid_mask_at(&sparse, corner)
        );
        let resolver = DualGridResolver::default();
        assert_eq!(
            resolver.resolve_logic_cell_checked(&sparse, LogicCellCoord::ZERO),
            resolver.resolve_logic_cell_checked(&chunked, LogicCellCoord::ZERO)
        );
    }

    #[test]
    fn adjacent_regions_match_whole_region_across_chunk_boundary() {
        use grid_math::GridRect;
        use grid_storage::ChunkedGrid2D;
        let mut grid = ChunkedGrid2D::new(GridSize2::new(2, 2));
        grid.set(GridCoord2::new(-1, 0), true, false);
        grid.set(GridCoord2::new(0, 0), true, false);
        let whole = try_form_visual_region(
            &grid,
            GridRect::new(GridCoord2::new(-2, 0), GridSize2::new(4, 2)),
        )
        .unwrap();
        for x in [-2, 0] {
            let part = try_form_visual_region(
                &grid,
                GridRect::new(GridCoord2::new(x, 0), GridSize2::new(2, 2)),
            )
            .unwrap();
            for (local, tile) in part.iter_cells() {
                assert_eq!(
                    whole.get(GridCoord2::new(x + 2 + local.x, local.y)),
                    Some(tile)
                );
                assert_eq!(
                    tile.visual_corner_coord().coord(),
                    GridCoord2::new(x + local.x, local.y)
                );
            }
        }
        assert_eq!(
            whole
                .get(GridCoord2::new(2, 1))
                .unwrap()
                .descriptor()
                .mask()
                .bits(),
            0b0011
        );
        assert!(
            try_form_visual_region(
                &grid,
                GridRect::new(GridCoord2::new(i32::MAX, 0), GridSize2::new(1, 1))
            )
            .is_none()
        );
    }

    #[test]
    fn batched_updates_deduplicate_and_match_full_rebuild() {
        let mut grid = DenseGrid2D::new(3, 2, false);
        let resolver = DualGridResolver::default();
        let mut visual = resolver.form_visual_tiles(&grid);
        let a = LogicCellCoord::from_xy(0, 0);
        let b = LogicCellCoord::from_xy(1, 0);
        grid.set(a.coord(), true);
        grid.set(b.coord(), true);
        let updates = resolver.resolve_logic_cells(&grid, [b, a, b]);
        assert_eq!(updates.len(), 6);
        assert_eq!(updates, resolver.resolve_logic_cells(&grid, [a, b]));
        for tile in updates {
            assert!(visual.set(tile.visual_corner_coord().coord(), tile));
        }
        assert_eq!(visual, resolver.form_visual_tiles(&grid));
        assert!(resolver.resolve_logic_cells(&grid, []).is_empty());
        assert_eq!(
            affected_visual_corners_for_logic_cells([LogicCellCoord::from_xy(i32::MAX, i32::MAX)]),
            vec![VisualCornerCoord::from_xy(i32::MAX, i32::MAX)]
        );
    }

    #[test]
    fn checked_rotation_rejects_non_quarter_turns() {
        assert_eq!(VisualTileRotation::try_new(47), None);
        assert_eq!(
            VisualTileRotation::try_new(450),
            Some(VisualTileRotation::DEG_90)
        );
    }

    #[test]
    #[should_panic(expected = "rotation must be a multiple of 90 degrees")]
    fn legacy_rotation_constructor_rejects_invalid_angles() {
        VisualTileRotation::new(47);
    }

    #[test]
    fn checked_visual_grid_rejects_oversized_dimensions() {
        struct OversizedGrid;
        impl GridRead for OversizedGrid {
            type Cell = CellType;
            fn size(&self) -> GridSize2 {
                GridSize2::new(usize::MAX, 1)
            }
            fn get(&self, _: GridCoord2) -> Option<&Self::Cell> {
                None
            }
        }
        assert!(try_form_visual_tiles_with_rule(&OversizedGrid, &StandardTileRule).is_none());
    }

    #[test]
    fn classifies_all_16_masks_with_rotation() {
        let expected = [
            (0b0000, VisualTileKind::Empty, 0),
            (0b0001, VisualTileKind::Corner, 0),
            (0b0010, VisualTileKind::Corner, 90),
            (0b0011, VisualTileKind::Edge, 0),
            (0b0100, VisualTileKind::Corner, 270),
            (0b0101, VisualTileKind::Edge, 270),
            (0b0110, VisualTileKind::Diagonal, 90),
            (0b0111, VisualTileKind::T, 180),
            (0b1000, VisualTileKind::Corner, 180),
            (0b1001, VisualTileKind::Diagonal, 0),
            (0b1010, VisualTileKind::Edge, 90),
            (0b1011, VisualTileKind::T, 270),
            (0b1100, VisualTileKind::Edge, 180),
            (0b1101, VisualTileKind::T, 90),
            (0b1110, VisualTileKind::T, 0),
            (0b1111, VisualTileKind::Full, 0),
        ];

        for (bits, kind, rotation) in expected {
            let descriptor = VisualTileDescriptor::from_mask_bits(bits);

            assert_eq!(descriptor.mask().bits(), bits);
            assert_eq!(descriptor.kind(), kind, "mask {bits:04b}");
            assert_eq!(
                descriptor.rotation().degrees_cw(),
                rotation,
                "mask {bits:04b}"
            );
        }
    }

    #[test]
    fn computes_masks_for_all_corner_bit_positions() {
        let grid = grid_from_walls(
            2,
            2,
            &[
                GridCoord2::new(0, 0),
                GridCoord2::new(1, 0),
                GridCoord2::new(0, 1),
                GridCoord2::new(1, 1),
            ],
        );

        assert_eq!(
            dual_grid_mask_at(&grid, VisualCornerCoord::from_xy(1, 1)).bits(),
            0b1111
        );
    }

    #[test]
    fn visual_grid_is_one_larger_than_logic_grid() {
        let grid = DenseGrid2D::new(4, 3, CellType::Empty);
        let visual = form_visual_tiles(&grid);

        assert_eq!(visual.size(), GridSize2::new(5, 4));
    }

    #[test]
    fn negative_and_out_of_range_neighbors_are_empty() {
        let grid = grid_from_walls(1, 1, &[GridCoord2::new(0, 0)]);

        assert_eq!(
            dual_grid_mask_at(&grid, VisualCornerCoord::from_xy(0, 0)).bits(),
            0b1000
        );
        assert_eq!(
            dual_grid_mask_at(&grid, VisualCornerCoord::from_xy(1, 0)).bits(),
            0b0100
        );
        assert_eq!(
            dual_grid_mask_at(&grid, VisualCornerCoord::from_xy(0, 1)).bits(),
            0b0010
        );
        assert_eq!(
            dual_grid_mask_at(&grid, VisualCornerCoord::from_xy(1, 1)).bits(),
            0b0001
        );
        assert_eq!(
            dual_grid_mask_at(&grid, VisualCornerCoord::from_xy(-1, -1)).bits(),
            0b0000
        );
    }

    #[test]
    fn changed_logic_cell_affects_exactly_four_visual_corners() {
        let affected = affected_visual_corners_for_logic_cell(LogicCellCoord::from_xy(3, 5));

        assert_eq!(
            affected,
            [
                VisualCornerCoord::from_xy(3, 5),
                VisualCornerCoord::from_xy(4, 5),
                VisualCornerCoord::from_xy(3, 6),
                VisualCornerCoord::from_xy(4, 6),
            ]
        );
    }

    #[test]
    fn typed_coords_make_corner_and_block_origin_masks_explicit() {
        let grid = grid_from_walls(2, 2, &[GridCoord2::new(0, 0)]);

        assert_eq!(
            dual_grid_mask_at(&grid, VisualCornerCoord::from_xy(0, 0)).bits(),
            0b1000
        );
        assert_eq!(
            dual_grid_mask_at(&grid, VisualCornerCoord::from_xy(1, 1)).bits(),
            0b0001
        );
        assert_eq!(
            dual_grid_mask_for_block_origin(&grid, LogicCellCoord::from_xy(0, 0)).bits(),
            0b0001
        );
    }

    #[test]
    fn typed_dirty_cell_invalidation_returns_visual_corner_coords() {
        let affected = affected_visual_corners_for_logic_cell(LogicCellCoord::from_xy(3, 5));

        assert_eq!(
            affected,
            [
                VisualCornerCoord::from_xy(3, 5),
                VisualCornerCoord::from_xy(4, 5),
                VisualCornerCoord::from_xy(3, 6),
                VisualCornerCoord::from_xy(4, 6),
            ]
        );
    }

    #[test]
    fn resolver_returns_descriptors_for_dirty_cell_corners() {
        let grid = grid_from_walls(2, 2, &[GridCoord2::new(1, 1)]);
        let resolver = DualGridResolver::default();
        let resolved = resolver.resolve_logic_cell(&grid, LogicCellCoord::from_xy(1, 1));
        let masks: Vec<_> = resolved
            .into_iter()
            .map(|tile| tile.descriptor().mask().bits())
            .collect();

        assert_eq!(masks, vec![0b1000, 0b0100, 0b0010, 0b0001]);
    }

    #[test]
    fn fixture_single_wall_preserves_visual_corner_contract() {
        let logic_lines = fixture_section(SINGLE_WALL_FIXTURE, "logic");
        let grid = grid_from_logic_fixture(&logic_lines);
        let visual = form_visual_tiles(&grid);

        let expected_masks: Vec<Vec<u8>> = fixture_section(SINGLE_WALL_FIXTURE, "visual_masks")
            .into_iter()
            .map(|line| {
                line.split_whitespace()
                    .map(|bits| u8::from_str_radix(bits, 2).expect("fixture mask must be binary"))
                    .collect()
            })
            .collect();

        for (y, row) in expected_masks.iter().enumerate() {
            for (x, expected) in row.iter().enumerate() {
                let coord = GridCoord2::new(
                    i32::try_from(x).expect("fixture x must fit i32"),
                    i32::try_from(y).expect("fixture y must fit i32"),
                );
                let actual = visual
                    .get(coord)
                    .expect("fixture visual coord must exist")
                    .descriptor()
                    .mask()
                    .bits();

                assert_eq!(actual, *expected, "visual mask at {coord:?}");
            }
        }

        let affected_cell = LogicCellCoord::new(coord_from_fixture_line(
            fixture_section(SINGLE_WALL_FIXTURE, "affected_cell")[0],
        ));
        let affected: Vec<_> = affected_visual_corners_for_logic_cell(affected_cell)
            .into_iter()
            .map(VisualCornerCoord::coord)
            .collect();
        let expected_affected: Vec<_> = fixture_section(SINGLE_WALL_FIXTURE, "affected_corners")
            .into_iter()
            .map(coord_from_fixture_line)
            .collect();

        assert_eq!(affected, expected_affected);
    }
}

#[cfg(test)]
mod rule_contract_tests {
    use super::*;

    #[test]
    fn custom_rule_is_used_consistently_across_resolution_modes() {
        struct CustomRule;
        impl TileRule for CustomRule {
            fn visual_tile_for_mask(&self, corner: DualGridCorner, mask: TileMask4) -> VisualTile {
                VisualTile::new(
                    corner,
                    VisualTileDescriptor::new(
                        mask,
                        VisualTileKind::Debug,
                        VisualTileRotation::DEG_90,
                    ),
                )
            }
        }

        let grid = DenseGrid2D::new(1, 1, true);
        let resolver = DualGridResolver::new(CustomRule);
        let full = resolver.form_visual_tiles(&grid);
        let region = resolver
            .try_resolve_region(&grid, grid_math::GridRect::from_size(GridSize2::new(2, 2)))
            .unwrap();
        assert_eq!(full, region);
        let updates = resolver.resolve_logic_cells(&grid, [LogicCellCoord::ZERO]);
        assert_eq!(updates.len(), 4);
        for tile in updates {
            assert_eq!(full.get(tile.visual_corner_coord().coord()), Some(&tile));
            assert_eq!(tile.descriptor().kind(), VisualTileKind::Debug);
            assert_eq!(tile.descriptor().rotation(), VisualTileRotation::DEG_90);
        }
    }
}
