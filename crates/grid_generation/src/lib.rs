//! Engine-independent scalar fields, region generation and cellular automata.

mod automata;
mod field;
mod noise;
mod pattern;
mod region;

pub use automata::{
    AutomataBoundary, AutomataNeighborhood, AutomataRule, cellular_automata_step,
    cellular_automata_step_into, try_cellular_automata_step,
};
pub use field::{
    CombinedField, ConstantField, MappedField, RemappedField, ScalarField2D, ScalarFieldExt,
};
pub use noise::{
    NoiseConfigError, NoiseSampleError, NoiseField2D, NoiseFieldSettings, NoiseFillSettings, SeededGridGenerator,
    classify_threshold, fill_with_noise, try_fill_with_noise, try_generate_noise_region,
};
pub use pattern::test_pattern;
pub use region::{CheckedRegionWriteError, try_write_region_checked, RegionSampleError, try_generate_region_checked, RegionWriteError, fill_from_field, try_generate_region, try_write_region};

#[cfg(test)]
use grid_math::{GridCoord2, GridSize2};
#[cfg(test)]
use grid_storage::DenseGrid2D;
#[cfg(test)]
use tile_topology::CellType;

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
