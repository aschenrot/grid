use crate::ScalarField2D;
use grid_math::GridCoord2;
use grid_storage::DenseGrid2D;

/// Generates arbitrary cell values from a scalar field over a world-space region.
/// Output indices are local; the classifier receives world coordinates.
/// Returns None for invalid extents or failed dense-buffer reservation.
pub fn try_generate_region<T, F, C>(
    field: &F,
    region: grid_math::GridRect,
    mut classify: C,
) -> Option<DenseGrid2D<T>>
where
    F: ScalarField2D + ?Sized,
    C: FnMut(GridCoord2, f32) -> T,
{
    region.checked_max_exclusive()?;
    DenseGrid2D::try_from_fn(region.size, |local| {
        let world = region.origin + local;
        classify(world, field.sample(world))
    })
}

/// Failure of streaming generation. Earlier successful writes are retained.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegionWriteError<E> {
    InvalidRegion,
    Write { coord: GridCoord2, source: E },
}

/// Streams classified world samples into a caller-provided storage writer.
///
/// The writer receives world coordinates in row-major order. Invalid regions
/// are rejected before sampling or writing. A writer error stops immediately;
/// this operation is not transactional.
pub fn try_write_region<T, F, C, W, E>(
    field: &F,
    region: grid_math::GridRect,
    mut classify: C,
    mut write: W,
) -> Result<(), RegionWriteError<E>>
where
    F: ScalarField2D + ?Sized,
    C: FnMut(GridCoord2, f32) -> T,
    W: FnMut(GridCoord2, T) -> Result<(), E>,
{
    let coords = region.try_iter().ok_or(RegionWriteError::InvalidRegion)?;
    for coord in coords {
        let value = classify(coord, field.sample(coord));
        write(coord, value).map_err(|source| RegionWriteError::Write { coord, source })?;
    }
    Ok(())
}

/// Fills an existing dense buffer from a field in local coordinates.
pub fn fill_from_field<T, F, C>(grid: &mut DenseGrid2D<T>, field: &F, mut classify: C)
where
    F: ScalarField2D + ?Sized,
    C: FnMut(GridCoord2, f32) -> T,
{
    for (coord, cell) in grid.iter_cells_mut() {
        *cell = classify(coord, field.sample(coord));
    }
}
