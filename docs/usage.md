# Grid Usage

Use `grid_prelude` for neutral grid and dual-grid topology. A simple example:

```rust
use grid_prelude::*;
let mut grid = DenseGrid2D::new(4, 4, CellType::Empty);
grid.set(LogicCellCoord::from_xy(1, 1).coord(), CellType::Wall);
let visual = form_visual_tiles(&grid);
assert_eq!(visual.get(VisualCornerCoord::from_xy(1, 1).coord()).unwrap().descriptor().mask().bits(), 0b1000);
```

## Optional procedural generation

```rust
use grid_generation::{fill_with_noise, NoiseFillSettings};
use grid_prelude::*;
let mut grid = DenseGrid2D::new(16, 16, CellType::Empty);
fill_with_noise(&mut grid, NoiseFillSettings::new(0.1, 0.8, 42));
```

The compatibility helper panics on invalid configuration or sampling failure.
Prefer checked generation for user-controlled settings:

```rust
use grid_generation::{NoiseFillSettings, try_fill_with_noise, try_generate_noise_region};
use grid_prelude::*;

fn generate() -> Result<(), grid_generation::NoiseConfigError> {
    let settings = NoiseFillSettings::new(0.1, 0.8, 42);
    let mut grid = DenseGrid2D::new(16, 16, CellType::Empty);
    try_fill_with_noise(&mut grid, settings)?;
    let region = GridRect::new(GridCoord2::new(-16, 0), GridSize2::new(16, 16));
    let _world = try_generate_noise_region(region, settings)?;
    Ok(())
}
```

For direct world-space streaming:

```rust
use grid_generation::{NoiseField2D, NoiseFieldSettings, NoiseSampleError,
    CheckedRegionWriteError, try_write_region_checked};
use grid_prelude::*;
use std::convert::Infallible;

fn stream() -> Result<(), CheckedRegionWriteError<NoiseSampleError, Infallible>> {
    let field = NoiseField2D::new(NoiseFieldSettings { scale: 0.1, seed: 42 });
    let region = GridRect::new(GridCoord2::new(-16, 0), GridSize2::new(16, 16));
    let mut grid = SparseGrid2D::new();
    try_write_region_checked(region, |p| field.try_sample(p), |_, v| v > 0.8,
        |p, occupied| {
            grid.set(p, occupied);
            Ok(())
        })
}
```

Streaming retains earlier writes on failure. Dense checked filling is transactional.
Scalar fields, explicit classification and configurable automata are available;
editable graph nodes remain downstream responsibilities.

## CLI and regression tests

```sh
cargo run --locked -p cli_dual_grid_demo -- --seed 123
cargo run --locked -p cli_dual_grid_demo -- --random-seed
cargo test --locked
cargo test --locked -p grid_generation
cargo test --locked -p tile_topology
```

## Engine adapters

The owner-authorized breaking [Grid #4 cutover](https://github.com/aschenrot/grid/issues/4) removes the `godot_grid` crate and Lab/World Lab APIs. No GDExtension exists in this workspace after the cutover. See [downstream migration instructions](migrations/godot-lab-cutover.md). The Riesel Workbench and optional RunenRender preview are independent consumers; they do not automatically migrate Godot projects.
