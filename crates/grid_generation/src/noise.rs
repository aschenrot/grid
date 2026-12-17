use crate::{RegionSampleError, ScalarField2D, try_generate_region_checked};
use fastnoise_lite::{FastNoiseLite, FractalType, NoiseType};
use grid_math::GridCoord2;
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
    InvalidRegion,
    Allocation,
    Sample {
        coord: GridCoord2,
        source: NoiseSampleError,
    },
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
    scale: f32,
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
        Ok(Self {
            noise,
            scale: settings.scale,
        })
    }
}

/// Sampling failed because a transformed lattice coordinate is out of range.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct NoiseSampleError;

fn lattice_valid(x: f32, y: f32) -> bool {
    let range = -2147483648.0_f32..2147483648.0_f32;
    range.contains(&x) && x != range.start && range.contains(&y) && y != range.start
}

fn skew(x: f32, y: f32) -> (f32, f32) {
    let t = (x + y) * (0.5 * (1.7320508_f32 - 1.0));
    (x + t, y + t)
}

impl NoiseField2D {
    /// Checks the single warp and all four FBm lattice coordinates before evaluation.
    /// Uses the same f32 transformation order as the pinned dependency.
    pub fn try_sample(&self, coord: GridCoord2) -> Result<f32, NoiseSampleError> {
        let (x, y) = (coord.x as f32, coord.y as f32);
        let (sx, sy) = skew(x, y);
        if !lattice_valid(sx * self.scale, sy * self.scale) {
            return Err(NoiseSampleError);
        }
        let (x, y) = self.noise.domain_warp_2d(x, y);
        let (mut sx, mut sy) = skew(x * self.scale, y * self.scale);
        for _ in 0..4 {
            if !lattice_valid(sx, sy) {
                return Err(NoiseSampleError);
            }
            sx *= 2.0;
            sy *= 2.0;
        }
        let value = (self.noise.get_noise_2d(x, y) + 1.0) / 2.0;
        if !value.is_finite() {
            return Err(NoiseSampleError);
        }
        Ok((value * 1.3).clamp(0.0, 1.0))
    }
}

impl ScalarField2D for NoiseField2D {
    fn sample(&self, coord: GridCoord2) -> f32 {
        self.try_sample(coord)
            .expect("noise lattice coordinate out of range")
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

pub fn fill_with_noise(grid: &mut DenseGrid2D<CellType>, settings: NoiseFillSettings) {
    try_fill_with_noise(grid, settings).expect("invalid noise fill configuration");
}

/// Transactional fill: configuration, allocation and sampling failures leave the grid unchanged.
pub fn try_fill_with_noise(
    grid: &mut DenseGrid2D<CellType>,
    settings: NoiseFillSettings,
) -> Result<(), NoiseConfigError> {
    let replacement =
        try_generate_noise_region(grid_math::GridRect::from_size(grid.size()), settings)?;
    *grid = replacement;
    Ok(())
}

/// Generates a classified world-space noise region without returning partial results.
pub fn try_generate_noise_region(
    region: grid_math::GridRect,
    settings: NoiseFillSettings,
) -> Result<DenseGrid2D<CellType>, NoiseConfigError> {
    settings.validate()?;
    let field = NoiseField2D::try_new(NoiseFieldSettings {
        scale: settings.scale,
        seed: settings.seed,
    })?;
    try_generate_region_checked(
        region,
        CellType::Empty,
        |coord| field.try_sample(coord),
        |_, value| classify_threshold(value, settings.threshold),
    )
    .map_err(|error| match error {
        RegionSampleError::InvalidRegion => NoiseConfigError::InvalidRegion,
        RegionSampleError::Allocation => NoiseConfigError::Allocation,
        RegionSampleError::Sample { coord, source } => NoiseConfigError::Sample { coord, source },
    })
}

#[cfg(test)]
mod safety_tests {
    use super::*;

    #[test]
    fn wrapping_seed_boundary_is_repeatable() {
        for seed in [
            2147483643,
            2147483644,
            2147483645,
            2147483646,
            2147483647,
            2147483648,
            u32::MAX,
        ] {
            let field = NoiseField2D::new(NoiseFieldSettings { scale: 0.1, seed });
            let coord = GridCoord2::new(-17, 29);
            let value = field.try_sample(coord).unwrap();
            assert!((0.0..=1.0).contains(&value));
            assert_eq!(value.to_bits(), field.try_sample(coord).unwrap().to_bits());
        }
    }

    #[test]
    fn transformed_coordinate_limits_are_checked() {
        let field = NoiseField2D::new(NoiseFieldSettings {
            scale: 1.0,
            seed: 42,
        });
        for x in [i32::MIN, i32::MAX] {
            assert_eq!(
                field.try_sample(GridCoord2::new(x, x)),
                Err(NoiseSampleError)
            );
        }
        let huge = NoiseField2D::new(NoiseFieldSettings {
            scale: f32::MAX,
            seed: 42,
        });
        assert_eq!(
            huge.try_sample(GridCoord2::new(1, 1)),
            Err(NoiseSampleError)
        );
        let small = NoiseField2D::new(NoiseFieldSettings {
            scale: 0.001,
            seed: 42,
        });
        assert!(
            small
                .try_sample(GridCoord2::new(i32::MIN, i32::MAX))
                .is_ok()
        );
    }

    #[test]
    fn checked_sampling_preserves_legacy_pipeline_bits() {
        for seed in [0, 1, 42, u32::MAX] {
            for scale in [0.01, 0.1, 1.0] {
                let field = NoiseField2D::new(NoiseFieldSettings { scale, seed });
                for y in -16..=16 {
                    for x in -16..=16 {
                        let (wx, wy) = field.noise.domain_warp_2d(x as f32, y as f32);
                        let expected = (((field.noise.get_noise_2d(wx, wy) + 1.0) / 2.0) * 1.3)
                            .clamp(0.0, 1.0);
                        assert_eq!(
                            field.try_sample(GridCoord2::new(x, y)).unwrap().to_bits(),
                            expected.to_bits()
                        );
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod transaction_tests {
    use super::*;

    #[test]
    fn sampling_failure_leaves_existing_grid_unchanged() {
        let mut grid = DenseGrid2D::new(2, 2, CellType::Wall);
        let original = grid.clone();
        let error =
            try_fill_with_noise(&mut grid, NoiseFillSettings::new(f32::MAX, 0.5, 42)).unwrap_err();
        assert!(matches!(error, NoiseConfigError::Sample { .. }));
        assert_eq!(grid, original);
    }

    #[test]
    fn checked_region_matches_local_fill() {
        let settings = NoiseFillSettings::new(0.1, 0.5, 42);
        let mut grid = DenseGrid2D::new(8, 8, CellType::Empty);
        try_fill_with_noise(&mut grid, settings).unwrap();
        assert_eq!(
            grid,
            try_generate_noise_region(grid_math::GridRect::from_size(grid.size()), settings)
                .unwrap()
        );
    }
}

impl std::fmt::Display for NoiseSampleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "noise lattice domain or scalar result is invalid")
    }
}
impl std::error::Error for NoiseSampleError {}
impl std::fmt::Display for NoiseConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidScale => write!(f, "noise scale must be finite and positive"),
            Self::NonFiniteThreshold => write!(f, "noise threshold must be finite"),
            Self::InvalidRegion => write!(f, "invalid noise region"),
            Self::Allocation => write!(f, "noise buffer allocation failed"),
            Self::Sample { coord, source } => write!(f, "noise sample at {coord:?}: {source}"),
        }
    }
}
impl std::error::Error for NoiseConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Sample { source, .. } => Some(source),
            _ => None,
        }
    }
}
