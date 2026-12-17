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
