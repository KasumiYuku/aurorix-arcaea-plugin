use super::*;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    pub panel: Color,
    pub panel_alt: Color,
    pub slot: Color,
    pub stripe: Color,
    pub text: Color,
    pub muted: Color,
    pub accent: Color,
    pub divider: Color,
}

impl Palette {
    pub const OFFICIAL: Palette = Palette {
        panel: Color::new(18, 22, 38, 214),
        panel_alt: Color::new(30, 36, 58, 196),
        slot: Color::new(28, 33, 52, 168),
        stripe: Color::new(255, 255, 255, 18),
        text: Color::rgb(240, 244, 255),
        muted: Color::rgb(158, 168, 196),
        accent: Color::rgb(120, 208, 255),
        divider: Color::new(255, 255, 255, 26),
    };
}
