//! Component sugar: reusable widgets that render to an [`Element`] tree.

use speedy2d::font::Font;

use crate::context::RenderContext;
use crate::elements::Element;
use crate::layout::{Bounds, Size, SizeConstraint};

/// A reusable widget that renders to an [`Element`] tree.
///
/// Implement [`Component::render`] and use [`component`] (or `.into()`) to
/// obtain a `Box<dyn Element>` that can be used anywhere an element is
/// accepted.
pub trait Component {
    /// Builds the element tree for this component.
    fn render(&self) -> Box<dyn Element>;
}

/// Adapts a [`Component`] into an [`Element`], caching the rendered tree.
pub struct ComponentElement {
    component: Box<dyn Component>,
    rendered: Option<Box<dyn Element>>,
}

impl ComponentElement {
    /// Wraps a component into an element.
    pub fn new<C: Component + 'static>(component: C) -> Self {
        ComponentElement {
            component: Box::new(component),
            rendered: None,
        }
    }
}

impl Element for ComponentElement {
    fn measure(&mut self, font: &Font, constraints: SizeConstraint) -> Size {
        if self.rendered.is_none() {
            self.rendered = Some(self.component.render());
        }
        self.rendered.as_mut().unwrap().measure(font, constraints)
    }

    fn paint(&mut self, bounds: Bounds, ctx: &mut RenderContext) {
        if self.rendered.is_none() {
            self.rendered = Some(self.component.render());
        }
        self.rendered.as_mut().unwrap().paint(bounds, ctx);
    }
}

/// Wraps a [`Component`] into a `Box<dyn Element>`.
pub fn component<C: Component + 'static>(component: C) -> Box<dyn Element> {
    Box::new(ComponentElement::new(component))
}

impl From<ComponentElement> for Box<dyn Element> {
    fn from(value: ComponentElement) -> Self {
        Box::new(value)
    }
}

/// Allows any [`Component`] to be converted into a `Box<dyn Element>` via
/// `.into()`.
impl<T> From<T> for Box<dyn Element>
where
    T: Component + 'static,
{
    fn from(value: T) -> Self {
        Box::new(ComponentElement::new(value))
    }
}
