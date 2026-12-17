# Local FastNoiseLite patch

Source: https://github.com/Auburn/FastNoiseLite/tree/v1.1.1/Rust

Original source blob: `174fe3dffbe93db5466014141f0bc527e1774a81`.
Registry lock before vendoring: 1.1.1, checksum `3e5f3c3cc9081e5d0e18bcd50e80cd33cba47fc22f88a9da9c33ecd1c87ea5c0`.

Only `gen_fractal_fbm_2d` changes: `seed += 1;` becomes `seed = seed.wrapping_add(1);`. Other algorithms are not hardened. The grid wrapper checks lattice domains before calling the dependency. Original MIT notices retained. Remove the local path dependency when a compatible upstream fix is available and verify bitwise output compatibility before upgrading.
