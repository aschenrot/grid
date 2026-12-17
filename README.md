# Grid

Reusable, **engine-neutral** grid storage, dual-grid topology, and optional procedural generation.

## Workspace

The default Cargo workspace builds only:
- `crates/grid_math`
- `crates/grid_storage`
- `crates/tile_topology`
- `crates/grid_prelude`

The optional `crates/grid_generation` and `demos/cli_dual_grid_demo` are separate workspace members, as is the local `xtask` tool. No game engine, ECS, UI, renderer, or adapter dependency is required by the core.

**Breaking change:** the Godot adapter and lab-specific chunk generator were removed in the owner-authorized [Grid #4 clean cutover](https://github.com/aschenrot/grid/issues/4). Existing external Godot integrations are **not automatically migrated**. See [migration notes](docs/migrations/godot-lab-cutover.md).

## Core usage

```rust
use grid_prelude::*;

let mut grid = DenseGrid2D::new(4, 4, CellType::Empty);
grid.set(LogicCellCoord::from_xy(1, 1).coord(), CellType::Wall);

let visual = form_visual_tiles(&grid);
let tile = visual
    .get(VisualCornerCoord::from_xy(1, 1).coord())
    .unwrap();

assert_eq!(tile.descriptor().mask().bits(), 0b1000);
```

## World-space topology

```rust
use grid_prelude::*;

let mut grid = ChunkedGrid2D::new(GridSize2::new(16, 16));
grid.set(GridCoord2::new(-1, 0), true, false);
grid.set(GridCoord2::ZERO, true, false);
let region = GridRect::new(GridCoord2::new(-16, 0), GridSize2::new(32, 16));
let visual = try_form_visual_region(&grid, region).unwrap();
let updates = DualGridResolver::default().resolve_logic_cells(
    &grid, [LogicCellCoord::ZERO],
);
```

See [architecture](docs/architecture.md) for sampling, region ownership and
incremental update contracts. Chunk mutation now returns a dimension-preserving
`ChunkMut` wrapper instead of a mutable dense-grid reference.

## Distribution and licensing

Generation uses a locally patched FastNoiseLite 1.1.1 and is marked
`publish = false`. Use a Git checkout or local workspace dependency; registry
publication is not ready. See [generation contracts](docs/generation-boundary.md)
and [hardening migration notes](docs/migrations/core-hardening.md).
The workspace declares MIT OR Apache-2.0; root license texts must be supplied
and reviewed before release. The vendored MIT notice is retained in
`vendor/fastnoise-lite/LICENSE`.

## Local validation

Validation runs locally only; this repository does not use GitHub Actions CI.
Run from the workspace root with a Rust toolchain supporting edition 2024 and the locked dependencies. Install `rustfmt` and `clippy` if needed.

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --all-features --locked
cargo test --workspace --all-features --release --locked
cargo doc --workspace --all-features --no-deps --locked
cargo test --locked
cargo test --locked -p grid_generation
cargo test --locked -p tile_topology
cargo run --locked -p cli_dual_grid_demo -- --seed 123
cargo metadata --locked --no-deps
```

The legacy noise and cave algorithms remain available for valid configurations. Independent scalar fields, composition, configurable automata and streaming generation are available in the optional generation crate. See [generation contracts](docs/generation-boundary.md) for limitations and remaining [Grid #2](https://github.com/aschenrot/grid/issues/2) scope. Graph nodes, typed ports and execution remain the responsibility of consuming applications/platforms such as Riesel, not Grid core.

### Local task runner

```sh
cargo xtask check
cargo xtask sync
```

`check` formats the workspace and runs strict Clippy and debug/release tests.
`sync` requires a clean tracked working tree, pulls fast-forward only, runs the
same checks, commits tracked formatting changes if necessary, and pushes.
If pulling changes the task runner or build configuration, sync stops; rerun it
with the rebuilt tool. Pull explicitly before the first run after updating xtask.
Both commands suppress successful subprocess output and report failures.
No CI is required. Run from a checkout with Cargo and Git available.


### Local performance benchmarks

Run `cargo xtask bench` independently of correctness validation. It runs the
locked, optimized workspace benchmark target with fixed 128x128 inputs,
16x16 chunks, noise seed 42, one warm-up batch and nine timed batches per
workload. Output is minimum, median and maximum nanoseconds per labeled unit.
Setup is outside timed batches; allocating operations include allocation and
destruction. Dirty topology measures resolution only, not applying updates.
Storage reads are sequential hits, not random accesses or missing cells.
Automata repeatedly step the same input to isolate buffer allocation effects.

Record the commit, `rustc -Vv`, CPU, OS and build flags alongside results.
Compare repeated runs on the same machine under similar load. No timing
thresholds are enforced and no benchmark runs during `xtask sync`.

For statistical profiles, reference protection and archive export, see the
[Criterion guide](tools/criterion/README.md). Fast runs 12 cases; full runs 75.
