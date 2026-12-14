//! Style value types: gradients and borders.

use speedy2d::color::Color;

/// Interpolates between two colors. `t` is clamped to `[0, 1]`.
pub(crate) fn lerp_color(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::from_rgba(
        a.r() + (b.r() - a.r()) * t,
        a.g() + (b.g() - a.g()) * t,
        a.b() + (b.b() - a.b()) * t,
        a.a() + (b.a() - a.a()) * t,
    )
}

/// A linear gradient defined by a color at each corner, interpolated
/// bilinearly across the area.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gradient {
    /// Color at the top-left corner.
    pub top_left: Color,
    /// Color at the top-right corner.
    pub top_right: Color,
    /// Color at the bottom-right corner.
    pub bottom_right: Color,
    /// Color at the bottom-left corner.
    pub bottom_left: Color,
}

impl Gradient {
    /// A diagonal gradient from `from` (top-left) to `to` (bottom-right).
    pub fn diagonal(from: Color, to: Color) -> Self {
        let mid = lerp_color(from, to, 0.5);
        Gradient {
            top_left: from,
            top_right: mid,
            bottom_right: to,
            bottom_left: mid,
        }
    }

    /// A vertical gradient from `top` to `bottom`.
    pub fn vertical(top: Color, bottom: Color) -> Self {
        Gradient {
            top_left: top,
            top_right: top,
            bottom_right: bottom,
            bottom_left: bottom,
        }
    }

    /// A horizontal gradient from `left` to `right`.
    pub fn horizontal(left: Color, right: Color) -> Self {
        Gradient {
            top_left: left,
            top_right: right,
            bottom_right: right,
            bottom_left: left,
        }
    }

    /// Samples the gradient at normalized coordinates `(tx, ty)` in `[0, 1]`.
    pub fn color_at(&self, tx: f32, ty: f32) -> Color {
        let top = lerp_color(self.top_left, self.top_right, tx);
        let bottom = lerp_color(self.bottom_left, self.bottom_right, tx);
        lerp_color(top, bottom, ty)
    }
}

/// The fill of a rectangle border: either a solid color or a gradient.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BorderFill {
    /// A solid-color border.
    Solid(Color),
    /// A gradient border.
    Gradient(Gradient),
}

/// A rectangle border.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Border {
    /// The border thickness, in pixels.
    pub width: f32,
    /// The border fill.
    pub fill: BorderFill,
}

impl Border {
    /// A solid border of the given width and color.
    pub fn solid(width: f32, color: Color) -> Self {
        Border {
            width,
            fill: BorderFill::Solid(color),
        }
    }

    /// A gradient border of the given width.
    pub fn gradient(width: f32, gradient: Gradient) -> Self {
        Border {
            width,
            fill: BorderFill::Gradient(gradient),
        }
    }
}
