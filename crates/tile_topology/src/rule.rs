use crate::{DualGridCorner, TileMask4, VisualTile, VisualTileDescriptor};

/// Policy hook for converting a mask into a visual tile.
/// Custom rules must preserve the supplied corner and occupancy mask.
/// The kind and rotation may be customized for the consumer's tile set.
/// Resolvers reconstruct the tile using the supplied corner and mask, retaining
/// only the returned kind and rotation.
pub trait TileRule {
    fn visual_tile_for_mask(&self, corner: DualGridCorner, mask: TileMask4) -> VisualTile;
}

/// Standard mask-to-kind and mask-to-rotation rule.
#[derive(Debug, Copy, Clone, Default)]
pub struct StandardTileRule;

impl TileRule for StandardTileRule {
    fn visual_tile_for_mask(&self, corner: DualGridCorner, mask: TileMask4) -> VisualTile {
        VisualTile::new(corner, VisualTileDescriptor::from_mask(mask))
    }
}
