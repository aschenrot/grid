use grid_math::{GridCoord2, GridSize2};
use grid_storage::DenseGrid2D;
use tile_topology::CellType;

pub fn test_pattern(width: usize, height: usize) -> DenseGrid2D<CellType> {
    DenseGrid2D::from_fn(GridSize2::new(width, height), |coord| {
        if is_border(coord, width, height) || (i64::from(coord.x) + i64::from(coord.y)) % 5 == 0 {
            CellType::Wall
        } else {
            CellType::Empty
        }
    })
}

fn is_border(coord: GridCoord2, width: usize, height: usize) -> bool {
    let Ok(x) = usize::try_from(coord.x) else {
        return false;
    };
    let Ok(y) = usize::try_from(coord.y) else {
        return false;
    };

    x == 0 || y == 0 || x == width.saturating_sub(1) || y == height.saturating_sub(1)
}
