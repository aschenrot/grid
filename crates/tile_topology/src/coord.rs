use grid_math::{GridCoord2, AFFECTED_CORNER_OFFSETS, DUAL_GRID_CORNER_OFFSETS};

/// Coordinate in the logic-cell grid.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LogicCellCoord(GridCoord2);

impl LogicCellCoord {
    pub const ZERO: Self = Self(GridCoord2::ZERO);

    pub const fn new(coord: GridCoord2) -> Self {
        Self(coord)
    }

    pub const fn from_xy(x: i32, y: i32) -> Self {
        Self(GridCoord2::new(x, y))
    }

    pub const fn coord(self) -> GridCoord2 {
        self.0
    }

    pub const fn x(self) -> i32 {
        self.0.x
    }

    pub const fn y(self) -> i32 {
        self.0.y
    }

    pub const fn checked_offset(self, dx: i32, dy: i32) -> Option<Self> {
        match self.0.checked_offset(dx, dy) {
            Some(coord) => Some(Self(coord)),
            None => None,
        }
    }

    pub const fn offset(self, dx: i32, dy: i32) -> Self {
        Self(self.0.offset(dx, dy))
    }
}

impl From<GridCoord2> for LogicCellCoord {
    fn from(coord: GridCoord2) -> Self {
        Self::new(coord)
    }
}

impl From<LogicCellCoord> for GridCoord2 {
    fn from(coord: LogicCellCoord) -> Self {
        coord.coord()
    }
}

/// Coordinate in the visual corner grid.
///
/// A visual corner `(cx, cy)` samples the four logic cells around that corner.
#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct VisualCornerCoord(GridCoord2);

impl VisualCornerCoord {
    pub const ZERO: Self = Self(GridCoord2::ZERO);

    pub const fn new(coord: GridCoord2) -> Self {
        Self(coord)
    }

    pub const fn from_xy(x: i32, y: i32) -> Self {
        Self(GridCoord2::new(x, y))
    }

    pub const fn coord(self) -> GridCoord2 {
        self.0
    }

    pub const fn x(self) -> i32 {
        self.0.x
    }

    pub const fn y(self) -> i32 {
        self.0.y
    }

    pub const fn checked_offset(self, dx: i32, dy: i32) -> Option<Self> {
        match self.0.checked_offset(dx, dy) {
            Some(coord) => Some(Self(coord)),
            None => None,
        }
    }

    pub const fn offset(self, dx: i32, dy: i32) -> Self {
        Self(self.0.offset(dx, dy))
    }
}

impl From<GridCoord2> for VisualCornerCoord {
    fn from(coord: GridCoord2) -> Self {
        Self::new(coord)
    }
}

impl From<VisualCornerCoord> for GridCoord2 {
    fn from(coord: VisualCornerCoord) -> Self {
        coord.coord()
    }
}

/// One visual-grid corner with explicit coordinate semantics.
#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct DualGridCorner {
    coord: VisualCornerCoord,
}

impl DualGridCorner {
    pub const fn from_visual_coord(coord: VisualCornerCoord) -> Self {
        Self { coord }
    }

    pub const fn visual_coord(self) -> VisualCornerCoord {
        self.coord
    }
}

/// Deduplicates representable dirty corners in row-major world order (y, then x).
pub fn affected_visual_corners_for_logic_cells<I>(cells: I) -> Vec<VisualCornerCoord>
where
    I: IntoIterator<Item = LogicCellCoord>,
{
    let mut corners = std::collections::BTreeSet::new();
    for cell in cells {
        for corner in checked_affected_visual_corners_for_logic_cell(cell)
            .into_iter()
            .flatten()
        {
            corners.insert((corner.y(), corner.x()));
        }
    }
    corners
        .into_iter()
        .map(|(y, x)| VisualCornerCoord::from_xy(x, y))
        .collect()
}

/// Returns exactly the four visual corners affected by one changed logic cell.
pub fn affected_visual_corners_for_logic_cell(cell: LogicCellCoord) -> [VisualCornerCoord; 4] {
    checked_affected_visual_corners_for_logic_cell(cell)
        .map(|corner| corner.expect("visual corner exceeds coordinate range"))
}

/// Returns the four logic cells sampled by one visual corner in mask bit order.
pub fn logic_cells_for_visual_corner(corner: VisualCornerCoord) -> [LogicCellCoord; 4] {
    checked_logic_cells_for_visual_corner(corner)
        .map(|cell| cell.expect("logic cell exceeds coordinate range"))
}

/// Preserves mask bit order; unrepresentable cells are absent.
pub fn checked_logic_cells_for_visual_corner(
    corner: VisualCornerCoord,
) -> [Option<LogicCellCoord>; 4] {
    DUAL_GRID_CORNER_OFFSETS
        .map(|offset| corner.coord().checked_add(offset).map(LogicCellCoord::new))
}

/// Preserves corner order; unrepresentable corners are absent.
pub fn checked_affected_visual_corners_for_logic_cell(
    cell: LogicCellCoord,
) -> [Option<VisualCornerCoord>; 4] {
    AFFECTED_CORNER_OFFSETS
        .map(|offset| cell.coord().checked_add(offset).map(VisualCornerCoord::new))
}
