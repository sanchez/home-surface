use speedyui::elements::{Component, Element, hstack};

mod clock;
mod sensors;

#[derive(Default)]
pub struct HomeScreen {}

impl Component for HomeScreen {
    fn render(&self) -> Box<dyn speedyui::elements::Element> {
        let clock = clock::Clock::default();
        let sensors = sensors::Sensors::default();

        hstack().child(clock.boxed()).child(sensors.boxed()).boxed()
    }
}
