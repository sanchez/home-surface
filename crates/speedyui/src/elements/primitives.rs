//! Leaf elements: shapes and text.

use speedy2d::color::Color;
use speedy2d::dimen::Vec2;
use speedy2d::font::{Font, FormattedTextBlock, TextAlignment, TextLayout, TextOptions};

use crate::context::RenderContext;
use crate::elements::Element;
use crate::layout::{Align, Bounds, EdgeInsets, Size, SizeConstraint, Sizing, align_within};
use crate::style::{Border, BorderFill, Gradient};

/// A single line or wrapped block of text.
pub struct Text {
    contents: String,
    size: f32,
    color: Color,
    tracking: f32,
    wrap_width: Option<f32>,
    block: Option<FormattedTextBlock>,
}

impl Text {
    /// Creates a new text element with default styling.
    pub fn new(contents: impl Into<String>) -> Self {
        Text {
            contents: contents.into(),
            size: 16.0,
            color: Color::WHITE,
            tracking: 0.0,
            wrap_width: None,
            block: None,
        }
    }

    /// Sets the font size (in pixels).
    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self.block = None;
        self
    }

    /// Sets the text color.
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// Sets the letter spacing (tracking), in pixels.
    pub fn tracking(mut self, tracking: f32) -> Self {
        self.tracking = tracking;
        self.block = None;
        self
    }

    /// Wraps text to the given pixel width.
    pub fn wrap(mut self, width: f32) -> Self {
        self.wrap_width = Some(width);
        self.block = None;
        self
    }

    fn ensure_block(&mut self, font: &Font) {
        if self.block.is_none() {
            let mut options = TextOptions::new().with_tracking(self.tracking);
            if let Some(width) = self.wrap_width {
                options = options.with_wrap_to_width(width, TextAlignment::Left);
            }
            self.block = Some(font.layout_text(&self.contents, self.size, options));
        }
    }
}

impl Element for Text {
    fn measure(&mut self, font: &Font, constraints: SizeConstraint) -> Size {
        self.ensure_block(font);
        let block = self.block.as_ref().unwrap();
        constraints.constrain(Size::new(block.width(), block.height()))
    }

    fn paint(&mut self, bounds: Bounds, ctx: &mut RenderContext) {
        self.ensure_block(ctx.font());
        let block = self.block.as_ref().unwrap();
        let x = bounds.origin.x;
        let y = bounds.origin.y + (bounds.size.height - block.height()) / 2.0;
        ctx.draw_text(Vec2::new(x, y), self.color, block);
    }
}

impl From<Text> for Box<dyn Element> {
    fn from(value: Text) -> Self {
        Box::new(value)
    }
}

/// A filled rectangle (optionally rounded) that may wrap a single child,
/// acting as a decorated box.
pub struct Rect {
    color: Color,
    radius: f32,
    border: Option<Border>,
    child: Option<Box<dyn Element>>,
    padding: EdgeInsets,
    align_x: Align,
    align_y: Align,
    width: Sizing,
    height: Sizing,
    child_size: Option<Size>,
}

impl Rect {
    /// Creates a new rectangle filled with `color`.
    pub fn new(color: Color) -> Self {
        Rect {
            color,
            radius: 0.0,
            border: None,
            child: None,
            padding: EdgeInsets::ZERO,
            align_x: Align::Start,
            align_y: Align::Start,
            width: Sizing::Hug,
            height: Sizing::Hug,
            child_size: None,
        }
    }

    /// Sets the corner radius (0 = sharp corners).
    pub fn rounded(mut self, radius: f32) -> Self {
        self.radius = radius;
        self
    }

    /// Adds a solid border of the given width and color.
    pub fn border(mut self, width: f32, color: Color) -> Self {
        self.border = Some(Border::solid(width, color));
        self
    }

    /// Adds a 1-pixel solid border of the given color.
    pub fn border_color(self, color: Color) -> Self {
        self.border(1.0, color)
    }

    /// Adds a gradient border of the given width.
    pub fn border_gradient(mut self, width: f32, gradient: Gradient) -> Self {
        self.border = Some(Border::gradient(width, gradient));
        self
    }

    fn border_width(&self) -> f32 {
        self.border.map(|border| border.width).unwrap_or(0.0)
    }

    /// The total inset applied to the child (padding plus border).
    fn content_inset(&self) -> EdgeInsets {
        let border = self.border_width();
        EdgeInsets::new(
            self.padding.top + border,
            self.padding.right + border,
            self.padding.bottom + border,
            self.padding.left + border,
        )
    }

    /// Adds a child to be laid out inside the rectangle.
    pub fn child(mut self, child: impl Into<Box<dyn Element>>) -> Self {
        self.child = Some(child.into());
        self
    }

    /// Sets the padding around the child. A bare `f32` gives uniform padding.
    pub fn padding(mut self, padding: impl Into<EdgeInsets>) -> Self {
        self.padding = padding.into();
        self
    }

    /// Sets uniform padding on all sides.
    pub fn p(mut self, value: f32) -> Self {
        self.padding = EdgeInsets::uniform(value);
        self
    }

    /// Sets the horizontal alignment of the child.
    pub fn align_x(mut self, align: Align) -> Self {
        self.align_x = align;
        self
    }

    /// Sets the vertical alignment of the child.
    pub fn align_y(mut self, align: Align) -> Self {
        self.align_y = align;
        self
    }

    /// Sets both horizontal and vertical alignment of the child.
    pub fn align(self, align: Align) -> Self {
        self.align_x(align).align_y(align)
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
}

impl Element for Rect {
    fn measure(&mut self, font: &Font, constraints: SizeConstraint) -> Size {
        let inset = self.content_inset();
        let inner_max = constraints.max.shrink(inset);
        let child_size = match self.child.as_mut() {
            Some(child) => child.measure(font, SizeConstraint::loose(inner_max)),
            None => Size::ZERO,
        };
        self.child_size = Some(child_size);

        let content_w = child_size.width + inset.horizontal();
        let content_h = child_size.height + inset.vertical();

        let resolved = Size::new(
            self.width.resolve(content_w, constraints.max.width),
            self.height.resolve(content_h, constraints.max.height),
        );

        constraints.constrain(resolved)
    }

    fn paint(&mut self, bounds: Bounds, ctx: &mut RenderContext) {
        match self.border {
            Some(border) => {
                let inner = bounds.shrink_by(EdgeInsets::uniform(border.width));
                match border.fill {
                    BorderFill::Solid(border_color) => {
                        if self.radius > 0.0 {
                            ctx.draw_rounded_rect(
                                bounds,
                                self.radius + border.width,
                                border_color,
                            );
                        } else {
                            ctx.draw_rect(bounds, border_color);
                        }
                    }
                    BorderFill::Gradient(gradient) => {
                        if self.radius > 0.0 {
                            ctx.draw_rounded_rect_gradient(
                                bounds,
                                self.radius + border.width,
                                gradient,
                            );
                        } else {
                            ctx.draw_rect_gradient(bounds, gradient);
                        }
                    }
                }
                if self.radius > 0.0 {
                    ctx.draw_rounded_rect(inner, self.radius, self.color);
                } else {
                    ctx.draw_rect(inner, self.color);
                }
            }
            None => {
                if self.radius > 0.0 {
                    ctx.draw_rounded_rect(bounds, self.radius, self.color);
                } else {
                    ctx.draw_rect(bounds, self.color);
                }
            }
        }

        let inset = self.content_inset();
        let child_size = self.child_size;
        if let Some(child) = self.child.as_mut() {
            let inner = bounds.shrink_by(inset);
            let size = match child_size {
                Some(size) => size,
                None => child.measure(ctx.font(), SizeConstraint::loose(inner.size)),
            };
            let origin = align_within(inner, size, self.align_x, self.align_y);
            child.paint(Bounds::new(origin, size), ctx);
        }
    }
}

impl From<Rect> for Box<dyn Element> {
    fn from(value: Rect) -> Self {
        Box::new(value)
    }
}

/// A filled circle.
pub struct Circle {
    radius: f32,
    color: Color,
}

impl Circle {
    /// Creates a new circle with the given radius and color.
    pub fn new(radius: f32, color: Color) -> Self {
        Circle { radius, color }
    }
}

impl Element for Circle {
    fn measure(&mut self, _font: &Font, constraints: SizeConstraint) -> Size {
        let diameter = self.radius * 2.0;
        constraints.constrain(Size::new(diameter, diameter))
    }

    fn paint(&mut self, bounds: Bounds, ctx: &mut RenderContext) {
        let center = Vec2::new(
            bounds.origin.x + bounds.size.width / 2.0,
            bounds.origin.y + bounds.size.height / 2.0,
        );
        ctx.draw_circle(center, self.radius, self.color);
    }
}

impl From<Circle> for Box<dyn Element> {
    fn from(value: Circle) -> Self {
        Box::new(value)
    }
}
