use speedyui::elements::{Component, Element, rect, text, vstack};

#[derive(Default)]
pub struct Sensors {}

impl Component for Sensors {
    fn render(&self) -> Box<dyn Element> {
        rect(vstack().child(text("Sensors Here").boxed()).boxed())
            .padding(32.0)
            .boxed()
    }
}
