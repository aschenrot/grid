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

/// Failure of checked dense region generation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegionSampleError<E> {
    InvalidRegion,
    Allocation,
    Sample { coord: GridCoord2, source: E },
}

/// Generates a dense region using a fallible sampler. No partial grid is returned.
/// Sampler and classifier side effects are not rolled back.
pub fn try_generate_region_checked<T: Clone, E>(
    region: grid_math::GridRect,
    initial: T,
    mut sample: impl FnMut(GridCoord2) -> Result<f32, E>,
    mut classify: impl FnMut(GridCoord2, f32) -> T,
) -> Result<DenseGrid2D<T>, RegionSampleError<E>> {
    region.checked_max_exclusive().ok_or(RegionSampleError::InvalidRegion)?;
    if !region.size.fits_i32_coords() || region.size.checked_area().is_none() {
        return Err(RegionSampleError::InvalidRegion);
    }
    let mut grid = DenseGrid2D::try_filled(region.size, initial)
        .ok_or(RegionSampleError::Allocation)?;
    for (local, cell) in grid.iter_cells_mut() {
        let coord = region.origin + local;
        let value = sample(coord).map_err(|source| RegionSampleError::Sample { coord, source })?;
        *cell = classify(coord, value);
    }
    Ok(grid)
}
