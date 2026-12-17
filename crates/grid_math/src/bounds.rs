use crate::{GridCoord2, GridCoord3, GridSize2, GridSize3};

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
            checked_end(self.origin.x, self.size.width)?,
            checked_end(self.origin.y, self.size.height)?,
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
        Some(GridCoord3::new(
            checked_end(self.origin.x, self.size.width)?,
            checked_end(self.origin.y, self.size.height)?,
            checked_end(self.origin.z, self.size.depth)?,
        ))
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

fn checked_end(origin: i32, extent: usize) -> Option<i32> {
    let extent = i64::try_from(extent).ok()?;
    i32::try_from(i64::from(origin).checked_add(extent)?).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wide_world_bounds_are_representable() {
        let width = u32::MAX as usize;
        let rect =
            GridRect::try_new(GridCoord2::new(i32::MIN, 0), GridSize2::new(width, 1)).unwrap();
        assert_eq!(rect.max_exclusive(), GridCoord2::new(i32::MAX, 1));
        assert_eq!(rect.iter().next(), Some(rect.origin));
        assert!(rect.contains(GridCoord2::new(i32::MAX - 1, 0)));
        assert!(!rect.contains(GridCoord2::new(i32::MAX, 0)));
        let bounds =
            GridBox::try_new(GridCoord3::new(i32::MIN, 0, 0), GridSize3::new(width, 1, 1)).unwrap();
        assert_eq!(
            bounds.checked_max_exclusive(),
            Some(GridCoord3::new(i32::MAX, 1, 1))
        );
    }
}
