use speedy2d::color::Color;
use speedyui::elements::{Component, Element, rect, text, vstack};

#[derive(Default)]
pub struct Clock {}

impl Component for Clock {
    fn update(&mut self) -> bool {
        // We want to have the clock component re-render every second
        true
    }

    fn render(&self) -> Box<dyn speedyui::elements::Element> {
        rect(
            vstack()
                .child(
                    text("Date Here")
                        .size(57.0)
                        .color(Color::from_rgb(1.0, 1.0, 1.0))
                        .boxed(),
                )
                .child(
                    text("Hello World")
                        .size(114.0)
                        .color(Color::from_rgb(1.0, 1.0, 1.0))
                        .boxed(),
                )
                .boxed(),
        )
        .padding(32.0)
        .boxed()
    }
}
