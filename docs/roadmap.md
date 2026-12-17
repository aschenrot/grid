# Grid — Current Roadmap

**Current direction (22 November 2026):** engine-neutral grid math, storage, dual-grid topology and optional procedural generation. The owner authorized removal of Godot and lab-owned generation in [#4](https://github.com/aschenrot/grid/issues/4). Independent sampled scalar noise and configurable CA are separately specified in [#2](https://github.com/aschenrot/grid/issues/2).

## Architecture

- `grid_math`: coordinates, shapes and checked indexing.
- `grid_storage`: generic grid storage and read/write traits.
- `tile_topology`: four-bit masks, visual descriptors, rotations and dirty-corner invalidation.
- `grid_prelude`: curated neutral exports, no procedural dependency.
- `grid_generation`: optional reusable procedural algorithms, with no engine ownership.
- `cli_dual_grid_demo`: downstream demonstration of the neutral APIs.
- Future engine and Riesel integration adapters belong outside Grid core.

## Hardening candidate

[Draft PR #12](https://github.com/aschenrot/grid/pull/12) is the hardening
candidate. The following describes implementation status, not test certification.

| Phase | State |
| --- | --- |
| 1 — Correctness | Checked arithmetic and storage bounds implemented |
| 2 — API invariants | Fallible constructors and dimension-preserving chunk mutation implemented |
| 3 — Universal topology | World sampling, region resolution and dirty batches implemented |
| 4 — Procedural generation | Scalar composition, checked regions, streaming and configurable CA implemented |
| 5 — Production readiness | Module separation, regression coverage, benchmarks and documentation implemented; release gates outstanding |

## Release gates

- Validate the exact candidate locally with cargo xtask check and locked metadata.
- Review downstream migration and compile actual consumers.
- Resolve root license texts and copyright ownership; review transitive licenses.
- Establish minimum supported Rust version and verify dependency resolution.
- Verify noise compatibility against independent historical fixtures and measure performance.
- Resolve patched FastNoiseLite distribution before registry publication; generation is publish = false.
- Verify benchmark reference completeness and archive integrity.

No CI is required. Source inspection is not compilation or runtime evidence.
Issue #2 is not fully implemented: protected-write CA, continuous transforms
and a dedicated finite sampled scalar type remain outside current scope.
Riesel owns graph semantics and execution. The Godot cutover remains documented
in [migration notes](migrations/godot-lab-cutover.md); no downstream migration
is implied. See [hardening migration](migrations/core-hardening.md).
