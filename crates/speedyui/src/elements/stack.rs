//! Stack container: lays children out in a row or column.

use speedy2d::dimen::Vec2;
use speedy2d::font::Font;

use crate::context::RenderContext;
use crate::elements::Element;
use crate::layout::{
    Align, Bounds, Direction, Justify, Size, SizeConstraint, Sizing, cross_size, main_size,
};

/// Lays out children in a row or column.
pub struct Stack {
    direction: Direction,
    children: Vec<Box<dyn Element>>,
    gap: f32,
    align: Align,
    justify: Justify,
    width: Sizing,
    height: Sizing,
    child_sizes: Vec<Size>,
}

impl Stack {
    /// Creates a new stack with the given direction.
    pub fn new(direction: Direction) -> Self {
        Stack {
            direction,
            children: Vec::new(),
            gap: 0.0,
            align: Align::Start,
            justify: Justify::Start,
            width: Sizing::Hug,
            height: Sizing::Hug,
            child_sizes: Vec::new(),
        }
    }

    /// Creates a column-oriented stack.
    pub fn column() -> Self {
        Stack::new(Direction::Column)
    }

    /// Creates a row-oriented stack.
    pub fn row() -> Self {
        Stack::new(Direction::Row)
    }

    /// Appends a child.
    pub fn child(mut self, child: impl Into<Box<dyn Element>>) -> Self {
        self.children.push(child.into());
        self
    }

    /// Appends multiple children.
    pub fn children<I, T>(mut self, children: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: Into<Box<dyn Element>>,
    {
        self.children.extend(children.into_iter().map(Into::into));
        self
    }

    /// Sets the gap between children (in pixels).
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// Sets the cross-axis alignment of children.
    pub fn align(mut self, align: Align) -> Self {
        self.align = align;
        self
    }

    /// Sets the main-axis distribution of children.
    pub fn justify(mut self, justify: Justify) -> Self {
        self.justify = justify;
        self
    }

    /// Sets the width sizing mode.
    pub fn width(mut self, width: Sizing) -> Self {
        self.width = width;
        self
    }

    /// Sets the height sizing mode.
    pub fn height(mut self, height: Sizing) -> Self {
        self.height = height;
        self
    }

    /// Sets both width and height to a fixed pixel size.
    pub fn size(self, width: f32, height: f32) -> Self {
        self.width(Sizing::Fixed(width))
            .height(Sizing::Fixed(height))
    }

    /// Expands to fill the available space on both axes.
    pub fn fill(self) -> Self {
        self.width(Sizing::Fill).height(Sizing::Fill)
    }

    fn main_content(&self, sizes: &[Size]) -> f32 {
        sizes
            .iter()
            .map(|&s| main_size(s, self.direction))
            .sum::<f32>()
            + self.gap * sizes.len().saturating_sub(1) as f32
    }

    fn cross_content(&self, sizes: &[Size]) -> f32 {
        sizes
            .iter()
            .map(|&s| cross_size(s, self.direction))
            .fold(0.0, f32::max)
    }
}

impl Element for Stack {
    fn measure(&mut self, font: &Font, constraints: SizeConstraint) -> Size {
        let mut sizes = Vec::with_capacity(self.children.len());
        for child in &mut self.children {
            sizes.push(child.measure(font, SizeConstraint::loose(constraints.max)));
        }

        let main = self.main_content(&sizes);
        let cross = self.cross_content(&sizes);

        let width = match self.direction {
            Direction::Row => self.width.resolve(main, constraints.max.width),
            Direction::Column => self.width.resolve(cross, constraints.max.width),
        };
        let height = match self.direction {
            Direction::Row => self.height.resolve(cross, constraints.max.height),
            Direction::Column => self.height.resolve(main, constraints.max.height),
        };

        self.child_sizes = sizes;

        constraints.constrain(Size::new(width, height))
    }

    fn paint(&mut self, bounds: Bounds, ctx: &mut RenderContext) {
        let mut sizes = std::mem::take(&mut self.child_sizes);
        if sizes.len() != self.children.len() {
            sizes.clear();
            for child in &mut self.children {
                sizes.push(child.measure(ctx.font(), SizeConstraint::loose(bounds.size)));
            }
        }

        let main_content = sizes
            .iter()
            .map(|&s| main_size(s, self.direction))
            .sum::<f32>();
        let total_gap = self.gap * sizes.len().saturating_sub(1) as f32;
        let main_available = main_size(bounds.size, self.direction);
        let extra = (main_available - main_content - total_gap).max(0.0);

        let n = sizes.len();
        let (leading, between_gap) = match self.justify {
            Justify::Start => (0.0, self.gap),
            Justify::Center => (extra / 2.0, self.gap),
            Justify::End => (extra, self.gap),
            Justify::SpaceBetween => {
                let between = if n > 1 { extra / (n as f32 - 1.0) } else { 0.0 };
                (0.0, self.gap + between)
            }
            Justify::SpaceAround => {
                let per = if n > 0 { extra / n as f32 } else { 0.0 };
                (per / 2.0, self.gap + per)
            }
            Justify::SpaceEvenly => {
                let per = extra / (n as f32 + 1.0);
                (per, self.gap + per)
            }
        };

        let cross_available = cross_size(bounds.size, self.direction);

        let mut cursor = leading;
        for (child, &size) in self.children.iter_mut().zip(sizes.iter()) {
            let child_main = main_size(size, self.direction);
            let child_cross = cross_size(size, self.direction);
            let cross_offset = match self.align {
                Align::Start => 0.0,
                Align::Center => (cross_available - child_cross) / 2.0,
                Align::End => cross_available - child_cross,
            };

            let origin = match self.direction {
                Direction::Row => {
                    Vec2::new(bounds.origin.x + cursor, bounds.origin.y + cross_offset)
                }
                Direction::Column => {
                    Vec2::new(bounds.origin.x + cross_offset, bounds.origin.y + cursor)
                }
            };

            child.paint(Bounds::new(origin, size), ctx);
            cursor += child_main + between_gap;
        }
    }
}

impl From<Stack> for Box<dyn Element> {
    fn from(value: Stack) -> Self {
        Box::new(value)
    }
}
