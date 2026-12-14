//! Rendering context passed to elements during the paint pass.

use speedy2d::Graphics2D;
use speedy2d::color::Color;
use speedy2d::dimen::Vec2;
use speedy2d::font::{Font, FormattedTextBlock};
use speedy2d::shape::{Rectangle, RoundedRectangle};

use crate::layout::Bounds;
use crate::style::Gradient;

/// Provides drawing primitives to elements during the paint pass.
///
/// A `RenderContext` borrows the frame's [`Graphics2D`] and the application's
/// [`Font`], and wraps the `speedy2d` drawing calls so elements only deal in
/// [`Bounds`] and colors.
pub struct RenderContext<'a> {
    graphics: &'a mut Graphics2D,
    font: &'a Font,
}

/// Samples a [`Gradient`] at an absolute pixel position within `bounds`.
fn gradient_color_at(gradient: &Gradient, bounds: Bounds, point: Vec2) -> Color {
    let tx = if bounds.size.width > 0.0 {
        ((point.x - bounds.origin.x) / bounds.size.width).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let ty = if bounds.size.height > 0.0 {
        ((point.y - bounds.origin.y) / bounds.size.height).clamp(0.0, 1.0)
    } else {
        0.0
    };
    gradient.color_at(tx, ty)
}

impl<'a> RenderContext<'a> {
    /// Creates a new context borrowing the graphics context and font.
    pub fn new(graphics: &'a mut Graphics2D, font: &'a Font) -> Self {
        RenderContext { graphics, font }
    }

    /// Returns a mutable reference to the underlying graphics context.
    pub fn graphics(&mut self) -> &mut Graphics2D {
        self.graphics
    }

    /// Returns the font used for text layout.
    pub fn font(&self) -> &Font {
        self.font
    }

    /// Fills a rectangle with the given color.
    pub fn draw_rect(&mut self, bounds: Bounds, color: Color) {
        let rect = Rectangle::from_tuples(
            (bounds.origin.x, bounds.origin.y),
            (
                bounds.origin.x + bounds.size.width,
                bounds.origin.y + bounds.size.height,
            ),
        );
        self.graphics.draw_rectangle(rect, color);
    }

    /// Fills a rectangle with the given gradient.
    pub fn draw_rect_gradient(&mut self, bounds: Bounds, gradient: Gradient) {
        let tl = bounds.origin;
        let br = Vec2::new(
            bounds.origin.x + bounds.size.width,
            bounds.origin.y + bounds.size.height,
        );
        let tr = Vec2::new(br.x, tl.y);
        let bl = Vec2::new(tl.x, br.y);

        self.graphics.draw_quad_four_color(
            [tl, tr, br, bl],
            [
                gradient_color_at(&gradient, bounds, tl),
                gradient_color_at(&gradient, bounds, tr),
                gradient_color_at(&gradient, bounds, br),
                gradient_color_at(&gradient, bounds, bl),
            ],
        );
    }

    /// Fills a rounded rectangle with the given color.
    pub fn draw_rounded_rect(&mut self, bounds: Bounds, radius: f32, color: Color) {
        let round_rect = RoundedRectangle::from_tuples(
            (bounds.origin.x, bounds.origin.y),
            (
                bounds.origin.x + bounds.size.width,
                bounds.origin.y + bounds.size.height,
            ),
            radius,
        );
        self.graphics.draw_rounded_rectangle(round_rect, color);
    }

    /// Fills a rounded rectangle with the given gradient.
    ///
    /// This reconstructs the rounded rectangle from quads, triangles, and
    /// circle sections, assigning each vertex its gradient color.
    pub fn draw_rounded_rect_gradient(&mut self, bounds: Bounds, radius: f32, gradient: Gradient) {
        let tl = bounds.origin;
        let br = Vec2::new(
            bounds.origin.x + bounds.size.width,
            bounds.origin.y + bounds.size.height,
        );
        let tr = Vec2::new(br.x, tl.y);
        let bl = Vec2::new(tl.x, br.y);
        let r = radius;
        let color = |p: Vec2| gradient_color_at(&gradient, bounds, p);

        // Middle quad (taller, between the corner radii).
        self.graphics.draw_quad_four_color(
            [
                Vec2::new(tl.x + r, tl.y),
                Vec2::new(tr.x - r, tl.y),
                Vec2::new(br.x - r, br.y),
                Vec2::new(bl.x + r, br.y),
            ],
            [
                color(Vec2::new(tl.x + r, tl.y)),
                color(Vec2::new(tr.x - r, tl.y)),
                color(Vec2::new(br.x - r, br.y)),
                color(Vec2::new(bl.x + r, br.y)),
            ],
        );

        // Left quad.
        self.graphics.draw_quad_four_color(
            [
                Vec2::new(tl.x, tl.y + r),
                Vec2::new(tl.x + r, tl.y + r),
                Vec2::new(tl.x + r, br.y - r),
                Vec2::new(tl.x, br.y - r),
            ],
            [
                color(Vec2::new(tl.x, tl.y + r)),
                color(Vec2::new(tl.x + r, tl.y + r)),
                color(Vec2::new(tl.x + r, br.y - r)),
                color(Vec2::new(tl.x, br.y - r)),
            ],
        );

        // Right quad.
        self.graphics.draw_quad_four_color(
            [
                Vec2::new(br.x, tl.y + r),
                Vec2::new(br.x - r, tl.y + r),
                Vec2::new(br.x - r, br.y - r),
                Vec2::new(br.x, br.y - r),
            ],
            [
                color(Vec2::new(br.x, tl.y + r)),
                color(Vec2::new(br.x - r, tl.y + r)),
                color(Vec2::new(br.x - r, br.y - r)),
                color(Vec2::new(br.x, br.y - r)),
            ],
        );

        // Corner triangles.
        let triangles: [[Vec2; 3]; 4] = [
            [
                Vec2::new(tl.x + r, tl.y),
                Vec2::new(tl.x + r, tl.y + r),
                Vec2::new(tl.x, tl.y + r),
            ],
            [
                Vec2::new(tr.x - r, tl.y),
                Vec2::new(tr.x - r, tl.y + r),
                Vec2::new(tr.x, tl.y + r),
            ],
            [
                Vec2::new(bl.x + r, br.y),
                Vec2::new(bl.x, br.y - r),
                Vec2::new(bl.x + r, br.y - r),
            ],
            [
                Vec2::new(br.x - r, br.y),
                Vec2::new(br.x - r, br.y - r),
                Vec2::new(br.x, br.y - r),
            ],
        ];
        for tri in triangles {
            self.graphics.draw_triangle_three_color(
                tri,
                [color(tri[0]), color(tri[1]), color(tri[2])],
            );
        }

        // Rounded corners (circle sections).
        self.graphics.draw_circle_section_triangular_three_color(
            [
                Vec2::new(tr.x - r, tl.y),
                tr,
                Vec2::new(tr.x, tl.y + r),
            ],
            [
                color(Vec2::new(tr.x - r, tl.y)),
                color(tr),
                color(Vec2::new(tr.x, tl.y + r)),
            ],
            [Vec2::new(0.0, 1.0), Vec2::new(1.0, 1.0), Vec2::new(1.0, 0.0)],
        );
        self.graphics.draw_circle_section_triangular_three_color(
            [
                Vec2::new(tl.x, tl.y + r),
                tl,
                Vec2::new(tl.x + r, tl.y),
            ],
            [
                color(Vec2::new(tl.x, tl.y + r)),
                color(tl),
                color(Vec2::new(tl.x + r, tl.y)),
            ],
            [Vec2::new(-1.0, 0.0), Vec2::new(-1.0, 1.0), Vec2::new(0.0, 1.0)],
        );
        self.graphics.draw_circle_section_triangular_three_color(
            [
                Vec2::new(bl.x + r, br.y),
                bl,
                Vec2::new(bl.x, br.y - r),
            ],
            [
                color(Vec2::new(bl.x + r, br.y)),
                color(bl),
                color(Vec2::new(bl.x, br.y - r)),
            ],
            [Vec2::new(0.0, -1.0), Vec2::new(-1.0, -1.0), Vec2::new(-1.0, 0.0)],
        );
        self.graphics.draw_circle_section_triangular_three_color(
            [
                Vec2::new(br.x, br.y - r),
                br,
                Vec2::new(br.x - r, br.y),
            ],
            [
                color(Vec2::new(br.x, br.y - r)),
                color(br),
                color(Vec2::new(br.x - r, br.y)),
            ],
            [Vec2::new(1.0, 0.0), Vec2::new(1.0, -1.0), Vec2::new(0.0, -1.0)],
        );
    }

    /// Draws a block of text at the given position.
    pub fn draw_text(&mut self, position: Vec2, color: Color, block: &FormattedTextBlock) {
        self.graphics.draw_text(position, color, block);
    }

    /// Fills a circle with the given color.
    pub fn draw_circle(&mut self, center: Vec2, radius: f32, color: Color) {
        self.graphics.draw_circle(center, radius, color);
    }
}
