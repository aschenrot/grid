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

/// Configuration of the legacy warped FBm noise field, independent of classification.
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct NoiseFieldSettings {
    pub scale: f32,
    pub seed: u32,
}

/// Reusable scalar sampler preserving the legacy noise algorithm.
pub struct NoiseField2D {
    noise: FastNoiseLite,
}

impl NoiseField2D {
    pub fn new(settings: NoiseFieldSettings) -> Self {
        let mut noise = FastNoiseLite::new();
        noise.set_seed(Some(i32::from_ne_bytes(settings.seed.to_ne_bytes())));
        noise.set_noise_type(Some(NoiseType::OpenSimplex2));
        noise.set_fractal_type(Some(FractalType::FBm));
        noise.set_fractal_octaves(Some(4));
        noise.set_frequency(Some(settings.scale));
        Self { noise }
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
    let field = NoiseField2D::new(NoiseFieldSettings {
        scale: settings.scale,
        seed: settings.seed,
    });
    fill_from_field(grid, &field, |_, value| {
        classify_threshold(value, settings.threshold)
    });
}

pub fn cellular_automata_step(grid: &DenseGrid2D<CellType>) -> DenseGrid2D<CellType> {
    DenseGrid2D::from_fn(grid.size(), |coord| {
        let wall_neighbors = ALL_NEIGHBORS_2D
            .iter()
            .map(|offset| coord + *offset)
            .filter(|neighbor| {
                grid.get(*neighbor)
                    .is_none_or(tile_topology::Occupancy::is_occupied)
            })
            .count();

        if wall_neighbors >= 5 {
            CellType::Wall
        } else {
            CellType::Empty
        }
    })
}

pub fn test_pattern(width: usize, height: usize) -> DenseGrid2D<CellType> {
    DenseGrid2D::from_fn(GridSize2::new(width, height), |coord| {
        if is_border(coord, width, height) || (coord.x + coord.y) % 5 == 0 {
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
    use tile_topology::Occupancy;

    fn snapshot(grid: &DenseGrid2D<CellType>) -> Vec<CellType> {
        grid.cells().to_vec()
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
