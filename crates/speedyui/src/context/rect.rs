// use speedy2d::shape::Rectangle;
//
// use crate::{layout::Bounds, style::Color};
//
// use super::RenderContext;
//
// impl<'a> RenderContext<'a> {
//     pub fn draw_rect(&mut self, bounds: Bounds, color: Color) {
//         let rect = Rectangle::from_tuples(
//             (bounds.origin.x, bounds.origin.y),
//             (
//                 bounds.origin.x + bounds.size.width,
//                 bounds.origin.y + bounds.size.height,
//             ),
//         );
//         self.graphics.draw_rectangle(rect, color.into());
//     }
// }
