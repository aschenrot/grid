use crate::{GridCoord2, GridCoord3};

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum GridAxis {
    X,
    Y,
    Z,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum GridDirection2 {
    North,
    East,
    South,
    West,
}

impl GridDirection2 {
    pub const ALL: [Self; 4] = [Self::North, Self::East, Self::South, Self::West];

    pub const fn offset(self) -> GridCoord2 {
        match self {
            Self::North => GridCoord2::new(0, -1),
            Self::East => GridCoord2::new(1, 0),
            Self::South => GridCoord2::new(0, 1),
            Self::West => GridCoord2::new(-1, 0),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum GridDirection3 {
    North,
    East,
    South,
    West,
    Up,
    Down,
}

impl GridDirection3 {
    pub const ALL: [Self; 6] = [
        Self::North,
        Self::East,
        Self::South,
        Self::West,
        Self::Up,
        Self::Down,
    ];

    pub const fn offset(self) -> GridCoord3 {
        match self {
            Self::North => GridCoord3::new(0, -1, 0),
            Self::East => GridCoord3::new(1, 0, 0),
            Self::South => GridCoord3::new(0, 1, 0),
            Self::West => GridCoord3::new(-1, 0, 0),
            Self::Up => GridCoord3::new(0, 0, 1),
            Self::Down => GridCoord3::new(0, 0, -1),
        }
    }
}

pub const ORTHOGONAL_NEIGHBORS_2D: [GridCoord2; 4] = [
    GridCoord2::new(0, -1),
    GridCoord2::new(1, 0),
    GridCoord2::new(0, 1),
    GridCoord2::new(-1, 0),
];

pub const DIAGONAL_NEIGHBORS_2D: [GridCoord2; 4] = [
    GridCoord2::new(-1, -1),
    GridCoord2::new(1, -1),
    GridCoord2::new(-1, 1),
    GridCoord2::new(1, 1),
];

pub const ALL_NEIGHBORS_2D: [GridCoord2; 8] = [
    GridCoord2::new(-1, -1),
    GridCoord2::new(0, -1),
    GridCoord2::new(1, -1),
    GridCoord2::new(-1, 0),
    GridCoord2::new(1, 0),
    GridCoord2::new(-1, 1),
    GridCoord2::new(0, 1),
    GridCoord2::new(1, 1),
];

pub const DUAL_GRID_CORNER_OFFSETS: [GridCoord2; 4] = [
    GridCoord2::new(-1, -1),
    GridCoord2::new(0, -1),
    GridCoord2::new(-1, 0),
    GridCoord2::new(0, 0),
];

pub const AFFECTED_CORNER_OFFSETS: [GridCoord2; 4] = [
    GridCoord2::new(0, 0),
    GridCoord2::new(1, 0),
    GridCoord2::new(0, 1),
    GridCoord2::new(1, 1),
];

pub fn logic_cells_for_corner(corner: GridCoord2) -> [GridCoord2; 4] {
    DUAL_GRID_CORNER_OFFSETS.map(|offset| corner + offset)
}

pub fn affected_corners_for_logic_cell(cell: GridCoord2) -> [GridCoord2; 4] {
    AFFECTED_CORNER_OFFSETS.map(|offset| cell + offset)
}
