use crate::{
    context::MeasureContext,
    elements::Element,
    layout::{Bounds, Size},
};

pub trait Component {
    /// Update the component, if a re-render is required then return true
    fn update(&mut self) -> bool {
        false
    }

    fn render(&self) -> Box<dyn Element>;

    fn boxed(self) -> Box<dyn Element>
    where
        Self: Sized + 'static,
    {
        Box::new(ComponentElement::new(self))
    }
}

pub(crate) struct ComponentElement {
    component: Box<dyn Component>,
    rendered: Option<Box<dyn Element>>,
}

impl ComponentElement {
    pub fn new<C: Component + 'static>(component: C) -> Self {
        Self {
            component: Box::new(component),
            rendered: None,
        }
    }

    fn render(&mut self) -> &mut Box<dyn Element> {
        self.rendered.get_or_insert_with(|| self.component.render())
    }
}

impl Element for ComponentElement {
    fn update(&mut self) {
        if self.component.update() {
            self.rendered.take();
        }
    }

    fn measure(&mut self, ctx: &MeasureContext, size: Size) -> Size {
        self.render().measure(ctx, size)
    }

    fn paint(&mut self, ctx: &mut crate::context::RenderContext, bounds: Bounds) {
        self.render().paint(ctx, bounds)
    }
}
