use aurorix_render::skia_safe::Rect;
use aurorix_render::{CanvasKit, Color};

use crate::cards::theme;
use crate::domain::grade_asset;
use crate::model::Grade;

pub const CARD_PAD: f32 = 34.0;

pub const HEADER_HEIGHT: f32 = 132.0;

pub const FOOTER_HEIGHT: f32 = 54.0;

pub const TITLE_SIZE: u32 = 46;

pub const SUBTITLE_SIZE: u32 = 24;

pub const ROW_HEIGHT: f32 = 62.0;

pub const FOOTER_NOTE: &str = "Okamikko · Arcaea";

#[derive(Debug, Clone, Default)]
pub struct PlayerBadge {
    pub name: String,
    pub subtitle: String,
    pub ptt: Option<f64>,
    pub star: Option<u8>,
    pub avatar: Option<String>,
    pub banner: Option<String>,
    pub character: Option<String>,
    pub global_rank: Option<i32>,
    pub frame: Option<i32>,
}

impl PlayerBadge {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            ..Self::default()
        }
    }

    pub fn with_ptt(mut self, ptt: f64) -> Self {
        if ptt > 0.0 {
            self.ptt = Some(ptt);
        }
        self
    }

    pub fn with_star(mut self, star: i32) -> Self {
        if star > 0 {
            self.star = Some(star.min(12) as u8);
        }
        self
    }

    pub fn with_subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = subtitle.into();
        self
    }

    pub fn with_avatar(mut self, key: impl Into<String>) -> Self {
        let key = key.into();
        if !key.is_empty() {
            self.avatar = Some(key);
        }
        self
    }

    pub fn with_banner(mut self, key: impl Into<String>) -> Self {
        let key = key.into();
        if !key.is_empty() {
            self.banner = Some(key);
        }
        self
    }

    pub fn with_character(mut self, key: impl Into<String>) -> Self {
        let key = key.into();
        if !key.is_empty() {
            self.character = Some(key);
        }
        self
    }

    pub fn with_global_rank(mut self, rank: Option<i32>) -> Self {
        self.global_rank = rank.filter(|value| *value >= 1);
        self
    }

    pub fn with_frame(mut self, frame: Option<i32>) -> Self {
        self.frame = frame.filter(|value| *value >= 0);
        self
    }

    pub fn ptt_text(&self) -> String {
        match self.ptt {
            Some(value) => format!("{value:.2}"),
            None => String::from("--"),
        }
    }

    pub fn star_text(&self) -> String {
        stars(self.star)
    }
}

pub fn rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect::from_xywh(x, y, width.max(0.0), height.max(0.0))
}

pub fn stars(star: Option<u8>) -> String {
    match star.unwrap_or(0) {
        0 => String::new(),
        level => "★".repeat(level.min(12) as usize),
    }
}

pub fn number(value: f64, digits: usize) -> String {
    format!("{value:.digits$}")
}

pub const GRADE_INK_MUTED: Color = Color::new(0xCB, 0xD5, 0xE1, 0xFF);

pub fn grade_badge(kit: &CanvasKit<'_>, cx: f32, cy: f32, ink_height: f32, grade: Option<Grade>) {
    if let Some(grade) = grade {
        if crate::cards::sketch::paste_sprite(kit, grade_asset(grade), cx, cy, ink_height) {
            return;
        }
    }
    let size = ink_height * 0.8;
    let style = theme::style(
        theme::FONT_NARROW_BOLD,
        size.round().max(1.0) as u32,
        GRADE_INK_MUTED,
    );
    crate::cards::sketch::text_center(
        kit,
        &style,
        "—",
        cx,
        cy + size * 0.36,
        GRADE_INK_MUTED,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_279() {
        assert_eq!(stars(None), "");
        assert_eq!(stars(Some(0)), "");
        assert_eq!(stars(Some(3)), "★★★");
        assert_eq!(stars(Some(200)).chars().count(), 12);
    }

    #[test]
    fn case_280() {
        let mut badge = PlayerBadge::new("Afkeru");
        assert_eq!(badge.ptt_text(), "--");
        badge = badge.with_ptt(12.345);
        assert_eq!(badge.ptt_text(), "12.35");
        let zero = PlayerBadge::new("Afkeru").with_ptt(0.0);
        assert_eq!(zero.ptt_text(), "--");
    }

    #[test]
    fn case_281() {
        let badge = PlayerBadge::new("x").with_star(0);
        assert_eq!(badge.star, None);
        let badge = PlayerBadge::new("x").with_star(99);
        assert_eq!(badge.star, Some(12));
    }

    #[test]
    fn case_282() {
        assert_eq!(number(1234.5678, 2), "1234.57");
        assert_eq!(number(0.0, 1), "0.0");
    }
}
