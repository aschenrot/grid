use crate::{DualGridCorner, TileMask4, VisualCornerCoord};
use std::fmt;

/// Neutral visual topology class for a 4-bit mask.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default)]
pub enum VisualTileKind {
    #[default]
    Empty,
    Corner,
    Edge,
    T,
    Diagonal,
    Full,
    Debug,
}

pub type TileClass = VisualTileKind;

impl fmt::Display for VisualTileKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let c = match self {
            Self::Empty => '.',
            Self::Corner => 'C',
            Self::Edge => '-',
            Self::T => 'T',
            Self::Diagonal => 'D',
            Self::Full => 'F',
            Self::Debug => '?',
        };
        write!(f, "{c}")
    }
}

/// Clockwise rotation for a neutral visual tile descriptor.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash, Default)]
pub struct VisualTileRotation {
    degrees_cw: u16,
}

impl VisualTileRotation {
    pub const ZERO: Self = Self::new(0);
    pub const DEG_90: Self = Self::new(90);
    pub const DEG_180: Self = Self::new(180);
    pub const DEG_270: Self = Self::new(270);

    /// Constructs a quarter-turn rotation, normalizing full turns.
    /// Panics for angles that are not multiples of 90 degrees.
    pub const fn new(degrees_cw: u16) -> Self {
        match Self::try_new(degrees_cw) {
            Some(rotation) => rotation,
            None => panic!("rotation must be a multiple of 90 degrees"),
        }
    }

    /// Constructs a rotation only when it is a multiple of 90 degrees.
    pub const fn try_new(degrees_cw: u16) -> Option<Self> {
        if degrees_cw.is_multiple_of(90) {
            Some(Self {
                degrees_cw: degrees_cw % 360,
            })
        } else {
            None
        }
    }

    pub const fn degrees_cw(self) -> u16 {
        self.degrees_cw
    }
}

/// Neutral classification of a visual corner.
///
/// Engine adapters map this descriptor to assets/resources. It deliberately
/// does not contain mesh ids, transforms, nodes, handles, or ECS data.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct VisualTileDescriptor {
    mask: TileMask4,
    kind: VisualTileKind,
    rotation: VisualTileRotation,
}

pub type VisualTileVariant = VisualTileDescriptor;

impl VisualTileDescriptor {
    pub const fn new(mask: TileMask4, kind: VisualTileKind, rotation: VisualTileRotation) -> Self {
        Self {
            mask,
            kind,
            rotation,
        }
    }

    pub fn from_mask(mask: TileMask4) -> Self {
        let kind = visual_tile_kind(mask);
        let rotation = visual_tile_rotation(mask, kind);

        Self::new(mask, kind, rotation)
    }

    pub fn from_mask_bits(bits: u8) -> Self {
        match TileMask4::from_bits(bits) {
            Some(mask) => Self::from_mask(mask),
            None => Self::new(
                TileMask4::from_bits_truncate(bits),
                VisualTileKind::Debug,
                VisualTileRotation::ZERO,
            ),
        }
    }

    pub const fn mask(self) -> TileMask4 {
        self.mask
    }

    pub const fn kind(self) -> VisualTileKind {
        self.kind
    }

    pub const fn rotation(self) -> VisualTileRotation {
        self.rotation
    }
}

impl Default for VisualTileDescriptor {
    fn default() -> Self {
        Self::from_mask(TileMask4::EMPTY)
    }
}

impl fmt::Display for VisualTileDescriptor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.kind)
    }
}

/// Visual-grid tile data for one visual corner.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct VisualTile {
    corner: DualGridCorner,
    descriptor: VisualTileDescriptor,
}

impl VisualTile {
    pub const fn new(corner: DualGridCorner, descriptor: VisualTileDescriptor) -> Self {
        Self { corner, descriptor }
    }

    pub const fn corner(self) -> DualGridCorner {
        self.corner
    }

    pub const fn visual_corner_coord(self) -> VisualCornerCoord {
        self.corner.visual_coord()
    }

    pub const fn descriptor(self) -> VisualTileDescriptor {
        self.descriptor
    }

    pub const fn is_occupied(self) -> bool {
        !self.descriptor.mask().is_empty()
    }
}

impl Default for VisualTile {
    fn default() -> Self {
        Self::new(
            DualGridCorner::from_visual_coord(VisualCornerCoord::ZERO),
            VisualTileDescriptor::default(),
        )
    }
}

impl fmt::Display for VisualTile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.descriptor)
    }
}

pub fn visual_tile_kind(mask: TileMask4) -> VisualTileKind {
    match mask.bits() {
        0b0000 => VisualTileKind::Empty,
        0b0001 | 0b0010 | 0b0100 | 0b1000 => VisualTileKind::Corner,
        0b0011 | 0b0101 | 0b1010 | 0b1100 => VisualTileKind::Edge,
        0b0110 | 0b1001 => VisualTileKind::Diagonal,
        0b0111 | 0b1011 | 0b1101 | 0b1110 => VisualTileKind::T,
        0b1111 => VisualTileKind::Full,
        _ => VisualTileKind::Debug,
    }
}

pub fn visual_tile_rotation(mask: TileMask4, kind: VisualTileKind) -> VisualTileRotation {
    let degrees = match kind {
        VisualTileKind::Corner => match mask.bits() {
            0b0001 => 0,
            0b0010 => 90,
            0b1000 => 180,
            0b0100 => 270,
            _ => 0,
        },
        VisualTileKind::Edge => match mask.bits() {
            0b0011 => 0,
            0b1010 => 90,
            0b1100 => 180,
            0b0101 => 270,
            _ => 0,
        },
        VisualTileKind::Diagonal => match mask.bits() {
            0b1001 => 0,
            0b0110 => 90,
            _ => 0,
        },
        VisualTileKind::T => match mask.bits() {
            0b1110 => 0,
            0b1101 => 90,
            0b0111 => 180,
            0b1011 => 270,
            _ => 0,
        },
        _ => 0,
    };

    VisualTileRotation::new(degrees)
}
