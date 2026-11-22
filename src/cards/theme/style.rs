use super::*;
use crate::model::{Difficulty, Grade};

pub fn difficulty_color(difficulty: Difficulty) -> Color {
    match difficulty {
        Difficulty::Past => Color::rgb(83, 181, 226),
        Difficulty::Present => Color::rgb(90, 208, 122),
        Difficulty::Future => Color::rgb(193, 97, 226),
        Difficulty::Beyond => Color::rgb(226, 85, 92),
        Difficulty::Eternal => Color::rgb(154, 167, 196),
        Difficulty::Ins => Color::rgb(116, 136, 215),
    }
}

pub fn difficulty_deep(difficulty: Difficulty) -> Color {
    let base = difficulty_color(difficulty);
    Color::new(
        (base.r as u16 * 62 / 100) as u8,
        (base.g as u16 * 62 / 100) as u8,
        (base.b as u16 * 62 / 100) as u8,
        255,
    )
}

pub fn grade_color(grade: Grade) -> Color {
    match grade {
        Grade::Pm => Color::rgb(255, 226, 120),
        Grade::Ex => Color::rgb(226, 178, 84),
        Grade::Aa => Color::rgb(154, 216, 240),
        Grade::A => Color::rgb(127, 209, 138),
        Grade::B => Color::rgb(143, 168, 216),
        Grade::C => Color::rgb(201, 168, 143),
        Grade::D => Color::rgb(176, 176, 176),
        Grade::Fr => Color::rgb(190, 160, 255),
        Grade::ExPlus => Color::rgb(242, 201, 91),
    }
}

pub fn clear_color(clear_type: Option<i32>) -> Color {
    match clear_type.unwrap_or(-1) {
        3 => Color::rgb(255, 224, 130),
        2 => Color::rgb(160, 230, 200),
        1 => Color::rgb(150, 190, 255),
        0 => Color::rgb(200, 200, 210),
        _ => Color::rgb(150, 132, 132),
    }
}

pub fn chain() -> FontChain {
    FontChain::new(FONT_TEXT).with_fallbacks([
        FONT_FALLBACK,
        FONT_DISPLAY,
        FONT_NUMBER,
        FONT_LATIN,
        FONT_LIGHT,
        FONT_SCORE,
    ])
}

pub fn style(family: &str, size: u32, color: Color) -> TextStyle {
    TextStyle::new(family, size).with_color(color)
}

pub fn title_style(size: u32, color: Color) -> TextStyle {
    style(FONT_TITLE, size, color).with_weight(FontWeight::SemiBold)
}

pub fn body_style(size: u32, color: Color) -> TextStyle {
    style(FONT_BODY, size, color)
}

pub fn bold_style(size: u32, color: Color) -> TextStyle {
    style(FONT_BOLD, size, color).with_weight(FontWeight::Bold)
}

pub fn number_style(size: u32, color: Color) -> TextStyle {
    style(FONT_NUMBER, size, color)
}

pub fn narrow_style(size: u32, color: Color) -> TextStyle {
    style(FONT_NARROW, size, color)
}
