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

pub mod context;
pub mod elements;
pub mod layout;
pub mod style;

mod application;
pub use application::SpeedyApplication;
