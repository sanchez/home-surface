use speedy2d::Graphics2D;

use crate::style::FontManager;

pub struct RenderContext<'a> {
    pub graphics: &'a mut Graphics2D,
    pub font: &'a FontManager,
}

impl<'a> RenderContext<'a> {
    pub fn new(graphics: &'a mut Graphics2D, font: &'a FontManager) -> Self {
        RenderContext { graphics, font }
    }
}

pub struct MeasureContext<'a> {
    pub font: &'a FontManager,
}

impl<'a> MeasureContext<'a> {
    pub fn new(font: &'a FontManager) -> Self {
        MeasureContext { font }
    }
}

mod rect;
mod text;
