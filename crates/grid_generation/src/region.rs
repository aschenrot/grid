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
    region
        .checked_max_exclusive()
        .ok_or(RegionSampleError::InvalidRegion)?;
    if !region.size.fits_i32_coords() || region.size.checked_area().is_none() {
        return Err(RegionSampleError::InvalidRegion);
    }
    let mut grid =
        DenseGrid2D::try_filled(region.size, initial).ok_or(RegionSampleError::Allocation)?;
    for (local, cell) in grid.iter_cells_mut() {
        let coord = region.origin + local;
        let value = sample(coord).map_err(|source| RegionSampleError::Sample { coord, source })?;
        *cell = classify(coord, value);
    }
    Ok(grid)
}

/// Checked streaming failures; successful earlier writes are retained.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckedRegionWriteError<S, W> {
    InvalidRegion,
    Sample { coord: GridCoord2, source: S },
    Write { coord: GridCoord2, source: W },
}

/// Streams fallible samples without allocating a dense buffer.
/// Stops at the first sampling or writing error; callback effects are not rolled back.
pub fn try_write_region_checked<T, S, W>(
    region: grid_math::GridRect,
    mut sample: impl FnMut(GridCoord2) -> Result<f32, S>,
    mut classify: impl FnMut(GridCoord2, f32) -> T,
    mut write: impl FnMut(GridCoord2, T) -> Result<(), W>,
) -> Result<(), CheckedRegionWriteError<S, W>> {
    for coord in region
        .try_iter()
        .ok_or(CheckedRegionWriteError::InvalidRegion)?
    {
        let value =
            sample(coord).map_err(|source| CheckedRegionWriteError::Sample { coord, source })?;
        write(coord, classify(coord, value))
            .map_err(|source| CheckedRegionWriteError::Write { coord, source })?;
    }
    Ok(())
}

impl<E: std::fmt::Display> std::fmt::Display for RegionWriteError<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidRegion => write!(f, "invalid region"),
            Self::Write { coord, source } => write!(f, "write at {coord:?}: {source}"),
        }
    }
}
impl<E: std::error::Error + 'static> std::error::Error for RegionWriteError<E> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Write { source, .. } => Some(source),
            _ => None,
        }
    }
}
impl<E: std::fmt::Display> std::fmt::Display for RegionSampleError<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidRegion => write!(f, "invalid region"),
            Self::Allocation => write!(f, "dense region allocation failed"),
            Self::Sample { coord, source } => write!(f, "sample at {coord:?}: {source}"),
        }
    }
}
impl<E: std::error::Error + 'static> std::error::Error for RegionSampleError<E> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Sample { source, .. } => Some(source),
            _ => None,
        }
    }
}
impl<S: std::fmt::Display, W: std::fmt::Display> std::fmt::Display
    for CheckedRegionWriteError<S, W>
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidRegion => write!(f, "invalid region"),
            Self::Sample { coord, source } => write!(f, "sample at {coord:?}: {source}"),
            Self::Write { coord, source } => write!(f, "write at {coord:?}: {source}"),
        }
    }
}
impl<S: std::error::Error + 'static, W: std::error::Error + 'static> std::error::Error
    for CheckedRegionWriteError<S, W>
{
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Sample { source, .. } => Some(source),
            Self::Write { source, .. } => Some(source),
            Self::InvalidRegion => None,
        }
    }
}

#[cfg(test)]
mod checked_stream_tests {
    use super::*;
    use grid_math::{GridRect, GridSize2};
    #[test]
    fn sample_failure_stops_before_write() {
        let region = GridRect::from_size(GridSize2::new(4, 1));
        let mut written = Vec::new();
        let result = try_write_region_checked(
            region,
            |p| if p.x == 2 { Err("sample") } else { Ok(1.0) },
            |_, v| v,
            |p, _| {
                written.push(p);
                Ok::<_, ()>(())
            },
        );
        assert_eq!(
            result,
            Err(CheckedRegionWriteError::Sample {
                coord: GridCoord2::new(2, 0),
                source: "sample"
            })
        );
        assert_eq!(written, [GridCoord2::ZERO, GridCoord2::new(1, 0)]);
    }
    #[test]
    fn writer_failure_stops_sampling() {
        let region = GridRect::from_size(GridSize2::new(4, 1));
        let mut sampled = Vec::new();
        let result = try_write_region_checked(
            region,
            |p| {
                sampled.push(p);
                Ok::<_, ()>(1.0)
            },
            |_, v| v,
            |p, _| if p.x == 1 { Err("write") } else { Ok(()) },
        );
        assert_eq!(
            result,
            Err(CheckedRegionWriteError::Write {
                coord: GridCoord2::new(1, 0),
                source: "write"
            })
        );
        assert_eq!(sampled, [GridCoord2::ZERO, GridCoord2::new(1, 0)]);
    }
}
