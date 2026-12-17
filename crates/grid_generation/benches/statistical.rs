use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use grid_generation::{
    AutomataRule, NoiseField2D, NoiseFieldSettings, ScalarField2D, ScalarFieldExt,
    cellular_automata_step_into, try_cellular_automata_step,
};
use grid_math::{GridCoord2, GridSize2, row_major_index};
use grid_storage::{ChunkedGrid2D, DenseGrid2D, SparseGrid2D};
use std::hint::black_box;
use tile_topology::{DualGridResolver, LogicCellCoord};

fn workloads(c: &mut Criterion) {
    let fast = std::env::var_os("GRID_BENCH_FAST").is_some();
    let sides: &[usize] = if fast { &[128] } else { &[32, 128, 512] };
    for &side in sides {
        let size = GridSize2::new(side, side);
        let coords: Vec<_> = (0..side as i32)
            .flat_map(|y| (0..side as i32).map(move |x| GridCoord2::new(x, y)))
            .collect();
        let dense = DenseGrid2D::from_fn(size, |p| (p.x + p.y) % 3 == 0);
        let mut sparse = SparseGrid2D::new();
        for (p, v) in dense.iter_cells() {
            sparse.set(p, *v);
        }
        let mut group = c.benchmark_group("lookup");
        group.throughput(Throughput::Elements(coords.len() as u64));
        for (pattern, points) in [
            ("sequential", coords.clone()),
            (
                "permuted",
                (0..coords.len())
                    .map(|i| coords[i.wrapping_mul(40503) % coords.len()])
                    .collect(),
            ),
        ] {
            if fast && pattern != "sequential" {
                continue;
            }
            let label = format!("{side}/{pattern}");
            group.bench_function(BenchmarkId::new("index", &label), |b| {
                b.iter(|| {
                    for &p in &points {
                        black_box(row_major_index(black_box(p), size));
                    }
                })
            });
            group.bench_function(BenchmarkId::new("dense", &label), |b| {
                b.iter(|| {
                    for &p in &points {
                        black_box(dense.get(black_box(p)));
                    }
                })
            });
            group.bench_function(BenchmarkId::new("sparse", &label), |b| {
                b.iter(|| {
                    for &p in &points {
                        black_box(sparse.get(black_box(p)));
                    }
                })
            });
            for chunk in [8, 16, 32, 64] {
                if fast && chunk != 16 {
                    continue;
                }
                let mut grid = ChunkedGrid2D::new(GridSize2::new(chunk, chunk));
                for (p, v) in dense.iter_cells() {
                    assert!(grid.set(p, *v, false).is_some());
                }
                group.bench_function(BenchmarkId::new(format!("chunked-{chunk}"), &label), |b| {
                    b.iter(|| {
                        for &p in &points {
                            black_box(grid.get(black_box(p)));
                        }
                    })
                });
            }
        }
        group.finish();
        let resolver = DualGridResolver::default();
        let mut group = c.benchmark_group("topology");
        group.bench_function(BenchmarkId::new("full", side), |b| {
            b.iter(|| resolver.form_visual_tiles(black_box(&dense)))
        });
        for count in [1, 16, 256, 1024] {
            if fast && count != 16 {
                continue;
            }
            let dirty: Vec<_> = coords
                .iter()
                .take(count)
                .copied()
                .map(LogicCellCoord::new)
                .collect();
            group.bench_function(BenchmarkId::new(format!("dirty-{count}"), side), |b| {
                b.iter(|| {
                    resolver
                        .resolve_logic_cells(black_box(&dense), black_box(dirty.iter().copied()))
                })
            });
        }
        group.finish();
        let noise = NoiseField2D::new(NoiseFieldSettings {
            scale: 0.1,
            seed: 42,
        });
        let mapped = (&noise).map(|v| v * v);
        let mut group = c.benchmark_group("generation");
        group.throughput(Throughput::Elements(coords.len() as u64));
        group.bench_function(BenchmarkId::new("noise", side), |b| {
            b.iter(|| {
                for &p in &coords {
                    black_box(noise.sample(black_box(p)));
                }
            })
        });
        group.bench_function(BenchmarkId::new("mapped", side), |b| {
            b.iter(|| {
                for &p in &coords {
                    black_box(mapped.sample(black_box(p)));
                }
            })
        });
        let mut output = DenseGrid2D::new(side, side, false);
        group.bench_function(BenchmarkId::new("automata-allocate", side), |b| {
            b.iter(|| {
                try_cellular_automata_step(black_box(&dense), AutomataRule::CAVE, |v| v).unwrap()
            })
        });
        group.bench_function(BenchmarkId::new("automata-reuse", side), |b| {
            b.iter(|| {
                assert!(cellular_automata_step_into(
                    black_box(&dense),
                    &mut output,
                    AutomataRule::CAVE,
                    |v| v
                ));
                black_box(&output);
            })
        });
        group.finish();
    }
}
criterion_group!(benches, workloads);
criterion_main!(benches);
