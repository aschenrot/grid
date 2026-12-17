use crate::{GridCoord2, GridCoord3};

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
