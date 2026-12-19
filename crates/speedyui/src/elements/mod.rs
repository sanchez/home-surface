mod element;
pub use element::*;

mod hstack;
pub use hstack::*;

mod component;
pub use component::*;

mod rect;
pub use rect::*;

mod text;
pub use text::*;

mod vstack;
pub use vstack::*;

// mod component;
// mod dynamic;
// mod primitives;
// mod stack;
//
// pub use component::{Component, ComponentElement, component};
// pub use dynamic::{Dynamic, dynamic};
// pub use primitives::{Circle, Rect, Text};
// pub use stack::Stack;
//
// use speedy2d::color::Color;
// use speedy2d::font::Font;
//
// use crate::context::RenderContext;
// use crate::layout::{Bounds, Size, SizeConstraint};
//
// /// A node in the UI tree. Every leaf and layout container is an [`Element`].
// ///
// /// Implementors must provide [`Element::measure`] (the size this element
// /// reports given constraints) and [`Element::paint`] (draw at the given
// /// bounds). Both take `&mut self` so elements can cache layout state, such as
// /// a [`Text`] element caching its laid-out text block.
// pub trait Element {
//     /// Measures this element, returning its size given `constraints`.
//     fn measure(&mut self, font: &Font, constraints: SizeConstraint) -> Size;
//
//     /// Paints this element within `bounds`.
//     fn paint(&mut self, bounds: Bounds, ctx: &mut RenderContext);
// }
//
// /// Creates a [`Text`] element.
// pub fn text(contents: impl Into<String>) -> Text {
//     Text::new(contents)
// }
//
// /// Creates a [`Rect`] element filled with `color`.
// pub fn rect(color: Color) -> Rect {
//     Rect::new(color)
// }
//
// /// Creates a [`Rect`] element with rounded corners.
// pub fn rounded_rect(color: Color, radius: f32) -> Rect {
//     Rect::new(color).rounded(radius)
// }
//
// /// Creates a [`Circle`] element.
// pub fn circle(radius: f32, color: Color) -> Circle {
//     Circle::new(radius, color)
// }
//
// /// Creates a [`Stack`] laying children out in a column.
// pub fn col() -> Stack {
//     Stack::column()
// }
//
// /// Creates a [`Stack`] laying children out in a row.
// pub fn row() -> Stack {
//     Stack::row()
// }
