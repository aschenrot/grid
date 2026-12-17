use fastnoise_lite::{FastNoiseLite, FractalType, NoiseType};
use grid_math::{ALL_NEIGHBORS_2D, GridCoord2, GridSize2};
use grid_storage::DenseGrid2D;
use rand::{Rng, SeedableRng, rngs::StdRng};
use tile_topology::CellType;

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct NoiseFillSettings {
    pub scale: f32,
    pub threshold: f32,
    pub seed: u32,
}

impl NoiseFillSettings {
    pub fn validate(self) -> Result<(), NoiseConfigError> {
        NoiseFieldSettings {
            scale: self.scale,
            seed: self.seed,
        }
        .validate()?;
        if !self.threshold.is_finite() {
            return Err(NoiseConfigError::NonFiniteThreshold);
        }
        Ok(())
    }

    pub const fn new(scale: f32, threshold: f32, seed: u32) -> Self {
        Self {
            scale,
            threshold,
            seed,
        }
    }
}

#[derive(Debug, Clone)]
pub struct SeededGridGenerator {
    rng: StdRng,
}

impl SeededGridGenerator {
    pub fn new(seed: u64) -> Self {
        Self {
            rng: StdRng::seed_from_u64(seed),
        }
    }

    pub fn next_seed(&mut self) -> u32 {
        self.rng.random()
    }

    pub fn noise_fill_settings(&mut self, scale: f32, threshold: f32) -> NoiseFillSettings {
        NoiseFillSettings::new(scale, threshold, self.next_seed())
    }
}

/// A scalar field sampled in signed world-grid coordinates.
pub trait ScalarField2D {
    fn sample(&self, coord: GridCoord2) -> f32;
}

impl<F: ScalarField2D + ?Sized> ScalarField2D for &F {
    fn sample(&self, coord: GridCoord2) -> f32 {
        (**self).sample(coord)
    }
}

/// A constant scalar field.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct ConstantField(pub f32);

impl ScalarField2D for ConstantField {
    fn sample(&self, _: GridCoord2) -> f32 {
        self.0
    }
}

/// A pointwise transformation of one field.
pub struct MappedField<F, M> {
    source: F,
    map: M,
}

impl<F: ScalarField2D, M: Fn(f32) -> f32> ScalarField2D for MappedField<F, M> {
    fn sample(&self, coord: GridCoord2) -> f32 {
        (self.map)(self.source.sample(coord))
    }
}

/// A pointwise combination of two fields at the same world coordinate.
pub struct CombinedField<A, B, M> {
    left: A,
    right: B,
    combine: M,
}

impl<A: ScalarField2D, B: ScalarField2D, M: Fn(f32, f32) -> f32> ScalarField2D
    for CombinedField<A, B, M>
{
    fn sample(&self, coord: GridCoord2) -> f32 {
        (self.combine)(self.left.sample(coord), self.right.sample(coord))
    }
}

/// Remaps integer world coordinates before sampling, with explicit fallback.
pub struct RemappedField<F, M> {
    source: F,
    remap: M,
    fallback: f32,
}

impl<F: ScalarField2D, M: Fn(GridCoord2) -> Option<GridCoord2>> ScalarField2D
    for RemappedField<F, M>
{
    fn sample(&self, coord: GridCoord2) -> f32 {
        (self.remap)(coord).map_or(self.fallback, |mapped| self.source.sample(mapped))
    }
}

/// Allocation-free composition of scalar fields using statically typed adapters.
pub trait ScalarFieldExt: ScalarField2D + Sized {
    fn map<M: Fn(f32) -> f32>(self, map: M) -> MappedField<Self, M> {
        MappedField { source: self, map }
    }

    fn combine<B: ScalarField2D, M: Fn(f32, f32) -> f32>(
        self,
        right: B,
        combine: M,
    ) -> CombinedField<Self, B, M> {
        CombinedField {
            left: self,
            right,
            combine,
        }
    }

    fn remap<M: Fn(GridCoord2) -> Option<GridCoord2>>(
        self,
        remap: M,
        fallback: f32,
    ) -> RemappedField<Self, M> {
        RemappedField {
            source: self,
            remap,
            fallback,
        }
    }
}

impl<F: ScalarField2D> ScalarFieldExt for F {}

/// Configuration of the legacy warped FBm noise field, independent of classification.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct NoiseFieldSettings {
    pub scale: f32,
    pub seed: u32,
}

/// Invalid noise configuration.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum NoiseConfigError {
    InvalidScale,
    NonFiniteThreshold,
}

impl NoiseFieldSettings {
    pub fn validate(self) -> Result<(), NoiseConfigError> {
        if !self.scale.is_finite() || self.scale <= 0.0 {
            return Err(NoiseConfigError::InvalidScale);
        }
        Ok(())
    }
}

/// Reusable scalar sampler preserving the legacy noise algorithm.
pub struct NoiseField2D {
    noise: FastNoiseLite,
}

impl NoiseField2D {
    pub fn new(settings: NoiseFieldSettings) -> Self {
        Self::try_new(settings).expect("invalid noise field configuration")
    }

    pub fn try_new(settings: NoiseFieldSettings) -> Result<Self, NoiseConfigError> {
        settings.validate()?;
        let mut noise = FastNoiseLite::new();
        noise.set_seed(Some(i32::from_ne_bytes(settings.seed.to_ne_bytes())));
        noise.set_noise_type(Some(NoiseType::OpenSimplex2));
        noise.set_fractal_type(Some(FractalType::FBm));
        noise.set_fractal_octaves(Some(4));
        noise.set_frequency(Some(settings.scale));
        Ok(Self { noise })
    }
}

impl ScalarField2D for NoiseField2D {
    fn sample(&self, coord: GridCoord2) -> f32 {
        let (x, y) = self.noise.domain_warp_2d(coord.x as f32, coord.y as f32);
        let value = (self.noise.get_noise_2d(x, y) + 1.0) / 2.0;
        (value * 1.3).clamp(0.0, 1.0)
    }
}

/// Strict threshold classification, matching the original noise fill.
pub fn classify_threshold(value: f32, threshold: f32) -> CellType {
    if value > threshold {
        CellType::Wall
    } else {
        CellType::Empty
    }
}

/// Generates arbitrary cell values from a scalar field over a world-space region.
/// Output indices are local; the classifier receives world coordinates.
/// Returns None for invalid extents or failed dense-buffer reservation.
pub fn try_generate_region<T, F, C>(
    field: &F,
    region: grid_math::GridRect,
    mut classify: C,
) -> Option<DenseGrid2D<T>>
where
    F: ScalarField2D + ?Sized,
    C: FnMut(GridCoord2, f32) -> T,
{
    region.checked_max_exclusive()?;
    DenseGrid2D::try_from_fn(region.size, |local| {
        let world = region.origin + local;
        classify(world, field.sample(world))
    })
}

/// Failure of streaming generation. Earlier successful writes are retained.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegionWriteError<E> {
    InvalidRegion,
    Write { coord: GridCoord2, source: E },
}

/// Streams classified world samples into a caller-provided storage writer.
///
/// The writer receives world coordinates in row-major order. Invalid regions
/// are rejected before sampling or writing. A writer error stops immediately;
/// this operation is not transactional.
pub fn try_write_region<T, F, C, W, E>(
    field: &F,
    region: grid_math::GridRect,
    mut classify: C,
    mut write: W,
) -> Result<(), RegionWriteError<E>>
where
    F: ScalarField2D + ?Sized,
    C: FnMut(GridCoord2, f32) -> T,
    W: FnMut(GridCoord2, T) -> Result<(), E>,
{
    let coords = region.try_iter().ok_or(RegionWriteError::InvalidRegion)?;
    for coord in coords {
        let value = classify(coord, field.sample(coord));
        write(coord, value).map_err(|source| RegionWriteError::Write { coord, source })?;
    }
    Ok(())
}

/// Fills an existing dense buffer from a field in local coordinates.
pub fn fill_from_field<T, F, C>(grid: &mut DenseGrid2D<T>, field: &F, mut classify: C)
where
    F: ScalarField2D + ?Sized,
    C: FnMut(GridCoord2, f32) -> T,
{
    for (coord, cell) in grid.iter_cells_mut() {
        *cell = classify(coord, field.sample(coord));
    }
}

pub fn fill_with_noise(grid: &mut DenseGrid2D<CellType>, settings: NoiseFillSettings) {
    try_fill_with_noise(grid, settings).expect("invalid noise fill configuration");
}

/// Validates configuration before mutating any cells.
pub fn try_fill_with_noise(
    grid: &mut DenseGrid2D<CellType>,
    settings: NoiseFillSettings,
) -> Result<(), NoiseConfigError> {
    settings.validate()?;
    let field = NoiseField2D::try_new(NoiseFieldSettings {
        scale: settings.scale,
        seed: settings.seed,
    })?;
    fill_from_field(grid, &field, |_, value| {
        classify_threshold(value, settings.threshold)
    });
    Ok(())
}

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

pub fn test_pattern(width: usize, height: usize) -> DenseGrid2D<CellType> {
    DenseGrid2D::from_fn(GridSize2::new(width, height), |coord| {
        if is_border(coord, width, height) || (i64::from(coord.x) + i64::from(coord.y)) % 5 == 0 {
            CellType::Wall
        } else {
            CellType::Empty
        }
    })
}

fn is_border(coord: GridCoord2, width: usize, height: usize) -> bool {
    let Ok(x) = usize::try_from(coord.x) else {
        return false;
    };
    let Ok(y) = usize::try_from(coord.y) else {
        return false;
    };

    x == 0 || y == 0 || x == width.saturating_sub(1) || y == height.saturating_sub(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exhaustive_automata_buffers_match_allocating_steps() {
        for bits in 0u16..512 {
            let input = DenseGrid2D::from_fn(GridSize2::new(3, 3), |coord| {
                bits & (1 << (coord.y * 3 + coord.x)) != 0
            });
            let mut output = DenseGrid2D::new(3, 3, false);
            for rule in [AutomataRule::CAVE, AutomataRule::LIFE] {
                assert!(cellular_automata_step_into(
                    &input,
                    &mut output,
                    rule,
                    |v| v
                ));
                assert_eq!(
                    output,
                    try_cellular_automata_step(&input, rule, |v| v).unwrap()
                );
            }
        }
    }

    #[test]
    fn scalar_sampling_is_repeatable_and_bounded_on_normal_domains() {
        for seed in [0, 1, 42, u32::MAX] {
            for scale in [0.01, 0.1, 1.0] {
                let settings = NoiseFieldSettings { scale, seed };
                let a = NoiseField2D::new(settings);
                let b = NoiseField2D::new(settings);
                for y in -16..=16 {
                    for x in -16..=16 {
                        let coord = GridCoord2::new(x, y);
                        let value = a.sample(coord);
                        assert!((0.0..=1.0).contains(&value));
                        assert_eq!(value.to_bits(), b.sample(coord).to_bits());
                    }
                }
            }
        }
    }

    use tile_topology::Occupancy;

    fn snapshot(grid: &DenseGrid2D<CellType>) -> Vec<CellType> {
        grid.cells().to_vec()
    }

    #[test]
    fn invalid_noise_configuration_does_not_mutate_grid() {
        let mut grid = DenseGrid2D::new(2, 2, CellType::Wall);
        for scale in [0.0, -1.0, f32::NAN, f32::INFINITY] {
            assert_eq!(
                try_fill_with_noise(&mut grid, NoiseFillSettings::new(scale, 0.5, 1)),
                Err(NoiseConfigError::InvalidScale)
            );
        }
        assert_eq!(
            try_fill_with_noise(&mut grid, NoiseFillSettings::new(0.1, f32::NAN, 1)),
            Err(NoiseConfigError::NonFiniteThreshold)
        );
        assert_eq!(grid.cells(), &[CellType::Wall; 4]);
        assert!(try_fill_with_noise(&mut grid, NoiseFillSettings::new(0.1, 2.0, 1)).is_ok());
        assert_eq!(grid.cells(), &[CellType::Empty; 4]);
    }

    #[test]
    fn streaming_generation_matches_dense_sparse_and_chunked_storage() {
        use grid_math::GridRect;
        use grid_storage::{ChunkedGrid2D, SparseGrid2D};
        let field = ConstantField(0.5);
        let region = GridRect::new(GridCoord2::new(-2, -1), GridSize2::new(4, 3));
        let classify = |coord: GridCoord2, _: f32| coord.x + coord.y;
        let dense = try_generate_region(&field, region, classify).unwrap();
        let mut sparse = SparseGrid2D::new();
        let mut chunked = ChunkedGrid2D::new(GridSize2::new(2, 2));
        try_write_region(&field, region, classify, |coord, value| {
            sparse.set(coord, value);
            chunked.set(coord, value, 0).ok_or(()).map(|_| ())
        })
        .unwrap();
        for (local, value) in dense.iter_cells() {
            let world = region.origin + local;
            assert_eq!(sparse.get(world), Some(value));
            assert_eq!(chunked.get(world), Some(value));
        }
    }

    #[test]
    fn streaming_generation_stops_on_writer_failure() {
        use grid_math::GridRect;
        let mut visited = Vec::new();
        let region = GridRect::new(GridCoord2::ZERO, GridSize2::new(3, 1));
        let result = try_write_region(
            &ConstantField(1.0),
            region,
            |_, value| value,
            |coord, _| {
                visited.push(coord);
                if coord.x == 1 {
                    Err("rejected")
                } else {
                    Ok(())
                }
            },
        );
        assert_eq!(
            result,
            Err(RegionWriteError::Write {
                coord: GridCoord2::new(1, 0),
                source: "rejected"
            })
        );
        assert_eq!(visited, vec![GridCoord2::ZERO, GridCoord2::new(1, 0)]);
        let invalid = GridRect::new(GridCoord2::new(i32::MAX, 0), GridSize2::new(1, 1));
        assert_eq!(
            try_write_region(
                &ConstantField(0.0),
                invalid,
                |_, value| value,
                |_, _| -> Result<(), ()> { panic!("invalid region must not write") }
            ),
            Err(RegionWriteError::InvalidRegion)
        );
    }

    #[test]
    fn automata_life_blinker_reuses_buffers() {
        let mut a = DenseGrid2D::new(5, 5, false);
        let mut b = DenseGrid2D::new(5, 5, false);
        for x in 1..=3 {
            a.set(GridCoord2::new(x, 2), true);
        }
        let original = a.clone();
        assert!(cellular_automata_step_into(
            &a,
            &mut b,
            AutomataRule::LIFE,
            |v| v
        ));
        for (coord, value) in b.iter_cells() {
            assert_eq!(*value, coord.x == 2 && (1..=3).contains(&coord.y));
        }
        assert!(cellular_automata_step_into(
            &b,
            &mut a,
            AutomataRule::LIFE,
            |v| v
        ));
        assert_eq!(a, original);
        let mut wrong = DenseGrid2D::new(1, 1, true);
        assert!(!cellular_automata_step_into(
            &a,
            &mut wrong,
            AutomataRule::LIFE,
            |v| v
        ));
        assert_eq!(wrong.cells(), &[true]);
    }

    #[test]
    fn automata_boundary_and_rule_validation() {
        let input = DenseGrid2D::new(1, 1, false);
        assert_eq!(
            try_cellular_automata_step(&input, AutomataRule::CAVE, |v| v)
                .unwrap()
                .cells(),
            &[true]
        );
        assert_eq!(
            try_cellular_automata_step(&input, AutomataRule::LIFE, |v| v)
                .unwrap()
                .cells(),
            &[false]
        );
        assert!(
            AutomataRule::try_new(
                AutomataNeighborhood::VonNeumann,
                AutomataBoundary::Empty,
                1 << 5,
                0
            )
            .is_none()
        );
        let rule = AutomataRule::try_new(
            AutomataNeighborhood::VonNeumann,
            AutomataBoundary::Occupied,
            1 << 4,
            0,
        )
        .unwrap();
        assert_eq!(
            try_cellular_automata_step(&input, rule, |v| v)
                .unwrap()
                .cells(),
            &[true]
        );
        assert_eq!(rule.next(false, 5), None);
        for count in 0..=8 {
            assert_eq!(AutomataRule::CAVE.next(false, count), Some(count >= 5));
            assert_eq!(AutomataRule::CAVE.next(true, count), Some(count >= 5));
        }
    }

    #[test]
    fn composed_fields_map_combine_and_remap() {
        struct X;
        impl ScalarField2D for X {
            fn sample(&self, coord: GridCoord2) -> f32 {
                coord.x as f32
            }
        }
        let source = X;
        let field = (&source)
            .remap(|coord| coord.checked_offset(2, 0), -10.0)
            .combine(ConstantField(3.0), |a, b| a + b)
            .map(|value| value * 2.0);
        assert_eq!(field.sample(GridCoord2::new(-4, 0)), 2.0);
        assert_eq!(field.sample(GridCoord2::new(i32::MAX, 0)), -14.0);
        assert_eq!(source.sample(GridCoord2::ZERO), 0.0);
        let region = grid_math::GridRect::new(GridCoord2::new(-4, 0), GridSize2::new(2, 1));
        let output = try_generate_region(&field, region, |_, value| value).unwrap();
        assert_eq!(output.cells(), &[2.0, 4.0]);
    }

    #[test]
    fn world_regions_match_independent_noise_samples() {
        use grid_math::GridRect;
        let field = NoiseField2D::new(NoiseFieldSettings {
            scale: 0.1,
            seed: 123,
        });
        let whole = try_generate_region(
            &field,
            GridRect::new(GridCoord2::new(-4, 0), GridSize2::new(8, 3)),
            |_, value| value,
        )
        .unwrap();
        for x in [-4, 0] {
            let part = try_generate_region(
                &field,
                GridRect::new(GridCoord2::new(x, 0), GridSize2::new(4, 3)),
                |_, value| value,
            )
            .unwrap();
            for (local, value) in part.iter_cells() {
                assert_eq!(
                    whole.get(GridCoord2::new(x + 4 + local.x, local.y)),
                    Some(value)
                );
            }
        }
        assert!(
            try_generate_region(
                &field,
                GridRect::new(GridCoord2::new(i32::MAX, 0), GridSize2::new(1, 1)),
                |_, value| value
            )
            .is_none()
        );
    }

    #[test]
    fn generic_classifier_preserves_world_coordinates() {
        struct Constant;
        impl ScalarField2D for Constant {
            fn sample(&self, _: GridCoord2) -> f32 {
                0.5
            }
        }
        let region = grid_math::GridRect::new(GridCoord2::new(-3, 7), GridSize2::new(2, 1));
        let grid = try_generate_region(&Constant, region, |coord, value| (coord, value)).unwrap();
        assert_eq!(
            grid.get(GridCoord2::ZERO),
            Some(&(GridCoord2::new(-3, 7), 0.5))
        );
        assert_eq!(classify_threshold(0.5, 0.5), CellType::Empty);
    }

    #[test]
    fn seeded_generator_is_deterministic() {
        let mut a = SeededGridGenerator::new(42);
        let mut b = SeededGridGenerator::new(42);

        assert_eq!(a.next_seed(), b.next_seed());
        assert_eq!(
            a.noise_fill_settings(0.1, 0.8),
            b.noise_fill_settings(0.1, 0.8)
        );
    }

    #[test]
    fn noise_fill_is_deterministic_for_same_seed() {
        let settings = NoiseFillSettings::new(0.1, 0.65, 123);
        let mut a = DenseGrid2D::new(8, 8, CellType::Empty);
        let mut b = DenseGrid2D::new(8, 8, CellType::Empty);

        fill_with_noise(&mut a, settings);
        fill_with_noise(&mut b, settings);

        assert_eq!(snapshot(&a), snapshot(&b));
    }

    #[test]
    fn test_pattern_creates_non_empty_grid() {
        let grid = test_pattern(5, 5);

        assert!(grid.get(GridCoord2::new(0, 0)).unwrap().is_occupied());
        assert!(grid.get(GridCoord2::new(2, 2)).is_some());
    }
}
