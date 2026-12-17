//! Explicit convenience facade for the engine-independent grid core.
//!
//! Existing exports are retained for source compatibility. New exports require
//! an intentional API decision. Procedural generation remains a separate crate.
//! The optional `glam` feature forwards to `grid_math/glam`.

pub use grid_math::{
    AFFECTED_CORNER_OFFSETS, ALL_NEIGHBORS_2D, DIAGONAL_NEIGHBORS_2D, DUAL_GRID_CORNER_OFFSETS,
    GridAxis, GridBox, GridCoord2, GridCoord3, GridDirection2, GridDirection3, GridRect,
    GridRectIter, GridSize2, GridSize3, ORTHOGONAL_NEIGHBORS_2D, affected_corners_for_logic_cell,
    coord_from_row_major_index, logic_cells_for_corner, row_major_index, row_major_index_3d,
};

pub use grid_storage::{
    ChunkMut, ChunkedGrid2D, DenseGrid2D, DenseGrid3D, GridBounds, GridRead, GridSample2D,
    GridWrite, SparseGrid2D, SparseGrid3D,
};

pub use tile_topology::{
    CellType, DualGridCorner, DualGridMask, DualGridResolver, LogicCellCoord, Occupancy,
    StandardTileRule, TileClass, TileMask4, TileRule, VisualCornerCoord, VisualTile,
    VisualTileDescriptor, VisualTileKind, VisualTileRotation, VisualTileVariant,
    affected_visual_corners_for_logic_cell, affected_visual_corners_for_logic_cells,
    checked_affected_visual_corners_for_logic_cell, checked_logic_cells_for_visual_corner,
    dual_grid_mask_at, dual_grid_mask_for_block_origin, form_visual_tiles,
    form_visual_tiles_with_rule, logic_cells_for_visual_corner,
    try_dual_grid_mask_for_block_origin, try_form_visual_region, try_form_visual_region_with_rule,
    try_form_visual_tiles, try_form_visual_tiles_with_rule, visual_tile_kind, visual_tile_rotation,
};
