use speedy2d::{
    Graphics2D, Window,
    color::Color,
    font::{Font, TextLayout, TextOptions},
    window::{WindowHandler, WindowHelper},
};

pub struct SpeedyApplication {
    title: String,
    font: Font,
}

impl SpeedyApplication {
    pub fn new(title: &str) -> Self {
        let font_bytes =
            include_bytes!("../../../fonts/SourceSans/SourceSans3-VariableFont_wght.ttf");
        let font = Font::new(font_bytes).unwrap();

        SpeedyApplication {
            title: title.to_owned(),
            font,
        }
    }

    pub fn run(self) {
        let window = Window::new_centered(&self.title, (640, 480)).unwrap();

        window.run_loop(self)
    }
}

impl WindowHandler for SpeedyApplication {
    fn on_draw(&mut self, helper: &mut WindowHelper, graphics: &mut Graphics2D) {
        graphics.clear_screen(Color::from_rgb(0.8, 0.9, 1.0));
        graphics.draw_circle((100.0, 100.0), 75.0, Color::BLUE);

        let block = self
            .font
            .layout_text("Hello World", 32.0, TextOptions::new());
        graphics.draw_text((100.0, 100.0), Color::RED, &block);

        // Request that we draw another frame once this one has finished
        helper.request_redraw();
    }
}
