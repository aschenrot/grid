// Compile-time compatibility inventory for downstream consumers.
#[allow(unused_imports)]
use grid_prelude::{
    AFFECTED_CORNER_OFFSETS, ALL_NEIGHBORS_2D, CellType, ChunkMut, ChunkedGrid2D,
    DIAGONAL_NEIGHBORS_2D, DUAL_GRID_CORNER_OFFSETS, DenseGrid2D, DenseGrid3D, DualGridCorner,
    DualGridMask, DualGridResolver, GridAxis, GridBounds, GridBox, GridCoord2, GridCoord3,
    GridDirection2, GridDirection3, GridRead, GridRect, GridRectIter, GridSample2D, GridSize2,
    GridSize3, GridWrite, LogicCellCoord, ORTHOGONAL_NEIGHBORS_2D, Occupancy, SparseGrid2D,
    SparseGrid3D, StandardTileRule, TileClass, TileMask4, TileRule, VisualCornerCoord, VisualTile,
    VisualTileDescriptor, VisualTileKind, VisualTileRotation, VisualTileVariant,
    affected_corners_for_logic_cell, affected_visual_corners_for_logic_cell,
    affected_visual_corners_for_logic_cells, checked_affected_visual_corners_for_logic_cell,
    checked_logic_cells_for_visual_corner, coord_from_row_major_index, dual_grid_mask_at,
    dual_grid_mask_for_block_origin, form_visual_tiles, form_visual_tiles_with_rule,
    logic_cells_for_corner, logic_cells_for_visual_corner, row_major_index, row_major_index_3d,
    try_dual_grid_mask_for_block_origin, try_form_visual_region, try_form_visual_region_with_rule,
    try_form_visual_tiles, try_form_visual_tiles_with_rule, visual_tile_kind, visual_tile_rotation,
};

#[test]
fn canonical_types_interoperate() {
    let grid: grid_storage::DenseGrid2D<bool> = DenseGrid2D::new(1, 1, true);
    let coord: grid_math::GridCoord2 = GridCoord2::ZERO;
    assert_eq!(grid.sample(coord), Some(&true));
    let tile = DualGridResolver::default().resolve_logic_cell(&grid, LogicCellCoord::new(coord));
    assert_eq!(tile[0].descriptor().mask().bits(), 8);
}
