use std::collections::HashMap;

use speedy2d::font::Font;

#[derive(Clone, Default)]
pub struct FontManager {
    fonts: HashMap<String, Font>,
}

impl FontManager {
    pub fn new() -> Self {
        Self {
            fonts: HashMap::new(),
        }
    }

    pub fn register(&mut self, name: &str, bytes: &[u8]) {
        self.fonts.insert(
            name.to_owned(),
            Font::new(bytes).expect("failed to parse font"),
        );
    }

    pub fn get(&self, name: &str) -> &Font {
        name.split(' ')
            .filter_map(|name| self.fonts.get(name))
            .next()
            .or_else(|| self.fonts.iter().next().map(|(_, font)| font))
            .expect("no fonts loaded in system")
    }
}
