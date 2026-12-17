use grid_math::{ALL_NEIGHBORS_2D, GridCoord2};
use grid_storage::DenseGrid2D;
use tile_topology::CellType;

/// Neighborhood used by a binary cellular automaton.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum AutomataNeighborhood {
    Moore,
    VonNeumann,
}

impl AutomataNeighborhood {
    fn offsets(self) -> &'static [GridCoord2] {
        match self {
            Self::Moore => &ALL_NEIGHBORS_2D,
            Self::VonNeumann => &grid_math::ORTHOGONAL_NEIGHBORS_2D,
        }
    }
}

/// Occupancy of missing or unrepresentable neighbors.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum AutomataBoundary {
    Empty,
    Occupied,
}

/// Birth and survival bitsets: bit n enables a transition with n occupied neighbors.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct AutomataRule {
    neighborhood: AutomataNeighborhood,
    boundary: AutomataBoundary,
    birth: u16,
    survival: u16,
}

impl AutomataRule {
    pub const CAVE: Self = Self {
        neighborhood: AutomataNeighborhood::Moore,
        boundary: AutomataBoundary::Occupied,
        birth: 0b111100000,
        survival: 0b111100000,
    };

    pub const LIFE: Self = Self {
        neighborhood: AutomataNeighborhood::Moore,
        boundary: AutomataBoundary::Empty,
        birth: 1 << 3,
        survival: (1 << 2) | (1 << 3),
    };

    pub fn try_new(
        neighborhood: AutomataNeighborhood,
        boundary: AutomataBoundary,
        birth: u16,
        survival: u16,
    ) -> Option<Self> {
        let allowed = (1u16 << (neighborhood.offsets().len() + 1)) - 1;
        if (birth | survival) & !allowed != 0 {
            return None;
        }
        Some(Self {
            neighborhood,
            boundary,
            birth,
            survival,
        })
    }

    /// Returns the next occupancy, or None for an impossible neighbor count.
    pub fn next(self, occupied: bool, neighbors: usize) -> Option<bool> {
        if neighbors > self.neighborhood.offsets().len() {
            return None;
        }
        let mask = if occupied { self.survival } else { self.birth };
        Some(mask & (1 << neighbors) != 0)
    }
}

fn automata_cell<G>(grid: &G, coord: GridCoord2, rule: AutomataRule) -> bool
where
    G: grid_storage::GridSample2D + ?Sized,
    G::Cell: tile_topology::Occupancy,
{
    use tile_topology::Occupancy;
    let occupied = grid.sample(coord).is_some_and(Occupancy::is_occupied);
    let neighbors = rule
        .neighborhood
        .offsets()
        .iter()
        .filter(|offset| {
            coord
                .checked_add(**offset)
                .and_then(|neighbor| grid.sample(neighbor))
                .map_or(
                    rule.boundary == AutomataBoundary::Occupied,
                    Occupancy::is_occupied,
                )
        })
        .count();
    rule.next(occupied, neighbors)
        .expect("valid neighborhood count")
}

/// Writes a synchronous step into an existing equally sized buffer.
/// Returns false without modifying output if dimensions differ.
pub fn cellular_automata_step_into<T, U, C>(
    input: &DenseGrid2D<T>,
    output: &mut DenseGrid2D<U>,
    rule: AutomataRule,
    mut classify: C,
) -> bool
where
    T: tile_topology::Occupancy,
    C: FnMut(bool) -> U,
{
    if input.size() != output.size() {
        return false;
    }
    for (coord, cell) in output.iter_cells_mut() {
        *cell = classify(automata_cell(input, coord, rule));
    }
    true
}

/// Allocates an output buffer for a configurable binary automata step.
pub fn try_cellular_automata_step<T, U, C>(
    input: &DenseGrid2D<T>,
    rule: AutomataRule,
    mut classify: C,
) -> Option<DenseGrid2D<U>>
where
    T: tile_topology::Occupancy,
    C: FnMut(bool) -> U,
{
    DenseGrid2D::try_from_fn(input.size(), |coord| {
        classify(automata_cell(input, coord, rule))
    })
}

pub fn cellular_automata_step(grid: &DenseGrid2D<CellType>) -> DenseGrid2D<CellType> {
    try_cellular_automata_step(grid, AutomataRule::CAVE, |occupied| {
        if occupied {
            CellType::Wall
        } else {
            CellType::Empty
        }
    })
    .expect("automata output allocation failed")
}
