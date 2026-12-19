#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SizeConstraint {
    pub min: super::Size,
    pub max: super::Size,
}

impl SizeConstraint {
    pub fn loose(max: super::Size) -> Self {
        Self {
            min: super::Size::ZERO,
            max,
        }
    }

    pub fn tight(size: super::Size) -> Self {
        Self {
            min: size,
            max: size,
        }
    }

    pub fn unbounded() -> Self {
        Self {
            min: super::Size::ZERO,
            max: super::Size::new(f32::INFINITY, f32::INFINITY),
        }
    }

    /// Clamps `size` to fit within these constraints
    pub fn constrain(self, size: super::Size) -> super::Size {
        super::Size::new(
            size.width.clamp(self.min.width, self.max.width),
            size.height.clamp(self.min.height, self.max.height),
        )
    }
}
