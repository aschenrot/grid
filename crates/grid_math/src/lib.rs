use core::ops::{Add, AddAssign, Sub, SubAssign};

#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GridCoord2 {
    pub x: i32,
    pub y: i32,
}

impl GridCoord2 {
    pub const ZERO: Self = Self::new(0, 0);

    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }

    /// Returns None when any component would overflow.
    pub const fn checked_offset(self, dx: i32, dy: i32) -> Option<Self> {
        let Some(x) = self.x.checked_add(dx) else {
            return None;
        };
        let Some(y) = self.y.checked_add(dy) else {
            return None;
        };
        Some(Self::new(x, y))
    }

    /// Panics on coordinate overflow in every build profile.
    pub const fn offset(self, dx: i32, dy: i32) -> Self {
        self.checked_offset(dx, dy)
            .expect("grid coordinate overflow")
    }
}

impl GridCoord2 {
    pub const fn checked_add(self, rhs: Self) -> Option<Self> {
        self.checked_offset(rhs.x, rhs.y)
    }

    pub const fn checked_sub(self, rhs: Self) -> Option<Self> {
        let Some(x) = self.x.checked_sub(rhs.x) else {
            return None;
        };
        let Some(y) = self.y.checked_sub(rhs.y) else {
            return None;
        };
        Some(Self::new(x, y))
    }
}

impl Add for GridCoord2 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        self.offset(rhs.x, rhs.y)
    }
}

impl AddAssign for GridCoord2 {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl Sub for GridCoord2 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        self.checked_sub(rhs).expect("grid coordinate overflow")
    }
}

impl SubAssign for GridCoord2 {
    fn sub_assign(&mut self, rhs: Self) {
        *self = *self - rhs;
    }
}

#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct GridCoord3 {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl GridCoord3 {
    pub const ZERO: Self = Self::new(0, 0, 0);

    pub const fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }

    /// Returns None when any component would overflow.
    pub const fn checked_offset(self, dx: i32, dy: i32, dz: i32) -> Option<Self> {
        let Some(x) = self.x.checked_add(dx) else {
            return None;
        };
        let Some(y) = self.y.checked_add(dy) else {
            return None;
        };
        let Some(z) = self.z.checked_add(dz) else {
            return None;
        };
        Some(Self::new(x, y, z))
    }

    /// Panics on coordinate overflow in every build profile.
    pub const fn offset(self, dx: i32, dy: i32, dz: i32) -> Self {
        self.checked_offset(dx, dy, dz)
            .expect("grid coordinate overflow")
    }
}

#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct GridSize2 {
    pub width: usize,
    pub height: usize,
}

impl GridSize2 {
    pub const ZERO: Self = Self::new(0, 0);

    pub const fn new(width: usize, height: usize) -> Self {
        Self { width, height }
    }

    pub const fn checked_area(self) -> Option<usize> {
        self.width.checked_mul(self.height)
    }

    pub fn area(self) -> usize {
        self.checked_area().expect("grid area overflows usize")
    }

    pub fn fits_i32_coords(self) -> bool {
        i32::try_from(self.width).is_ok() && i32::try_from(self.height).is_ok()
    }

    pub const fn is_empty(self) -> bool {
        self.width == 0 || self.height == 0
    }

    pub fn contains(self, coord: GridCoord2) -> bool {
        coord.x >= 0
            && coord.y >= 0
            && (coord.x as usize) < self.width
            && (coord.y as usize) < self.height
    }
}

#[derive(Debug, Copy, Clone, Default, PartialEq, Eq, Hash)]
pub struct GridSize3 {
    pub width: usize,
    pub height: usize,
    pub depth: usize,
}

impl GridSize3 {
    pub const ZERO: Self = Self::new(0, 0, 0);

    pub const fn new(width: usize, height: usize, depth: usize) -> Self {
        Self {
            width,
            height,
            depth,
        }
    }

    pub const fn checked_volume(self) -> Option<usize> {
        if self.is_empty() {
            return Some(0);
        }
        match self.width.checked_mul(self.height) {
            Some(area) => area.checked_mul(self.depth),
            None => None,
        }
    }

    pub fn volume(self) -> usize {
        self.checked_volume().expect("grid volume overflows usize")
    }

    pub fn fits_i32_coords(self) -> bool {
        i32::try_from(self.width).is_ok()
            && i32::try_from(self.height).is_ok()
            && i32::try_from(self.depth).is_ok()
    }

    pub const fn is_empty(self) -> bool {
        self.width == 0 || self.height == 0 || self.depth == 0
    }

    pub fn contains(self, coord: GridCoord3) -> bool {
        coord.x >= 0
            && coord.y >= 0
            && coord.z >= 0
            && (coord.x as usize) < self.width
            && (coord.y as usize) < self.height
            && (coord.z as usize) < self.depth
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct GridRect {
    pub origin: GridCoord2,
    pub size: GridSize2,
}

impl GridRect {
    pub const fn new(origin: GridCoord2, size: GridSize2) -> Self {
        Self { origin, size }
    }

    pub const fn from_size(size: GridSize2) -> Self {
        Self::new(GridCoord2::ZERO, size)
    }

    pub fn contains(self, coord: GridCoord2) -> bool {
        if coord.x < self.origin.x || coord.y < self.origin.y {
            return false;
        }

        let x = i64::from(coord.x) - i64::from(self.origin.x);
        let y = i64::from(coord.y) - i64::from(self.origin.y);
        usize::try_from(x).is_ok_and(|x| x < self.size.width)
            && usize::try_from(y).is_ok_and(|y| y < self.size.height)
    }

    pub fn checked_max_exclusive(self) -> Option<GridCoord2> {
        Some(GridCoord2::new(
            self.origin
                .x
                .checked_add(i32::try_from(self.size.width).ok()?)?,
            self.origin
                .y
                .checked_add(i32::try_from(self.size.height).ok()?)?,
        ))
    }

    pub fn try_new(origin: GridCoord2, size: GridSize2) -> Option<Self> {
        let rect = Self::new(origin, size);
        rect.checked_max_exclusive()?;
        Some(rect)
    }

    pub fn max_exclusive(self) -> GridCoord2 {
        self.checked_max_exclusive()
            .expect("grid rect extent exceeds coordinate range")
    }

    pub fn try_iter(self) -> Option<GridRectIter> {
        Some(GridRectIter {
            rect: self,
            max: self.checked_max_exclusive()?,
            next: self.origin,
            done: self.size.is_empty(),
        })
    }

    pub fn iter(self) -> GridRectIter {
        self.try_iter()
            .expect("grid rect extent exceeds coordinate range")
    }
}

#[derive(Debug, Clone)]
pub struct GridRectIter {
    rect: GridRect,
    max: GridCoord2,
    next: GridCoord2,
    done: bool,
}

impl Iterator for GridRectIter {
    type Item = GridCoord2;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }

        let current = self.next;
        let max = self.max;
        self.next.x += 1;

        if self.next.x >= max.x {
            self.next.x = self.rect.origin.x;
            self.next.y += 1;
        }

        if self.next.y >= max.y {
            self.done = true;
        }

        Some(current)
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct GridBox {
    pub origin: GridCoord3,
    pub size: GridSize3,
}

impl GridBox {
    pub const fn new(origin: GridCoord3, size: GridSize3) -> Self {
        Self { origin, size }
    }

    pub const fn from_size(size: GridSize3) -> Self {
        Self::new(GridCoord3::ZERO, size)
    }

    pub fn checked_max_exclusive(self) -> Option<GridCoord3> {
        self.origin.checked_offset(
            i32::try_from(self.size.width).ok()?,
            i32::try_from(self.size.height).ok()?,
            i32::try_from(self.size.depth).ok()?,
        )
    }

    pub fn try_new(origin: GridCoord3, size: GridSize3) -> Option<Self> {
        let bounds = Self::new(origin, size);
        bounds.checked_max_exclusive()?;
        Some(bounds)
    }

    pub fn contains(self, coord: GridCoord3) -> bool {
        let within = |value: i32, origin: i32, extent: usize| {
            usize::try_from(i64::from(value) - i64::from(origin))
                .is_ok_and(|offset| offset < extent)
        };
        within(coord.x, self.origin.x, self.size.width)
            && within(coord.y, self.origin.y, self.size.height)
            && within(coord.z, self.origin.z, self.size.depth)
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum GridAxis {
    X,
    Y,
    Z,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum GridDirection2 {
    North,
    East,
    South,
    West,
}

impl GridDirection2 {
    pub const ALL: [Self; 4] = [Self::North, Self::East, Self::South, Self::West];

    pub const fn offset(self) -> GridCoord2 {
        match self {
            Self::North => GridCoord2::new(0, -1),
            Self::East => GridCoord2::new(1, 0),
            Self::South => GridCoord2::new(0, 1),
            Self::West => GridCoord2::new(-1, 0),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum GridDirection3 {
    North,
    East,
    South,
    West,
    Up,
    Down,
}

impl GridDirection3 {
    pub const ALL: [Self; 6] = [
        Self::North,
        Self::East,
        Self::South,
        Self::West,
        Self::Up,
        Self::Down,
    ];

    pub const fn offset(self) -> GridCoord3 {
        match self {
            Self::North => GridCoord3::new(0, -1, 0),
            Self::East => GridCoord3::new(1, 0, 0),
            Self::South => GridCoord3::new(0, 1, 0),
            Self::West => GridCoord3::new(-1, 0, 0),
            Self::Up => GridCoord3::new(0, 0, 1),
            Self::Down => GridCoord3::new(0, 0, -1),
        }
    }
}

pub const ORTHOGONAL_NEIGHBORS_2D: [GridCoord2; 4] = [
    GridCoord2::new(0, -1),
    GridCoord2::new(1, 0),
    GridCoord2::new(0, 1),
    GridCoord2::new(-1, 0),
];

pub const DIAGONAL_NEIGHBORS_2D: [GridCoord2; 4] = [
    GridCoord2::new(-1, -1),
    GridCoord2::new(1, -1),
    GridCoord2::new(-1, 1),
    GridCoord2::new(1, 1),
];

pub const ALL_NEIGHBORS_2D: [GridCoord2; 8] = [
    GridCoord2::new(-1, -1),
    GridCoord2::new(0, -1),
    GridCoord2::new(1, -1),
    GridCoord2::new(-1, 0),
    GridCoord2::new(1, 0),
    GridCoord2::new(-1, 1),
    GridCoord2::new(0, 1),
    GridCoord2::new(1, 1),
];

pub const DUAL_GRID_CORNER_OFFSETS: [GridCoord2; 4] = [
    GridCoord2::new(-1, -1),
    GridCoord2::new(0, -1),
    GridCoord2::new(-1, 0),
    GridCoord2::new(0, 0),
];

pub const AFFECTED_CORNER_OFFSETS: [GridCoord2; 4] = [
    GridCoord2::new(0, 0),
    GridCoord2::new(1, 0),
    GridCoord2::new(0, 1),
    GridCoord2::new(1, 1),
];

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

pub fn logic_cells_for_corner(corner: GridCoord2) -> [GridCoord2; 4] {
    DUAL_GRID_CORNER_OFFSETS.map(|offset| corner + offset)
}

pub fn affected_corners_for_logic_cell(cell: GridCoord2) -> [GridCoord2; 4] {
    AFFECTED_CORNER_OFFSETS.map(|offset| cell + offset)
}

#[cfg(feature = "glam")]
impl From<glam::IVec2> for GridCoord2 {
    fn from(value: glam::IVec2) -> Self {
        Self::new(value.x, value.y)
    }
}

#[cfg(feature = "glam")]
impl From<GridCoord2> for glam::IVec2 {
    fn from(value: GridCoord2) -> Self {
        Self::new(value.x, value.y)
    }
}

#[cfg(feature = "glam")]
impl From<glam::IVec3> for GridCoord3 {
    fn from(value: glam::IVec3) -> Self {
        Self::new(value.x, value.y, value.z)
    }
}

#[cfg(feature = "glam")]
impl From<GridCoord3> for glam::IVec3 {
    fn from(value: GridCoord3) -> Self {
        Self::new(value.x, value.y, value.z)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exhaustive_index_round_trips() {
        for w in 0..=16 {
            for h in 0..=16 {
                let size = GridSize2::new(w, h);
                for (index, coord) in GridRect::from_size(size).iter().enumerate() {
                    assert!(size.contains(coord));
                    assert_eq!(row_major_index(coord, size), Some(index));
                    assert_eq!(coord_from_row_major_index(index, size), Some(coord));
                }
                assert_eq!(coord_from_row_major_index(size.area(), size), None);
                for x in -2..=18 {
                    for y in -2..=18 {
                        let coord = GridCoord2::new(x, y);
                        assert_eq!(size.contains(coord), row_major_index(coord, size).is_some());
                    }
                }
            }
        }
    }

    #[test]
    fn checked_coordinate_arithmetic_rejects_overflow() {
        let max = GridCoord2::new(i32::MAX, 0);
        let min = GridCoord2::new(i32::MIN, 0);
        assert_eq!(max.checked_offset(1, 0), None);
        assert_eq!(min.checked_sub(GridCoord2::new(1, 0)), None);
        assert_eq!(min.checked_sub(min), Some(GridCoord2::ZERO));
        assert_eq!(
            GridCoord3::new(0, 0, i32::MAX).checked_offset(0, 0, 1),
            None
        );
    }

    #[test]
    #[should_panic(expected = "grid coordinate overflow")]
    fn coordinate_operator_rejects_overflow_in_all_profiles() {
        let _ = GridCoord2::new(i32::MAX, 0) + GridCoord2::new(1, 0);
    }

    #[test]
    fn indexing_rejects_arithmetic_overflow() {
        assert_eq!(
            row_major_index(GridCoord2::new(1, 1), GridSize2::new(usize::MAX, 2)),
            None
        );
        assert_eq!(
            row_major_index_3d(GridCoord3::new(1, 0, 1), GridSize3::new(usize::MAX, 1, 2)),
            None
        );
    }

    #[test]
    fn rect_contains_handles_extreme_coordinates() {
        let rect = GridRect::new(GridCoord2::new(i32::MIN, 0), GridSize2::new(2, 1));
        assert!(!rect.contains(GridCoord2::new(i32::MAX, 0)));
    }

    #[test]
    fn row_major_index_rejects_negative_and_out_of_range_coords() {
        let size = GridSize2::new(3, 2);

        assert_eq!(row_major_index(GridCoord2::new(-1, 0), size), None);
        assert_eq!(row_major_index(GridCoord2::new(0, -1), size), None);
        assert_eq!(row_major_index(GridCoord2::new(3, 0), size), None);
        assert_eq!(row_major_index(GridCoord2::new(0, 2), size), None);
    }

    #[test]
    fn row_major_index_maps_valid_coords() {
        let size = GridSize2::new(3, 2);

        assert_eq!(row_major_index(GridCoord2::new(0, 0), size), Some(0));
        assert_eq!(row_major_index(GridCoord2::new(2, 0), size), Some(2));
        assert_eq!(row_major_index(GridCoord2::new(0, 1), size), Some(3));
        assert_eq!(row_major_index(GridCoord2::new(2, 1), size), Some(5));
        assert_eq!(
            coord_from_row_major_index(5, size),
            Some(GridCoord2::new(2, 1))
        );
    }

    #[test]
    fn checked_box_rejects_invalid_extent() {
        let size = GridSize3::new(1, 1, 1);
        assert_eq!(
            GridBox::try_new(GridCoord3::new(0, 0, i32::MAX), size),
            None
        );
        let origin = GridCoord3::new(i32::MIN, 0, 0);
        let bounds = GridBox::try_new(origin, size).unwrap();
        assert!(bounds.contains(origin));
        assert!(!bounds.contains(GridCoord3::new(i32::MAX, 0, 0)));
    }

    #[test]
    fn checked_rect_rejects_invalid_extent() {
        let origin = GridCoord2::new(i32::MAX, 0);
        let size = GridSize2::new(1, 1);
        assert_eq!(GridRect::try_new(origin, size), None);
        assert!(GridRect::new(origin, size).try_iter().is_none());
        let valid = GridRect::try_new(GridCoord2::new(i32::MAX - 1, 0), size).unwrap();
        assert_eq!(valid.iter().count(), 1);
    }

    #[test]
    fn grid_rect_iterates_exclusive_bounds() {
        let rect = GridRect::new(GridCoord2::new(1, 2), GridSize2::new(2, 2));
        let coords: Vec<_> = rect.iter().collect();

        assert_eq!(
            coords,
            vec![
                GridCoord2::new(1, 2),
                GridCoord2::new(2, 2),
                GridCoord2::new(1, 3),
                GridCoord2::new(2, 3),
            ]
        );
    }

    #[test]
    fn corner_and_dirty_helpers_preserve_contract() {
        let corner = GridCoord2::new(4, 7);

        assert_eq!(
            logic_cells_for_corner(corner),
            [
                GridCoord2::new(3, 6),
                GridCoord2::new(4, 6),
                GridCoord2::new(3, 7),
                GridCoord2::new(4, 7),
            ]
        );

        assert_eq!(
            affected_corners_for_logic_cell(GridCoord2::new(4, 7)),
            [
                GridCoord2::new(4, 7),
                GridCoord2::new(5, 7),
                GridCoord2::new(4, 8),
                GridCoord2::new(5, 8),
            ]
        );
    }

    #[test]
    fn row_major_index_3d_maps_depth_after_rows() {
        let size = GridSize3::new(3, 2, 2);

        assert_eq!(row_major_index_3d(GridCoord3::new(0, 0, 0), size), Some(0));
        assert_eq!(row_major_index_3d(GridCoord3::new(2, 1, 0), size), Some(5));
        assert_eq!(row_major_index_3d(GridCoord3::new(0, 0, 1), size), Some(6));
        assert_eq!(row_major_index_3d(GridCoord3::new(-1, 0, 0), size), None);
    }

    #[test]
    fn checked_size_helpers_reject_overflowing_dimensions() {
        assert_eq!(GridSize2::new(usize::MAX, 2).checked_area(), None);
        assert_eq!(GridSize3::new(usize::MAX, 2, 2).checked_volume(), None);
        let too_wide = usize::try_from(i32::MAX).unwrap() + 1;
        assert!(!GridSize2::new(too_wide, 1).fits_i32_coords());
    }
}

#[cfg(test)]
mod size_invariant_tests {
    use super::*;
    #[test]
    fn containment_does_not_depend_on_index_capacity() {
        let size = GridSize2::new(usize::MAX, 3);
        let coord = GridCoord2::new(1, 2);
        assert!(size.contains(coord));
        assert_eq!(row_major_index(coord, size), None);
        let size = GridSize3::new(usize::MAX, 3, 3);
        let coord = GridCoord3::new(1, 2, 2);
        assert!(size.contains(coord));
        assert_eq!(row_major_index_3d(coord, size), None);
        assert_eq!(GridSize3::new(usize::MAX, 2, 0).checked_volume(), Some(0));
    }
}
