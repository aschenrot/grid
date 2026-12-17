# Generation Boundary

`grid_generation` is an optional **engine-neutral** consumer of `grid_math`, `grid_storage`, and `tile_topology`. None of the core crates depends on it.

## Active generation APIs

- ScalarField2D, NoiseField2D and ConstantField provide world-coordinate sampling.
- ScalarFieldExt composes pointwise maps, binary combinations and checked integer coordinate remapping without intermediate grids.
- try_generate_region produces locally indexed dense output; classifiers receive world coordinates.
- try_write_region streams to a fallible writer in row-major world order. Invalid extents are rejected before writes; writer failures retain earlier writes.
- fill_from_field reuses a dense buffer with local coordinates.
- AutomataRule configures Moore or Von Neumann neighborhoods, missing-neighbor occupancy and birth/survival bitsets.
- cellular_automata_step_into reuses equally sized distinct buffers for synchronous steps; try_cellular_automata_step allocates fallibly.
- NoiseFillSettings, SeededGridGenerator, fill_with_noise, cellular_automata_step and test_pattern remain compatibility entry points.

## Configuration and determinism

Noise scale must be finite and positive; thresholds must be finite. Finite
thresholds outside [0, 1] intentionally remain valid. Checked constructors and
try_fill_with_noise return NoiseConfigError before mutation on invalid settings or sampling failure.
Legacy infallible entry points panic for invalid configuration or sampling failure.

Noise retains the previous warped OpenSimplex2 FBm algorithm and f32 sampling.
Large world coordinates can lose precision; finite settings alone do not
guarantee a valid sampling domain for extreme frequencies. Checked sampling rejects invalid transformed lattice coordinates and nonfinite results. Custom
fields and transformations may return non-finite values. Deterministic output
requires deterministic callbacks and stable inputs; cross-version and
cross-platform bitwise reproducibility is not guaranteed.

AutomataRule::CAVE retains the eight-neighbor, occupied-boundary, >=5 rule.
AutomataRule::LIFE uses empty boundaries and B3/S23. Missing samples are empty
for the center cell; the boundary policy controls missing neighbors.
Current public automata steps operate on finite dense grids.

The implementation does not claim full compliance with [Grid #2](https://github.com/aschenrot/grid/issues/2): protected-write CA, continuous domain transforms and a dedicated finite sampled scalar type are not supplied.

## Owner-authorized Godot/World Lab cutover

The former `adapters/godot_grid` package, `grid_generation::Lab*` types, `generate_lab_chunk` functions, owned-halo formation, layer constants and product-specific collision merge helpers have been **removed in [#4](https://github.com/aschenrot/grid/issues/4)**. The preceding documentation asserted these lab APIs were outside Grid while the actual source still implemented them; this breaking cutover resolves the contradictory boundary.

The old Godot adapter used those APIs. Any *external* World Lab or GDExtension consumer must explicitly migrate or pin a pre-cutover commit. The change does not prove downstream migration or output compatibility. See [migration instructions](migrations/godot-lab-cutover.md).

## Non-goals

This crate must not own Godot nodes, GDScript data or chunk-provider diagnostics; ECS, SDF or game-specific meaning; rendering, editor graphs, capability/provider registries, process management, network transports, GPU resources, world save/load or asset catalogs. Core topology remains authoritative in `tile_topology`.


## Checked generation and release constraints

`NoiseField2D::try_sample` checks the pinned 2D lattice domain.
`try_generate_noise_region` and `try_generate_region_checked` return no partial
dense output. `try_fill_with_noise` stages a replacement grid and commits it
only on success, requiring an additional dense allocation. Caller callback
side effects are not transactional. Existing streaming writers retain earlier
successful writes.

`NoiseConfigError` now includes region, allocation and coordinate-specific
sampling failures. Exhaustive downstream matches must handle the new variants.

The local FastNoiseLite patch is required for seed safety. Cargo packaging
normalizes path dependencies with versions to registry dependencies; publishing
grid_generation against unpatched registry 1.1.1 would lose the correction.
Do not publish grid_generation until the patched dependency is available from
an appropriate registry or the implementation is packaged internally with its
license and provenance. Local Git workspace consumers retain the vendored patch.

### Distribution guard and streaming errors

The generation crate is marked `publish = false` until a distribution strategy preserves the patched noise implementation. Git and local workspace consumers remain supported. The vendored source retains its MIT license; workspace licensing does not replace that notice.

`try_write_region_checked` accepts a fallible sampler and writer, reports the failing world coordinate and stops immediately. Earlier writes remain committed. Noise and region errors implement Display and Error (generic sources must implement Error for error chaining).

The statistical benchmark suite now includes transactional fill and checked region allocation at every selected size. Fast has 12 cases and full has 75; older reference baselines lack these new workloads and must not be treated as complete comparisons.
