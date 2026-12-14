//! Core layout primitives: sizes, constraints, bounds, and alignment.

use speedy2d::dimen::Vec2;

/// A 2D size in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    pub width: f32,
    pub height: f32,
}

impl Size {
    /// A zero-sized value.
    pub const ZERO: Size = Size {
        width: 0.0,
        height: 0.0,
    };

    /// Constructs a new `Size`.
    pub const fn new(width: f32, height: f32) -> Self {
        Size { width, height }
    }

    /// Shrinks this size by the given insets, clamping to zero.
    pub fn shrink(self, insets: EdgeInsets) -> Size {
        Size::new(
            (self.width - insets.horizontal()).max(0.0),
            (self.height - insets.vertical()).max(0.0),
        )
    }
}

/// Constraints on the size an element may occupy.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SizeConstraint {
    /// The minimum allowed size.
    pub min: Size,
    /// The maximum allowed size.
    pub max: Size,
}

impl SizeConstraint {
    /// No minimum, bounded by `max`.
    pub fn loose(max: Size) -> Self {
        SizeConstraint {
            min: Size::ZERO,
            max,
        }
    }

    /// Exactly `size` (both minimum and maximum).
    pub fn tight(size: Size) -> Self {
        SizeConstraint {
            min: size,
            max: size,
        }
    }

    /// Unbounded in both axes.
    pub fn unbounded() -> Self {
        SizeConstraint {
            min: Size::ZERO,
            max: Size::new(f32::INFINITY, f32::INFINITY),
        }
    }

    /// Clamps `size` to fit within these constraints.
    pub fn constrain(self, size: Size) -> Size {
        Size::new(
            size.width.clamp(self.min.width, self.max.width),
            size.height.clamp(self.min.height, self.max.height),
        )
    }
}

/// A rectangle in screen space, defined by its top-left origin and size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    /// The top-left corner, in pixels.
    pub origin: Vec2,
    /// The size, in pixels.
    pub size: Size,
}

impl Bounds {
    /// Constructs a new `Bounds`.
    pub fn new(origin: Vec2, size: Size) -> Self {
        Bounds { origin, size }
    }

    /// Shrinks these bounds by the given insets.
    pub fn shrink_by(self, insets: EdgeInsets) -> Bounds {
        Bounds {
            origin: Vec2::new(self.origin.x + insets.left, self.origin.y + insets.top),
            size: self.size.shrink(insets),
        }
    }
}

/// Padding around the content of a box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EdgeInsets {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

impl EdgeInsets {
    /// No padding.
    pub const ZERO: EdgeInsets = EdgeInsets {
        top: 0.0,
        right: 0.0,
        bottom: 0.0,
        left: 0.0,
    };

    /// Constructs per-side padding (top, right, bottom, left).
    pub const fn new(top: f32, right: f32, bottom: f32, left: f32) -> Self {
        EdgeInsets {
            top,
            right,
            bottom,
            left,
        }
    }

    /// The same padding on all four sides.
    pub const fn uniform(value: f32) -> Self {
        EdgeInsets {
            top: value,
            right: value,
            bottom: value,
            left: value,
        }
    }

    /// Total horizontal padding.
    pub fn horizontal(self) -> f32 {
        self.left + self.right
    }

    /// Total vertical padding.
    pub fn vertical(self) -> f32 {
        self.top + self.bottom
    }
}

impl From<f32> for EdgeInsets {
    /// Uniform padding on all sides.
    fn from(value: f32) -> Self {
        EdgeInsets::uniform(value)
    }
}

/// The direction in which a [`Stack`](crate::elements::Stack) lays out children.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    /// Children are laid out left to right.
    Row,
    /// Children are laid out top to bottom.
    Column,
}

/// Alignment along an axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Start,
    Center,
    End,
}

/// Distribution of children along the main axis of a stack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Justify {
    /// Pack children at the start of the main axis.
    Start,
    /// Center children along the main axis.
    Center,
    /// Pack children at the end of the main axis.
    End,
    /// Distribute leftover space between children (first at start, last at end).
    SpaceBetween,
    /// Distribute leftover space with half-sized gaps at each end.
    SpaceAround,
    /// Distribute leftover space evenly, including at each end.
    SpaceEvenly,
}

/// How an element sizes itself along a single axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sizing {
    /// A fixed pixel length.
    Fixed(f32),
    /// Size to fit the content.
    Hug,
    /// Expand to fill the available space.
    Fill,
}

impl Sizing {
    /// Resolves this sizing to a concrete length, given the content length and
    /// the maximum available length.
    pub fn resolve(self, content: f32, max: f32) -> f32 {
        match self {
            Sizing::Fixed(value) => value,
            Sizing::Fill => max,
            Sizing::Hug => content,
        }
    }
}

/// The length of `size` along the main axis of `direction`.
pub fn main_size(size: Size, direction: Direction) -> f32 {
    match direction {
        Direction::Row => size.width,
        Direction::Column => size.height,
    }
}

/// The length of `size` along the cross axis of `direction`.
pub fn cross_size(size: Size, direction: Direction) -> f32 {
    match direction {
        Direction::Row => size.height,
        Direction::Column => size.width,
    }
}

/// Positions `size` within `bounds` according to the given alignment,
/// returning the top-left origin.
pub fn align_within(bounds: Bounds, size: Size, align_x: Align, align_y: Align) -> Vec2 {
    align_within_offset(bounds.origin, bounds.size, size, align_x, align_y)
}

/// Like [`align_within`], but with origin and bounds size passed separately.
pub(crate) fn align_within_offset(
    origin: Vec2,
    bounds_size: Size,
    size: Size,
    align_x: Align,
    align_y: Align,
) -> Vec2 {
    let x = match align_x {
        Align::Start => origin.x,
        Align::Center => origin.x + (bounds_size.width - size.width) / 2.0,
        Align::End => origin.x + bounds_size.width - size.width,
    };
    let y = match align_y {
        Align::Start => origin.y,
        Align::Center => origin.y + (bounds_size.height - size.height) / 2.0,
        Align::End => origin.y + bounds_size.height - size.height,
    };
    Vec2::new(x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constraint_clamps() {
        let c = SizeConstraint {
            min: Size::new(10.0, 10.0),
            max: Size::new(100.0, 100.0),
        };
        assert_eq!(c.constrain(Size::new(5.0, 200.0)), Size::new(10.0, 100.0));
    }

    #[test]
    fn sizing_resolves() {
        assert_eq!(Sizing::Fixed(42.0).resolve(0.0, 100.0), 42.0);
        assert_eq!(Sizing::Hug.resolve(30.0, 100.0), 30.0);
        assert_eq!(Sizing::Fill.resolve(30.0, 100.0), 100.0);
    }

    #[test]
    fn size_shrinks_by_insets() {
        let size = Size::new(100.0, 50.0);
        let shrunk = size.shrink(EdgeInsets::uniform(10.0));
        assert_eq!(shrunk, Size::new(80.0, 30.0));
        // Clamps to zero rather than going negative.
        assert_eq!(size.shrink(EdgeInsets::uniform(60.0)), Size::new(0.0, 0.0));
    }

    #[test]
    fn align_centers() {
        let bounds = Bounds::new(Vec2::new(0.0, 0.0), Size::new(100.0, 100.0));
        let origin = align_within(bounds, Size::new(40.0, 20.0), Align::Center, Align::Center);
        assert_eq!(origin, Vec2::new(30.0, 40.0));
    }

    #[test]
    fn main_and_cross() {
        let size = Size::new(10.0, 20.0);
        assert_eq!(main_size(size, Direction::Row), 10.0);
        assert_eq!(cross_size(size, Direction::Row), 20.0);
        assert_eq!(main_size(size, Direction::Column), 20.0);
        assert_eq!(cross_size(size, Direction::Column), 10.0);
    }
}
