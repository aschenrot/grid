use crate::{
    DualGridCorner, LogicCellCoord, Occupancy, StandardTileRule, TileRule, VisualCornerCoord,
    VisualTile, affected_visual_corners_for_logic_cell, affected_visual_corners_for_logic_cells,
    checked_affected_visual_corners_for_logic_cell, dual_grid_mask_at,
};
use grid_math::GridSize2;
use grid_storage::{DenseGrid2D, GridRead, GridSample2D};

/// Resolver that computes visual tiles from an occupancy grid.
#[derive(Debug, Copy, Clone)]
pub struct DualGridResolver<R = StandardTileRule> {
    rule: R,
}

impl Default for DualGridResolver<StandardTileRule> {
    fn default() -> Self {
        Self {
            rule: StandardTileRule,
        }
    }
}

impl<R: TileRule> DualGridResolver<R> {
    pub const fn new(rule: R) -> Self {
        Self { rule }
    }

    pub fn form_visual_tiles<G>(&self, grid: &G) -> DenseGrid2D<VisualTile>
    where
        G: GridRead,
        G::Cell: Occupancy,
    {
        form_visual_tiles_with_rule(grid, &self.rule)
    }

    /// Resolves an explicit world-space rectangle of visual corners.
    pub fn try_resolve_region<G>(
        &self,
        grid: &G,
        region: grid_math::GridRect,
    ) -> Option<DenseGrid2D<VisualTile>>
    where
        G: GridSample2D + ?Sized,
        G::Cell: Occupancy,
    {
        try_form_visual_region_with_rule(grid, region, &self.rule)
    }

    /// Resolves each representable affected corner once, in row-major world order.
    /// Call after all logic-cell edits have been applied.
    pub fn resolve_logic_cells<G, I>(&self, grid: &G, cells: I) -> Vec<VisualTile>
    where
        G: GridSample2D + ?Sized,
        G::Cell: Occupancy,
        I: IntoIterator<Item = LogicCellCoord>,
    {
        affected_visual_corners_for_logic_cells(cells)
            .into_iter()
            .map(|coord| {
                let corner = DualGridCorner::from_visual_coord(coord);
                self.rule
                    .visual_tile_for_mask(corner, dual_grid_mask_at(grid, coord))
            })
            .collect()
    }

    /// Resolves representable dirty corners, preserving their original order.
    pub fn resolve_logic_cell_checked<G>(
        &self,
        grid: &G,
        cell: LogicCellCoord,
    ) -> [Option<VisualTile>; 4]
    where
        G: GridSample2D + ?Sized,
        G::Cell: Occupancy,
    {
        checked_affected_visual_corners_for_logic_cell(cell).map(|coord| {
            coord.map(|coord| {
                let corner = DualGridCorner::from_visual_coord(coord);
                self.rule
                    .visual_tile_for_mask(corner, dual_grid_mask_at(grid, coord))
            })
        })
    }

    pub fn resolve_logic_cell<G>(&self, grid: &G, cell: LogicCellCoord) -> [VisualTile; 4]
    where
        G: GridSample2D + ?Sized,
        G::Cell: Occupancy,
    {
        affected_visual_corners_for_logic_cell(cell).map(|corner_coord| {
            let corner = DualGridCorner::from_visual_coord(corner_coord);
            let mask = dual_grid_mask_at(grid, corner_coord);
            self.rule.visual_tile_for_mask(corner, mask)
        })
    }
}

/// Forms a `(width + 1) x (height + 1)` visual grid from a logic grid.
pub fn form_visual_tiles<G>(grid: &G) -> DenseGrid2D<VisualTile>
where
    G: GridRead,
    G::Cell: Occupancy,
{
    form_visual_tiles_with_rule(grid, &StandardTileRule)
}

/// Fallible full-grid resolution using the standard tile rule.
pub fn try_form_visual_tiles<G>(grid: &G) -> Option<DenseGrid2D<VisualTile>>
where
    G: GridRead,
    G::Cell: Occupancy,
{
    try_form_visual_tiles_with_rule(grid, &StandardTileRule)
}

pub fn form_visual_tiles_with_rule<G, R>(grid: &G, rule: &R) -> DenseGrid2D<VisualTile>
where
    G: GridRead,
    G::Cell: Occupancy,
    R: TileRule,
{
    try_form_visual_tiles_with_rule(grid, rule)
        .expect("visual grid dimensions exceed supported limits")
}

/// Returns None when the visual dimensions or cell count cannot be represented.
/// Returns None also when memory reservation fails.
pub fn try_form_visual_tiles_with_rule<G, R>(grid: &G, rule: &R) -> Option<DenseGrid2D<VisualTile>>
where
    G: GridRead,
    G::Cell: Occupancy,
    R: TileRule,
{
    let logic_size = grid.size();
    let visual_size = GridSize2::new(
        logic_size.width.checked_add(1)?,
        logic_size.height.checked_add(1)?,
    );
    try_form_visual_region_with_rule(grid, grid_math::GridRect::from_size(visual_size), rule)
}

/// Resolves a half-open world-space rectangle of visual corners.
/// The returned grid is locally indexed; each tile retains its world corner.
/// Samples outside the requested rectangle are not clipped.
pub fn try_form_visual_region<G>(
    grid: &G,
    region: grid_math::GridRect,
) -> Option<DenseGrid2D<VisualTile>>
where
    G: GridSample2D + ?Sized,
    G::Cell: Occupancy,
{
    try_form_visual_region_with_rule(grid, region, &StandardTileRule)
}

pub fn try_form_visual_region_with_rule<G, R>(
    grid: &G,
    region: grid_math::GridRect,
    rule: &R,
) -> Option<DenseGrid2D<VisualTile>>
where
    G: GridSample2D + ?Sized,
    G::Cell: Occupancy,
    R: TileRule,
{
    region.checked_max_exclusive()?;
    DenseGrid2D::try_from_fn(region.size, |local| {
        let visual_corner = VisualCornerCoord::new(region.origin + local);
        let corner = DualGridCorner::from_visual_coord(visual_corner);
        let mask = dual_grid_mask_at(grid, visual_corner);
        rule.visual_tile_for_mask(corner, mask)
    })
}
