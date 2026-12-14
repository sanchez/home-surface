//! A home-surface demo: a 24-hour clock on the left, and a 2×4 grid of
//! smart-home sensor widgets on the right.

use chrono::Local;
use speedyui::prelude::*;

mod update;

// Palette ---------------------------------------------------------------
const BG: Color = Color::from_rgb(0.055, 0.065, 0.085);
const CARD: Color = Color::from_rgb(0.105, 0.115, 0.145);

const PRIMARY: Color = Color::from_rgb(0.93, 0.94, 0.96);
const SECONDARY: Color = Color::from_rgb(0.58, 0.61, 0.66);
const TERTIARY: Color = Color::from_rgb(0.43, 0.46, 0.52);

const ACCENT_WEATHER: Color = Color::from_rgb(0.72, 0.78, 0.88);
const ACCENT_AMBER: Color = Color::from_rgb(0.95, 0.60, 0.25);
const ACCENT_ORANGE: Color = Color::from_rgb(0.95, 0.72, 0.40);
const ACCENT_BLUE: Color = Color::from_rgb(0.35, 0.62, 0.95);
const ACCENT_GREEN: Color = Color::from_rgb(0.35, 0.80, 0.55);
const ACCENT_TEAL: Color = Color::from_rgb(0.35, 0.80, 0.78);
const ACCENT_YELLOW: Color = Color::from_rgb(0.90, 0.76, 0.35);
const ACCENT_PURPLE: Color = Color::from_rgb(0.70, 0.55, 0.90);

/// Scales a color toward black by `factor` (0..1).
fn dim(color: Color, factor: f32) -> Color {
    Color::from_rgba(color.r() * factor, color.g() * factor, color.b() * factor, color.a())
}

/// A reusable smart-home sensor widget: a rounded card with a gradient border,
/// a small title, and a large accent-colored value (plus an optional unit).
struct Sensor {
    title: &'static str,
    value: String,
    unit: &'static str,
    accent: Color,
}

impl Sensor {
    fn new(title: &'static str, value: String, unit: &'static str, accent: Color) -> Self {
        Sensor {
            title,
            value,
            unit,
            accent,
        }
    }
}

impl Component for Sensor {
    fn render(&self) -> Box<dyn Element> {
        let value_row = if self.unit.is_empty() {
            row().child(text(self.value.clone()).size(34.0).color(self.accent))
        } else {
            row()
                .gap(8.0)
                .align(Align::End)
                .child(text(self.value.clone()).size(34.0).color(self.accent))
                .child(text(self.unit).size(16.0).color(SECONDARY))
        };

        rect(CARD)
            .rounded(18.0)
            .border_gradient(
                2.0,
                Gradient::diagonal(self.accent, dim(self.accent, 0.3)),
            )
            .padding(20.0)
            .width(Sizing::Fixed(300.0))
            .child(
                col()
                    .gap(10.0)
                    .child(text(self.title).size(15.0).tracking(1.0).color(TERTIARY))
                    .child(value_row),
            )
            .into()
    }
}

/// A fake sensor signal: a sine wave centered on `base`.
struct Signal {
    base: f32,
    amplitude: f32,
    period_secs: f32,
    phase: f32,
}

impl Signal {
    fn new(base: f32, amplitude: f32, period_secs: f32, phase: f32) -> Self {
        Signal {
            base,
            amplitude,
            period_secs,
            phase,
        }
    }

    /// Samples the signal at the current time.
    fn sample(&self) -> f32 {
        let t = Local::now().timestamp_millis() as f32 / 1000.0;
        self.base
            + self.amplitude
                * ((t * std::f32::consts::TAU / self.period_secs) + self.phase).sin()
    }
}

/// The big 24-hour clock, updated every frame.
fn clock() -> Box<dyn Element> {
    dynamic(|| {
        let now = Local::now();
        col()
            .gap(8.0)
            .child(text("LOCAL TIME").size(15.0).tracking(2.0).color(TERTIARY))
            .child(
                text(now.format("%H:%M:%S").to_string())
                    .size(128.0)
                    .color(PRIMARY),
            )
            .child(
                text(now.format("%A, %d %B").to_string())
                    .size(24.0)
                    .color(SECONDARY),
            )
    })
    .into()
}

/// A static sensor card.
fn sensor(title: &'static str, value: String, unit: &'static str, accent: Color) -> Box<dyn Element> {
    Sensor::new(title, value, unit, accent).into()
}

/// A live sensor card, re-rendered every frame with a fake reading.
fn live(
    title: &'static str,
    signal: Signal,
    unit: &'static str,
    decimals: usize,
    accent: Color,
) -> Box<dyn Element> {
    dynamic(move || {
        Sensor::new(
            title,
            format!("{:.*}", decimals, signal.sample()),
            unit,
            accent,
        )
    })
    .into()
}

/// The smart-home widgets: a 2×4 grid.
fn widgets() -> Box<dyn Element> {
    col()
        .gap(16.0)
        .child(
            row()
                .gap(16.0)
                .child(sensor("Weather", "Cloudy".into(), "", ACCENT_WEATHER))
                .child(live(
                    "Outdoor",
                    Signal::new(14.0, 2.0, 90.0, 1.0),
                    "°C",
                    1,
                    ACCENT_AMBER,
                )),
        )
        .child(
            row()
                .gap(16.0)
                .child(live(
                    "Indoor",
                    Signal::new(21.0, 1.5, 75.0, 2.0),
                    "°C",
                    1,
                    ACCENT_ORANGE,
                ))
                .child(live(
                    "Humidity",
                    Signal::new(48.0, 3.0, 120.0, 3.0),
                    "%",
                    0,
                    ACCENT_BLUE,
                )),
        )
        .child(
            row()
                .gap(16.0)
                .child(live(
                    "Air quality",
                    Signal::new(12.0, 4.0, 150.0, 4.0),
                    "AQI",
                    0,
                    ACCENT_GREEN,
                ))
                .child(live(
                    "CO2",
                    Signal::new(620.0, 40.0, 180.0, 5.0),
                    "ppm",
                    0,
                    ACCENT_TEAL,
                )),
        )
        .child(
            row()
                .gap(16.0)
                .child(live(
                    "Energy",
                    Signal::new(1.2, 0.4, 45.0, 6.0),
                    "kW",
                    2,
                    ACCENT_YELLOW,
                ))
                .child(live(
                    "UV index",
                    Signal::new(5.0, 2.0, 200.0, 7.0),
                    "",
                    0,
                    ACCENT_PURPLE,
                )),
        )
        .into()
}

fn main() {
    // Start the periodic self-update check in the background.
    update::spawn_update_checker();

    let root = rect(BG)
        .fill()
        .padding(48.0)
        .child(
            row()
                .fill()
                .align(Align::Center)
                .justify(Justify::SpaceBetween)
                .child(clock())
                .child(widgets()),
        );

    SpeedyApplication::new("Home Surface", root)
        .window_size((1600, 900))
        .multisampling(16)
        .run();
}
