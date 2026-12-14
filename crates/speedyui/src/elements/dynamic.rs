//! Dynamically-rebuilt elements, for time-varying content.

use speedy2d::font::Font;

use crate::context::RenderContext;
use crate::elements::Element;
use crate::layout::{Bounds, Size, SizeConstraint};

/// An element rebuilt from a closure on every frame.
///
/// Use this for content that changes over time — a clock, live sensor
/// readings, animations, etc. The closure is invoked during each frame's
/// measure pass, so the returned element reflects the latest state.
///
/// For static, reusable widgets, prefer [`Component`](crate::Component).
pub struct Dynamic {
    builder: Box<dyn FnMut() -> Box<dyn Element>>,
    current: Option<Box<dyn Element>>,
}

impl Dynamic {
    /// Creates a `Dynamic` from a closure returning an element.
    pub fn new(builder: impl FnMut() -> Box<dyn Element> + 'static) -> Self {
        Dynamic {
            builder: Box::new(builder),
            current: None,
        }
    }

    fn refresh(&mut self) {
        self.current = Some((self.builder)());
    }
}

impl Element for Dynamic {
    fn measure(&mut self, font: &Font, constraints: SizeConstraint) -> Size {
        self.refresh();
        self.current.as_mut().unwrap().measure(font, constraints)
    }

    fn paint(&mut self, bounds: Bounds, ctx: &mut RenderContext) {
        if self.current.is_none() {
            self.refresh();
        }
        self.current.as_mut().unwrap().paint(bounds, ctx);
    }
}

impl From<Dynamic> for Box<dyn Element> {
    fn from(value: Dynamic) -> Self {
        Box::new(value)
    }
}

/// Creates a [`Dynamic`] element rebuilt each frame.
///
/// The closure may return anything convertible into a `Box<dyn Element>`
/// (any element, or a [`Component`](crate::Component) via `.into()`).
pub fn dynamic<F, E>(mut builder: F) -> Dynamic
where
    F: FnMut() -> E + 'static,
    E: Into<Box<dyn Element>>,
{
    Dynamic::new(move || builder().into())
}
