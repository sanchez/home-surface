use speedy2d::{
    color::Color,
    font::{FormattedTextBlock, TextLayout, TextOptions},
};

use crate::{
    context::{MeasureContext, RenderContext},
    elements::Element,
    layout::{Bounds, Size},
    style::FontManager,
};

pub struct Text {
    content: String,
    size: f32,
    color: Color,
    font: String,

    label: Option<FormattedTextBlock>,
}

impl Text {
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            size: 16.0,
            color: Color::from_rgb(1.0, 1.0, 1.0),
            font: String::new(),

            label: None,
        }
    }

    fn label(&mut self, font: &FontManager) -> &FormattedTextBlock {
        self.label.get_or_insert_with(|| {
            let font = font.get(&self.font);
            font.layout_text(&self.content, self.size, TextOptions::new())
                .to_owned()
        })
    }

    pub fn size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    pub fn font(mut self, font: &str) -> Self {
        self.font = font.to_owned();
        self
    }
}

pub fn text(content: impl Into<String>) -> Text {
    Text::new(content)
}

impl Element for Text {
    fn measure(&mut self, ctx: &MeasureContext, _size: Size) -> Size {
        let label = self.label(ctx.font);
        Size::new(label.width(), label.height())
    }

    fn paint(&mut self, ctx: &mut RenderContext, bounds: Bounds) {
        let color = self.color;
        let label = self.label(ctx.font);
        ctx.graphics.draw_text(bounds.origin, color, label);
    }
}
