use crate::{LogicCellCoord, VisualCornerCoord, Occupancy, checked_logic_cells_for_visual_corner};
use grid_storage::GridSample2D;

/// Four-bit dual-grid occupancy mask for one visual corner.
///
/// For visual corner `(cx, cy)`, bit order is row-major from the
/// northwest sampled cell:
///
/// - bit 0: logic cell `(cx - 1, cy - 1)`
/// - bit 1: logic cell `(cx, cy - 1)`
/// - bit 2: logic cell `(cx - 1, cy)`
/// - bit 3: logic cell `(cx, cy)`
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct TileMask4(u8);

pub type DualGridMask = TileMask4;

impl TileMask4 {
    pub const EMPTY: Self = Self(0);
    pub const FULL: Self = Self(0b1111);

    pub const fn from_bits(bits: u8) -> Option<Self> {
        if bits <= 0b1111 {
            Some(Self(bits))
        } else {
            None
        }
    }

    pub const fn from_bits_truncate(bits: u8) -> Self {
        Self(bits & 0b1111)
    }

    pub const fn bits(self) -> u8 {
        self.0
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }
}

impl From<TileMask4> for u8 {
    fn from(mask: TileMask4) -> Self {
        mask.bits()
    }
}

/// Computes the 4-bit mask at a visual corner.
pub fn dual_grid_mask_at<G>(grid: &G, corner: VisualCornerCoord) -> TileMask4
where
    G: GridSample2D + ?Sized,
    G::Cell: Occupancy,
{
    let mut mask = 0u8;

    for (bit, coord) in checked_logic_cells_for_visual_corner(corner)
        .into_iter()
        .enumerate()
    {
        if coord
            .and_then(|coord| grid.sample(coord.coord()))
            .is_some_and(Occupancy::is_occupied)
        {
            mask |= 1 << bit;
        }
    }

    TileMask4::from_bits_truncate(mask)
}

/// Computes a mask from a 2x2 logic-cell block origin.
///
/// This is a compatibility helper for prototype code that names the sample by
/// its top-left logic cell. `origin` maps to visual corner `(origin.x + 1,
/// origin.y + 1)`.
pub fn dual_grid_mask_for_block_origin<G>(grid: &G, origin: LogicCellCoord) -> TileMask4
where
    G: GridSample2D + ?Sized,
    G::Cell: Occupancy,
{
    try_dual_grid_mask_for_block_origin(grid, origin)
        .expect("visual corner exceeds coordinate range")
}

pub fn try_dual_grid_mask_for_block_origin<G>(grid: &G, origin: LogicCellCoord) -> Option<TileMask4>
where
    G: GridSample2D + ?Sized,
    G::Cell: Occupancy,
{
    Some(dual_grid_mask_at(
        grid,
        VisualCornerCoord::new(origin.coord().checked_offset(1, 1)?),
    ))
}
