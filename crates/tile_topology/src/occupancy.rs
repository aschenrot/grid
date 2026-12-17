/// Minimal built-in cell type used by examples and demos.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Default)]
pub enum CellType {
    #[default]
    Empty,
    Wall,
}

/// Reports whether a logic-grid cell participates in topology masks.
pub trait Occupancy {
    fn is_occupied(&self) -> bool;
}

impl Occupancy for CellType {
    fn is_occupied(&self) -> bool {
        matches!(self, Self::Wall)
    }
}

impl Occupancy for bool {
    fn is_occupied(&self) -> bool {
        *self
    }
}
