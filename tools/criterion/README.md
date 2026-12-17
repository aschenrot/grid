# Local statistical benchmarks

Criterion 0.8.2 is activated as a dev dependency and locked. Run from the
workspace root. No CI or automatic timing checks.

| Command | Cases | Warm-up / measurement per case | Samples |
| --- | ---: | --- | ---: |
| cargo xtask bench | 11 | lightweight harness | 9 batches |
| cargo xtask bench fast | 12 | 0.2s / 0.5s | 10 |
| cargo xtask bench standard | 75 | 1s / 2s | 30 |
| cargo xtask bench full | 75 | 3s / 5s | 100 |
| cargo xtask bench baseline | 75 | 3s / 5s | 100 |
| cargo xtask bench compare | 75 | 3s / 5s | 100 |

Fast selects 128x128, sequential reads, 16x16 chunks and 16 dirty cells.
Standard and full retain the complete matrix, including transactional noise fill
and checked region allocation. Append a Criterion regex to
fast, standard or full; e.g. cargo xtask bench fast topology.
The filter command is an alias for fast with a required regex.
The criterion command is an alias for full.

Reports use absolute workspace paths under target/grid-statistical:
fast, standard, full and reference. Baseline and compare share only the
reference directory. Reference creation requires an empty directory and
reserves a pending marker; success renames it to a completion marker.
Old 69-case references lack the six new cases; do not treat them as complete
75-case references. Archive the reference directory before intentionally replacing a reference
or recovering from an interrupted run. Never run benchmarks concurrently.

Run cargo xtask bench export to create timestamped ZIP archives under
target/benchmark-exports. This uses the local tar executable with ZIP
support (Windows bsdtar). It includes existing target/criterion,
target/grid-statistical and crates/grid_generation/target/grid-statistical
directories when present. No existing measurements are moved or deleted.
Export after benchmarks finish. Filtered runs retain earlier results within
their own profile; an index is not proof of the most recent run's coverage.

Record CPU, OS, compiler, commit and flags separately. Compare on the same
machine with identical settings. The markers do not verify hardware or
workload compatibility after future source changes. Timing budgets exclude
compilation, analysis and reporting. Fast is exploratory, not a release gate.

## Initial local performance findings

Reported measurements from the Windows Rust 1.100.0 full and fast runs:
69 versus 10 cases, 100 versus 10 samples per case, and accumulated
sampling time 372.88 versus 5.14 seconds (excluding warm-up and analysis).
At 128x128 the reported full medians were 14.47 us dense lookup,
243.40 us chunked lookup (16), 903.65 us sparse lookup, 252.76 us full
topology and 1.75 us for 16 dirty cells. Automata allocation and reuse
were 196.43 and 170.60 us respectively. These are historical local
observations, not portable performance requirements. Sparse lookup used
fully populated storage; realistic occupancy and scattered edits require
additional workloads. Fast measurements are exploratory.
