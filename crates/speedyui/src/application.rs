//! The [`SpeedyApplication`] host, which owns the UI tree and runs the loop.

use speedy2d::Graphics2D;
use speedy2d::Window;
use speedy2d::color::Color;
use speedy2d::dimen::{UVec2, Vec2};
use speedy2d::font::Font;
use speedy2d::window::{WindowCreationOptions, WindowHandler, WindowHelper, WindowPosition, WindowSize};

use crate::context::RenderContext;
use crate::elements::Element;
use crate::layout::{Bounds, Size, SizeConstraint};

/// The top-level application, hosting a single root [`Element`].
pub struct SpeedyApplication {
    title: String,
    font: Font,
    root: Box<dyn Element>,
    background: Color,
    window_size: UVec2,
    multisampling: u16,
}

impl SpeedyApplication {
    /// Creates a new application with the given title and root element.
    pub fn new(title: &str, root: impl Into<Box<dyn Element>>) -> Self {
        let font_bytes =
            include_bytes!("../../../fonts/SourceSans/SourceSans3-VariableFont_wght.ttf");
        let font = Font::new(font_bytes).expect("failed to load bundled font");

        SpeedyApplication {
            title: title.to_owned(),
            font,
            root: root.into(),
            background: Color::from_rgb(0.8, 0.9, 1.0),
            window_size: UVec2::new(640, 480),
            multisampling: 16,
        }
    }

    /// Sets the window background color.
    pub fn background(mut self, color: Color) -> Self {
        self.background = color;
        self
    }

    /// Sets the window size in pixels.
    pub fn window_size(mut self, size: impl Into<UVec2>) -> Self {
        self.window_size = size.into();
        self
    }

    /// Sets the multisample anti-aliasing (MSAA) level, in samples per pixel.
    ///
    /// Higher values produce smoother edges on shapes. The default is `16`.
    /// Note that this depends on platform support: if the requested level is
    /// unavailable, `speedy2d` falls back to a lower one (16, 8, 4, 2, 1, 0).
    pub fn multisampling(mut self, multisampling: u16) -> Self {
        self.multisampling = multisampling;
        self
    }

    /// Runs the application, blocking until the window closes.
    pub fn run(self) {
        let options = WindowCreationOptions::new_windowed(
            WindowSize::PhysicalPixels(self.window_size),
            Some(WindowPosition::Center),
        )
        .with_multisampling(self.multisampling);

        let window = Window::new_with_options(&self.title, options).expect("failed to create window");

        window.run_loop(self);
    }
}

impl WindowHandler for SpeedyApplication {
    fn on_draw(&mut self, helper: &mut WindowHelper, graphics: &mut Graphics2D) {
        let size = helper.get_size_pixels().into_f32();
        let window_size = Size::new(size.x, size.y);

        graphics.clear_screen(self.background);

        let constraints = SizeConstraint::loose(window_size);
        self.root.measure(&self.font, constraints);

        let bounds = Bounds::new(Vec2::new(0.0, 0.0), window_size);
        let mut ctx = RenderContext::new(graphics, &self.font);
        self.root.paint(bounds, &mut ctx);

        helper.request_redraw();
    }
}
