# Crate Boundaries

## Dependency Direction

Arrows below mean "depends on".

```text
grid_storage -> grid_math
tile_topology -> grid_math + grid_storage
grid_prelude -> grid_math + grid_storage + tile_topology
grid_generation -> grid_math + grid_storage + tile_topology
                + FastNoiseLite + rand
cli_dual_grid_demo -> grid_prelude + grid_generation
xtask -> standard library
```

`grid_math` has no required dependencies. `grid_storage` depends only on
`grid_math`. `tile_topology` depends only on `grid_math` and `grid_storage`.
`grid_generation` is a consumer crate and is not part of the core dependency
chain. `grid_prelude` does not re-export generation so normal core users do not
pull procedural dependencies by accident. See `docs/generation-boundary.md` for
the current neutral-generation boundary. The former Godot adapter and World Lab
API were explicitly removed in [#4](https://github.com/aschenrot/grid/issues/4);
see `docs/migrations/godot-lab-cutover.md`.

## Workspace Policy

Default workspace members are core crates only:

- `crates/grid_math`
- `crates/grid_storage`
- `crates/tile_topology`
- `crates/grid_prelude`

The CLI demo, generation and dependency-free xtask are workspace members outside
the default build. Local xtask validation explicitly checks the entire workspace. Engine adapters, if needed, are
separate downstream integrations.

## Prelude export policy

The prelude explicitly re-exports the existing core API from each owning crate.
New core items are not automatically added to the prelude; additions require
an intentional compatibility review. Existing names and aliases remain
available. The downstream integration test inventories all 62 current names.

The default prelude has no optional features enabled. Consumers can enable
`grid_prelude/glam` to forward `grid_math/glam`; this enables conversion
implementations without re-exporting glam itself. Generation remains an
explicit separate dependency. No profiling or benchmark dependency is
introduced into the core dependency chain.

Criterion is generation-only and development-only. Cargo feature unification
can enable optional features through other consumers. The local FastNoiseLite
patch is not a registry distribution solution; generation publication is blocked.
