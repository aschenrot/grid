# Criterion activation

The staged workload is deliberately outside Cargo target discovery until the
developer resolves the new dependency with Cargo. From the repository root,
on fix/grid-core-hardening, with a clean working tree:

```powershell
cargo add --dev --package grid_generation criterion@=0.8.2 --features html_reports
if ($LASTEXITCODE -ne 0) { throw "Dependency resolution failed" }
Copy-Item tools/criterion/workspace.rs crates/grid_generation/benches/statistical.rs
Add-Content crates/grid_generation/Cargo.toml "`n[[bench]]`nname = 'statistical'`nharness = false"
cargo xtask check
if ($LASTEXITCODE -ne 0) { throw "Validation failed" }
git add Cargo.lock crates/grid_generation/Cargo.toml crates/grid_generation/benches/statistical.rs xtask/src/main.rs
git commit -m "Activate locked Criterion benchmark suite"
git push
```

After activation, remove the staged source in a follow-up commit to avoid
maintaining duplicate benchmark implementations.

Commands:
- cargo xtask bench / cargo xtask bench quick: existing lightweight suite.
- cargo xtask bench criterion: statistical suite.
- cargo xtask bench baseline: save or replace the named reference baseline.
- cargo xtask bench compare: compare with the saved reference without replacing it.

Run on the same machine and toolchain with consistent build flags. Criterion
reports are local under target/criterion by default. No CI or automatic
benchmarking during sync. The workload covers sequential and deterministic
permuted hits, grid sizes 32/128/512, chunk sizes 8/16/32/64, dirty batches
1/16/256/1024, noise and automata. It does not yet cover misses, writes,
variable occupancy or negative coordinates.
