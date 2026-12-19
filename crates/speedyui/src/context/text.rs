// use speedy2d::font::{TextLayout, TextOptions};
//
// use crate::{context::RenderContext, layout::Vec2, style::Color};
//
// #[derive(Clone, Copy, PartialEq)]
// pub struct TextOptions {
//     position: Vec2,
//     color: Color,
//     size: f32,
// }
//
// impl<'a> RenderContext<'a> {
//     pub fn draw_text(&mut self, content: &str, options: &TextOptions) {
//         let font = self.font.get_font(options.font);
//
//         let label = font
//             .font
//             .layout_text(content, options.size, TextOptions::new());
//         self.graphics
//             .draw_text(options.position, options.color, &label);
//     }
// }
