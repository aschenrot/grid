# Core hardening migration

This guide applies to the PR #12 candidate, not a published release.

| Area | Migration |
| --- | --- |
| Chunk mutation | Replace assumptions of &mut DenseGrid2D with ChunkMut; mutate cells without replacing dimensions. |
| Coordinates | Use checked arithmetic for external inputs; infallible operators panic on overflow. |
| Bounds | Use try_rect, checked_max_exclusive and try_iter; wide world extents do not imply dense allocation support. |
| Rotations | Use try_new for arbitrary input; invalid non-quarter-turn rotations are rejected. |
| Topology | Use GridSample2D for world providers; GridRead has a blanket implementation. Do not implement both conflicting traits. |
| Custom rules | Resolver owns corner and mask; return custom kind and rotation only. |
| Noise | Scale must be finite and positive; threshold finite. Use try_sample and try_fill_with_noise for fallible inputs. |
| Error matches | NoiseConfigError has new InvalidRegion, Allocation and Sample variants; update exhaustive matches. |
| Dense noise fill | Transactional replacement requires additional memory; streaming is nontransactional. |
| Imports | Use crate-root public exports; private module paths are not supported. |
| Features | Prelude glam forwards math glam; generation remains separate. |

Pin a reviewed Git revision and compile downstream consumers locally. The
vendored FastNoiseLite patch preserves the existing 2D FBm algorithm but
historical bitwise fixtures and cross-platform equivalence are not certified.
Generation cannot be published with the current dependency distribution.
Root license texts and ownership review remain release gates. No CI or
automatic publication is configured.
