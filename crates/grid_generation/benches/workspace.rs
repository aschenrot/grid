use std::{hint::black_box, time::Instant};

use grid_generation::{
    AutomataRule, NoiseField2D, NoiseFieldSettings, ScalarField2D, ScalarFieldExt,
    cellular_automata_step_into, try_cellular_automata_step,
};
use grid_math::{GridCoord2, GridSize2, row_major_index};
use grid_storage::{ChunkedGrid2D, DenseGrid2D, SparseGrid2D};
use tile_topology::{DualGridResolver, LogicCellCoord};

const SIDE: usize = 128;
const SAMPLES: usize = 9;

fn measure(name: &str, iterations: usize, units: usize, mut work: impl FnMut()) {
    for _ in 0..iterations {
        work();
    }
    let mut samples = [0.0; SAMPLES];
    for sample in &mut samples {
        let start = Instant::now();
        for _ in 0..iterations {
            work();
        }
        *sample = start.elapsed().as_secs_f64() * 1e9 / (iterations * units) as f64;
    }
    samples.sort_by(f64::total_cmp);
    println!(
        "{name:32} {:12.2} {:12.2} {:12.2}",
        samples[0],
        samples[SAMPLES / 2],
        samples[SAMPLES - 1]
    );
}

fn main() {
    // Cargo may execute harness-free targets during --all-targets tests.
    if !std::env::args().any(|arg| arg == "--measure") {
        return;
    }
    let size = GridSize2::new(SIDE, SIDE);
    let coords: Vec<_> = (0..SIDE as i32)
        .flat_map(|y| (0..SIDE as i32).map(move |x| GridCoord2::new(x, y)))
        .collect();
    let n = coords.len();
    let dense = DenseGrid2D::from_fn(size, |c| (c.x + c.y) % 3 == 0);
    let mut sparse = SparseGrid2D::new();
    let mut chunks = ChunkedGrid2D::new(GridSize2::new(16, 16));
    for (coord, value) in dense.iter_cells() {
        sparse.set(coord, *value);
        assert!(chunks.set(coord, *value, false).is_some());
    }
    let resolver = DualGridResolver::default();
    let noise = NoiseField2D::new(NoiseFieldSettings {
        scale: 0.1,
        seed: 42,
    });
    let composed = (&noise).map(|v| v * v);
    let mut output = DenseGrid2D::new(SIDE, SIDE, false);
    println!(
        "Grid {SIDE}x{SIDE}; {SAMPLES} samples; nanoseconds per cell/query or step as labeled"
    );
    println!(
        "{:32} {:>12} {:>12} {:>12}",
        "workload", "min", "median", "max"
    );
    measure("math/index per query", 64, n, || {
        for &c in &coords {
            black_box(row_major_index(black_box(c), black_box(size)));
        }
    });
    measure("storage/dense per query", 64, n, || {
        for &c in &coords {
            black_box(dense.get(black_box(c)));
        }
    });
    measure("storage/sparse per query", 16, n, || {
        for &c in &coords {
            black_box(sparse.get(black_box(c)));
        }
    });
    measure("storage/chunked per query", 16, n, || {
        for &c in &coords {
            black_box(chunks.get(black_box(c)));
        }
    });
    measure("storage/decompose per query", 64, n, || {
        for &c in &coords {
            black_box((
                chunks.chunk_coord_for(black_box(c)),
                chunks.local_coord_for(black_box(c)),
            ));
        }
    });
    measure("topology/full per rebuild", 16, 1, || {
        black_box(resolver.form_visual_tiles(black_box(&dense)));
    });
    measure("topology/dirty per edit", 16, n, || {
        for &c in &coords {
            black_box(
                resolver.resolve_logic_cell(black_box(&dense), LogicCellCoord::new(black_box(c))),
            );
        }
    });
    measure("generation/noise per sample", 8, n, || {
        for &c in &coords {
            black_box(noise.sample(black_box(c)));
        }
    });
    measure("generation/map per sample", 8, n, || {
        for &c in &coords {
            black_box(composed.sample(black_box(c)));
        }
    });
    measure("automata/allocate per step", 16, 1, || {
        black_box(
            try_cellular_automata_step(black_box(&dense), AutomataRule::CAVE, |v| v).unwrap(),
        );
    });
    measure("automata/reuse per step", 16, 1, || {
        assert!(cellular_automata_step_into(
            black_box(&dense),
            &mut output,
            AutomataRule::CAVE,
            |v| v
        ));
        black_box(&output);
    });
}
