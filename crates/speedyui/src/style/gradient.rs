use speedy2d::color::Color;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gradient {
    from: Color,
    to: Color,
}

impl Gradient {
    pub fn new(from: Color, to: Color) -> Self {
        Self { from, to }
    }

    #[inline]
    fn lerp(a: f32, b: f32, t: f32) -> f32 {
        a + (b - a) * t
    }

    pub fn color_at(&self, t: f32) -> Color {
        let t = t.clamp(0.0, 1.0);
        Color::from_rgba(
            Self::lerp(self.from.r(), self.to.r(), t),
            Self::lerp(self.from.g(), self.to.g(), t),
            Self::lerp(self.from.b(), self.to.b(), t),
            Self::lerp(self.from.a(), self.to.a(), t),
        )
    }
}
