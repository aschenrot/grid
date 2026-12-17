use crate::{GridCoord2, GridCoord3};

impl From<glam::IVec2> for GridCoord2 {
    fn from(value: glam::IVec2) -> Self {
        Self::new(value.x, value.y)
    }
}

impl From<GridCoord2> for glam::IVec2 {
    fn from(value: GridCoord2) -> Self {
        Self::new(value.x, value.y)
    }
}

impl From<glam::IVec3> for GridCoord3 {
    fn from(value: glam::IVec3) -> Self {
        Self::new(value.x, value.y, value.z)
    }
}

impl From<GridCoord3> for glam::IVec3 {
    fn from(value: GridCoord3) -> Self {
        Self::new(value.x, value.y, value.z)
    }
}
