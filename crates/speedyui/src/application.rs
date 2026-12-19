//! The [`SpeedyApplication`] host, which owns the UI tree and runs the loop.

use speedy2d::Graphics2D;
use speedy2d::Window;
use speedy2d::color::Color;
use speedy2d::dimen::UVec2;
use speedy2d::window::{
    WindowCreationOptions, WindowHandler, WindowHelper, WindowPosition, WindowSize,
};

use crate::context::MeasureContext;
use crate::context::RenderContext;
use crate::elements::Element;
use crate::layout::Bounds;
use crate::layout::Size;
use crate::layout::Vec2;
use crate::style::FontManager;

/// The top-level application, hosting a single root [`Element`].
pub struct SpeedyApplication {
    title: String,
    root: Box<dyn Element>,
    background: Color,
    window_size: UVec2,
    multisampling: u16,

    fonts: FontManager,
}

impl SpeedyApplication {
    /// Creates a new application with the given title and root element.
    pub fn new(title: &str, root: Box<dyn Element>) -> Self {
        SpeedyApplication {
            title: title.to_owned(),
            root,
            background: Color::from_rgb(0.0, 0.0, 0.0),
            window_size: UVec2::new(640, 480),
            multisampling: 16,

            fonts: FontManager::default(),
        }
    }

    pub fn register_font(mut self, name: &str, bytes: &[u8]) -> Self {
        self.fonts.register(name, bytes);
        self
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

        let window =
            Window::new_with_options(&self.title, options).expect("failed to create window");

        window.run_loop(self);
    }
}

impl WindowHandler for SpeedyApplication {
    fn on_draw(&mut self, helper: &mut WindowHelper, graphics: &mut Graphics2D) {
        let size = helper.get_size_pixels().into_f32();
        let window_size = Size::new(size.x, size.y);

        // Run the tree update loop
        self.root.update();

        // Triggers the layout logic for layout handlers
        let measure_ctx = MeasureContext::new(&self.fonts);
        let render_size = self.root.measure(&measure_ctx, window_size);
        let bounds = Bounds::new(Vec2::new(0.0, 0.0), render_size);

        graphics.clear_screen(self.background);

        // Run the render loop
        let mut ctx = RenderContext::new(graphics, &self.fonts);
        self.root.paint(&mut ctx, bounds);

        helper.request_redraw();
    }
}
