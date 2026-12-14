//! SpeedyUI — a small, retained-mode UI layer built on top of
//! [speedy2d](https://crates.io/crates/speedy2d).
//!
//! Everything in the UI tree is an [`Element`]: leaf primitives (shapes and
//! text) and layout containers (stacks) alike. A [`Component`] is thin sugar
//! for a reusable widget that renders to an element tree.
//!
//! ```no_run
//! use speedyui::prelude::*;
//!
//! let root = col()
//!     .fill()
//!     .align(Align::Center)
//!     .justify(Justify::Center)
//!     .child(
//!         rect(Color::from_rgb(0.2, 0.2, 0.3))
//!             .rounded(8.0)
//!             .p(12.0)
//!             .align(Align::Center)
//!             .child(text("Hello, world!").size(24.0).color(Color::WHITE)),
//!     );
//!
//! SpeedyApplication::new("SpeedyUI", root).run();
//! ```

mod application;
mod context;
mod layout;
mod style;

pub mod elements;

pub use application::SpeedyApplication;
pub use context::RenderContext;
pub use layout::{Align, Bounds, Direction, EdgeInsets, Justify, Size, SizeConstraint, Sizing};
pub use style::{Border, BorderFill, Gradient};

pub use elements::{
    Circle, Component, ComponentElement, Dynamic, Element, Rect, Stack, Text, circle, col,
    component, dynamic, rect, rounded_rect, row, text,
};

/// Commonly used types and constructors.
pub mod prelude {
    pub use speedy2d::color::Color;

    pub use crate::{
        Align, Border, BorderFill, Bounds, Circle, Component, ComponentElement, Direction, Dynamic,
        EdgeInsets, Element, Gradient, Justify, Rect, RenderContext, Size, SizeConstraint, Sizing,
        SpeedyApplication, Stack, Text, circle, col, component, dynamic, rect, rounded_rect, row,
        text,
    };
}
