// /// Fills a rectangle with the given gradient.
// pub fn draw_rect_gradient(&mut self, bounds: Bounds, gradient: Gradient) {
//     let tl = bounds.origin;
//     let br = Vec2::new(
//         bounds.origin.x + bounds.size.width,
//         bounds.origin.y + bounds.size.height,
//     );
//     let tr = Vec2::new(br.x, tl.y);
//     let bl = Vec2::new(tl.x, br.y);
//
//     self.graphics.draw_quad_four_color(
//         [tl, tr, br, bl],
//         [
//             gradient_color_at(&gradient, bounds, tl),
//             gradient_color_at(&gradient, bounds, tr),
//             gradient_color_at(&gradient, bounds, br),
//             gradient_color_at(&gradient, bounds, bl),
//         ],
//     );
// }

/// Fills a rounded rectangle with the given color.
pub fn draw_rounded_rect(&mut self, bounds: Bounds, radius: f32, color: Color) {
    let round_rect = RoundedRectangle::from_tuples(
        (bounds.origin.x, bounds.origin.y),
        (
            bounds.origin.x + bounds.size.width,
            bounds.origin.y + bounds.size.height,
        ),
        radius,
    );
    self.graphics.draw_rounded_rectangle(round_rect, color);
}

// /// Fills a rounded rectangle with the given gradient.
// ///
// /// This reconstructs the rounded rectangle from quads, triangles, and
// /// circle sections, assigning each vertex its gradient color.
// pub fn draw_rounded_rect_gradient(&mut self, bounds: Bounds, radius: f32, gradient: Gradient) {
//     let tl = bounds.origin;
//     let br = Vec2::new(
//         bounds.origin.x + bounds.size.width,
//         bounds.origin.y + bounds.size.height,
//     );
//     let tr = Vec2::new(br.x, tl.y);
//     let bl = Vec2::new(tl.x, br.y);
//     let r = radius;
//     let color = |p: Vec2| gradient_color_at(&gradient, bounds, p);
//
//     // Middle quad (taller, between the corner radii).
//     self.graphics.draw_quad_four_color(
//         [
//             Vec2::new(tl.x + r, tl.y),
//             Vec2::new(tr.x - r, tl.y),
//             Vec2::new(br.x - r, br.y),
//             Vec2::new(bl.x + r, br.y),
//         ],
//         [
//             color(Vec2::new(tl.x + r, tl.y)),
//             color(Vec2::new(tr.x - r, tl.y)),
//             color(Vec2::new(br.x - r, br.y)),
//             color(Vec2::new(bl.x + r, br.y)),
//         ],
//     );
//
//     // Left quad.
//     self.graphics.draw_quad_four_color(
//         [
//             Vec2::new(tl.x, tl.y + r),
//             Vec2::new(tl.x + r, tl.y + r),
//             Vec2::new(tl.x + r, br.y - r),
//             Vec2::new(tl.x, br.y - r),
//         ],
//         [
//             color(Vec2::new(tl.x, tl.y + r)),
//             color(Vec2::new(tl.x + r, tl.y + r)),
//             color(Vec2::new(tl.x + r, br.y - r)),
//             color(Vec2::new(tl.x, br.y - r)),
//         ],
//     );
//
//     // Right quad.
//     self.graphics.draw_quad_four_color(
//         [
//             Vec2::new(br.x, tl.y + r),
//             Vec2::new(br.x - r, tl.y + r),
//             Vec2::new(br.x - r, br.y - r),
//             Vec2::new(br.x, br.y - r),
//         ],
//         [
//             color(Vec2::new(br.x, tl.y + r)),
//             color(Vec2::new(br.x - r, tl.y + r)),
//             color(Vec2::new(br.x - r, br.y - r)),
//             color(Vec2::new(br.x, br.y - r)),
//         ],
//     );
//
//     // Corner triangles.
//     let triangles: [[Vec2; 3]; 4] = [
//         [
//             Vec2::new(tl.x + r, tl.y),
//             Vec2::new(tl.x + r, tl.y + r),
//             Vec2::new(tl.x, tl.y + r),
//         ],
//         [
//             Vec2::new(tr.x - r, tl.y),
//             Vec2::new(tr.x - r, tl.y + r),
//             Vec2::new(tr.x, tl.y + r),
//         ],
//         [
//             Vec2::new(bl.x + r, br.y),
//             Vec2::new(bl.x, br.y - r),
//             Vec2::new(bl.x + r, br.y - r),
//         ],
//         [
//             Vec2::new(br.x - r, br.y),
//             Vec2::new(br.x - r, br.y - r),
//             Vec2::new(br.x, br.y - r),
//         ],
//     ];
//     for tri in triangles {
//         self.graphics
//             .draw_triangle_three_color(tri, [color(tri[0]), color(tri[1]), color(tri[2])]);
//     }
//
//     // Rounded corners (circle sections).
//     self.graphics.draw_circle_section_triangular_three_color(
//         [Vec2::new(tr.x - r, tl.y), tr, Vec2::new(tr.x, tl.y + r)],
//         [
//             color(Vec2::new(tr.x - r, tl.y)),
//             color(tr),
//             color(Vec2::new(tr.x, tl.y + r)),
//         ],
//         [
//             Vec2::new(0.0, 1.0),
//             Vec2::new(1.0, 1.0),
//             Vec2::new(1.0, 0.0),
//         ],
//     );
//     self.graphics.draw_circle_section_triangular_three_color(
//         [Vec2::new(tl.x, tl.y + r), tl, Vec2::new(tl.x + r, tl.y)],
//         [
//             color(Vec2::new(tl.x, tl.y + r)),
//             color(tl),
//             color(Vec2::new(tl.x + r, tl.y)),
//         ],
//         [
//             Vec2::new(-1.0, 0.0),
//             Vec2::new(-1.0, 1.0),
//             Vec2::new(0.0, 1.0),
//         ],
//     );
//     self.graphics.draw_circle_section_triangular_three_color(
//         [Vec2::new(bl.x + r, br.y), bl, Vec2::new(bl.x, br.y - r)],
//         [
//             color(Vec2::new(bl.x + r, br.y)),
//             color(bl),
//             color(Vec2::new(bl.x, br.y - r)),
//         ],
//         [
//             Vec2::new(0.0, -1.0),
//             Vec2::new(-1.0, -1.0),
//             Vec2::new(-1.0, 0.0),
//         ],
//     );
//     self.graphics.draw_circle_section_triangular_three_color(
//         [Vec2::new(br.x, br.y - r), br, Vec2::new(br.x - r, br.y)],
//         [
//             color(Vec2::new(br.x, br.y - r)),
//             color(br),
//             color(Vec2::new(br.x - r, br.y)),
//         ],
//         [
//             Vec2::new(1.0, 0.0),
//             Vec2::new(1.0, -1.0),
//             Vec2::new(0.0, -1.0),
//         ],
//     );
// }

/// Draws a block of text at the given position.
pub fn draw_text(&mut self, position: Vec2, color: Color, block: &FormattedTextBlock) {
    self.graphics.draw_text(position, color, block);
}

// /// Fills a circle with the given color.
// pub fn draw_circle(&mut self, center: Vec2, radius: f32, color: Color) {
//     self.graphics.draw_circle(center, radius, color);
// }
// }
