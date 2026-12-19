use crate::{
    context::{MeasureContext, RenderContext},
    elements::Element,
    layout::{Bounds, EdgeInsets, Size, Vec2},
};

pub struct Rect {
    child: Box<dyn Element>,
    padding: EdgeInsets,
}

impl Rect {
    pub fn child(mut self, child: Box<dyn Element>) -> Self {
        self.child = child;
        self
    }

    pub fn padding(mut self, pad: impl Into<EdgeInsets>) -> Self {
        self.padding = pad.into();
        self
    }

    fn available_size(&self, size: Size) -> Size {
        Size::new(
            size.width - self.padding.horizontal(),
            size.height - self.padding.vertical(),
        )
    }
}

pub fn rect(child: Box<dyn Element>) -> Rect {
    Rect {
        child,
        padding: EdgeInsets::uniform(0.0),
    }
}

impl Element for Rect {
    fn measure(&mut self, ctx: &MeasureContext, size: Size) -> Size {
        let size = self.available_size(size);
        self.child.measure(ctx, size)
    }

    fn paint(&mut self, ctx: &mut RenderContext, bounds: Bounds) {
        let pos = Vec2::new(
            bounds.origin.x + self.padding.left,
            bounds.origin.y + self.padding.top,
        );
        let size = self.available_size(bounds.size);
        let bounds = Bounds::new(pos, size);

        self.child.paint(ctx, bounds)
    }
}
