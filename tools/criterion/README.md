# Local statistical benchmarks

Criterion 0.8.2 is activated as a dev dependency and locked. Run from the
workspace root. No CI or automatic timing checks.

| Command | Cases | Warm-up / measurement per case | Samples |
| --- | ---: | --- | ---: |
| cargo xtask bench | 11 | lightweight harness | 9 batches |
| cargo xtask bench fast | 10 | 0.2s / 0.5s | 10 |
| cargo xtask bench standard | 69 | 1s / 2s | 30 |
| cargo xtask bench full | 69 | 3s / 5s | 100 |
| cargo xtask bench baseline | 69 | 3s / 5s | 100 |
| cargo xtask bench compare | 69 | 3s / 5s | 100 |

Fast selects 128x128, sequential reads, 16x16 chunks and 16 dirty cells.
Standard and full retain the complete matrix. Append a Criterion regex to
fast, standard or full; e.g. cargo xtask bench fast topology.
The filter command is an alias for fast with a required regex.
The criterion command is an alias for full.

Reports are under target/grid-statistical (CRITERION_HOME). Exploratory
runs use the exploratory baseline; reference-v1 is reserved for baseline
and compare. Baseline creation reserves a pending marker and publishes a
completion marker only on success. A completed reference cannot be replaced
through xtask. If interrupted, archive the entire directory before retrying.
To intentionally replace a reference, archive the entire directory first.
Do not run benchmark commands concurrently or modify their output directories
during execution. Old target/criterion references are not migrated.

Record CPU, OS, compiler, commit and flags separately. Compare on the same
machine with identical settings. The markers do not verify hardware or
workload compatibility after future source changes. Timing budgets exclude
compilation, analysis and reporting. Fast is exploratory, not a release gate.
