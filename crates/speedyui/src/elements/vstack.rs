use crate::{
    context::{MeasureContext, RenderContext},
    elements::Element,
    layout::{Bounds, Size, Vec2},
};

#[derive(Default)]
pub struct VStack {
    children: Vec<Box<dyn Element>>,
    gap: f32,
    sizes: Vec<Size>,
}

impl VStack {
    pub fn child(mut self, child: Box<dyn Element>) -> Self {
        self.children.push(child);
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }
}

pub fn vstack() -> VStack {
    VStack::default()
}

impl Element for VStack {
    fn measure(&mut self, ctx: &MeasureContext, size: Size) -> Size {
        let mut max_width: f32 = 0.0;
        let mut height = size.height;
        self.sizes.clear();

        for child in &mut self.children {
            let s = child.measure(ctx, Size::new(size.width, height));
            // Need to clamp the size to the remaining space to make sure children can't break out
            let s = Size::new(size.width.min(s.width), size.height.min(s.height));
            self.sizes.push(s);

            max_width = max_width.max(s.width);
            height = (height - s.height).max(0.0);
        }

        Size::new(max_width, size.height - height)
    }

    fn paint(&mut self, ctx: &mut RenderContext, bounds: Bounds) {
        let mut y = bounds.origin.y;

        for (child, size) in self.children.iter_mut().zip(self.sizes.iter()) {
            let pos = Vec2::new(bounds.origin.x, y);
            let bounds = Bounds::new(pos, *size);
            child.paint(ctx, bounds);

            y += size.height;
        }
    }
}
