use crate::layout::{EdgeInsets, Vec2};

use super::Size;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub origin: Vec2,
    pub size: Size,
}

impl Bounds {
    pub fn new(origin: Vec2, size: Size) -> Self {
        Bounds { origin, size }
    }

    pub fn shrink_by(self, insets: EdgeInsets) -> Bounds {
        Bounds {
            origin: Vec2::new(self.origin.x + insets.left, self.origin.y + insets.top),
            size: self.size.shrink(insets),
        }
    }
}
