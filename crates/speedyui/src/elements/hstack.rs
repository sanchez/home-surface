use crate::{
    context::{MeasureContext, RenderContext},
    elements::Element,
    layout::{Bounds, Size, Vec2},
};

#[derive(Default)]
pub struct HStack {
    children: Vec<Box<dyn Element>>,
    gap: f32,
    sizes: Vec<Size>,
}

impl HStack {
    pub fn child(mut self, child: Box<dyn Element>) -> Self {
        self.children.push(child);
        self
    }

    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }
}

pub fn hstack() -> HStack {
    HStack::default()
}

impl Element for HStack {
    fn measure(&mut self, ctx: &MeasureContext, size: Size) -> Size {
        let mut max_height: f32 = 0.0;
        let mut width = size.width;
        self.sizes.clear();

        for child in &mut self.children {
            let s = child.measure(ctx, Size::new(width, size.height));
            // Need to clamp the size to the remaining space to make sure children can't break out
            let s = Size::new(size.width.min(s.width), size.height.min(s.height));
            self.sizes.push(s);

            max_height = max_height.max(s.height);
            width = (width - s.width).max(0.0);
        }

        Size::new(size.width - width, max_height)
    }

    fn paint(&mut self, ctx: &mut RenderContext, bounds: Bounds) {
        let mut x = bounds.origin.x;

        for (child, size) in self.children.iter_mut().zip(self.sizes.iter()) {
            let pos = Vec2::new(x, bounds.origin.y);
            let bounds = Bounds::new(pos, *size);
            child.paint(ctx, bounds);

            x += size.width;
        }
    }
}
