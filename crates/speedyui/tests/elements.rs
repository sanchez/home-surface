//! Integration tests verifying that layout "calculates correctly".

use speedy2d::color::Color;
use speedy2d::font::Font;
use speedyui::{Align, Element, Size, SizeConstraint, col, dynamic, rect, text};

fn font() -> Font {
    let bytes = include_bytes!("../../../fonts/SourceSans/SourceSans3-VariableFont_wght.ttf");
    Font::new(bytes).expect("failed to load font")
}

const LOOSE: SizeConstraint = SizeConstraint {
    min: Size::ZERO,
    max: Size {
        width: 1000.0,
        height: 1000.0,
    },
};

#[test]
fn text_measures_to_content() {
    let font = font();
    let mut element = text("Hello").size(20.0);
    let size = element.measure(&font, LOOSE);
    assert!(size.width > 0.0);
    assert!(size.height > 0.0);
}

#[test]
fn wrapped_text_respects_wrap_width() {
    let font = font();
    let mut element = text("many words that should wrap").size(16.0).wrap(120.0);
    let size = element.measure(&font, LOOSE);
    assert!(size.width <= 120.0, "wrapped width was {}", size.width);
    assert!(size.height > 0.0);
}

#[test]
fn rect_hugs_child_plus_padding() {
    let font = font();
    let mut child = text("Hi").size(16.0);
    let child_size = child.measure(&font, LOOSE);

    let mut boxed = rect(Color::BLACK).p(12.0).child(text("Hi").size(16.0));
    let size = boxed.measure(&font, LOOSE);

    assert!((size.width - (child_size.width + 24.0)).abs() < 1.0);
    assert!((size.height - (child_size.height + 24.0)).abs() < 1.0);
}

#[test]
fn column_hugs_children() {
    let font = font();
    let mut a = text("A").size(16.0);
    let mut b = text("BBBB").size(16.0);
    let size_a = a.measure(&font, LOOSE);
    let size_b = b.measure(&font, LOOSE);

    let mut column = col().gap(5.0).children([text("A").size(16.0), text("BBBB").size(16.0)]);
    let size = column.measure(&font, LOOSE);

    // Height = sum of child heights + gap.
    assert!((size.height - (size_a.height + size_b.height + 5.0)).abs() < 1.0);
    // Width = widest child.
    assert!((size.width - size_b.width).abs() < 1.0);
}

#[test]
fn fill_stack_expands_to_constraints() {
    let font = font();
    let mut stack = col().fill().child(text("x").size(16.0));
    let size = stack.measure(&font, SizeConstraint::loose(Size::new(640.0, 480.0)));
    assert_eq!(size, Size::new(640.0, 480.0));
}

#[test]
fn align_is_reused_in_measure_and_paint_order() {
    // `Align` is Copy and freely usable in builders; this just guards against
    // accidental regressions in the public API shape.
    let _ = col().align(Align::Center).justify(speedyui::Justify::Center);
}

#[test]
fn dynamic_rerenders_each_measure() {
    use std::cell::Cell;
    use std::rc::Rc;

    let font = font();
    let calls = Rc::new(Cell::new(0));
    let counter = calls.clone();

    let mut element = dynamic(move || {
        counter.set(counter.get() + 1);
        text("x")
    });

    element.measure(&font, LOOSE);
    element.measure(&font, LOOSE);

    assert_eq!(calls.get(), 2);
}
