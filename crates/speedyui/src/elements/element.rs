use crate::{
    context::{MeasureContext, RenderContext},
    layout::{Bounds, Size},
};

pub trait Element {
    fn update(&mut self) {}
    fn measure(&mut self, ctx: &MeasureContext, size: Size) -> Size;
    fn paint(&mut self, ctx: &mut RenderContext, bounds: Bounds);

    fn boxed(self) -> Box<dyn Element>
    where
        Self: Sized + 'static,
    {
        Box::new(self)
    }
}
