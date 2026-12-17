use crate::{GridCoord2, GridCoord3, GridSize2, GridSize3};

pub fn row_major_index(coord: GridCoord2, size: GridSize2) -> Option<usize> {
    if coord.x < 0 || coord.y < 0 {
        return None;
    }

    let x = coord.x as usize;
    let y = coord.y as usize;

    if x >= size.width || y >= size.height {
        return None;
    }

    y.checked_mul(size.width)?.checked_add(x)
}

pub fn coord_from_row_major_index(index: usize, size: GridSize2) -> Option<GridCoord2> {
    let area = size.checked_area()?;
    if size.width == 0 || index >= area {
        return None;
    }

    Some(GridCoord2::new(
        i32::try_from(index % size.width).ok()?,
        i32::try_from(index / size.width).ok()?,
    ))
}

pub fn row_major_index_3d(coord: GridCoord3, size: GridSize3) -> Option<usize> {
    if coord.x < 0 || coord.y < 0 || coord.z < 0 {
        return None;
    }

    let x = coord.x as usize;
    let y = coord.y as usize;
    let z = coord.z as usize;

    if x >= size.width || y >= size.height || z >= size.depth {
        return None;
    }

    z.checked_mul(size.height)?
        .checked_add(y)?
        .checked_mul(size.width)?
        .checked_add(x)
}
