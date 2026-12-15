use aurorix_render::skia_safe::Rect;
use aurorix_render::{CanvasKit, Color, TextStyle};

use crate::cards::pages::b50::B50Input;
use crate::cards::{sketch, theme};

mod foot;
mod grid;
mod head;

pub const ID: &str = "html";

pub const SIZE: (i32, i32) = (2600, 3048);

pub const W: f32 = SIZE.0 as f32;

pub const H: f32 = SIZE.1 as f32;

pub const M: f32 = 88.0;

pub const CONTENT_W: f32 = W - M * 2.0;

pub const COLS: usize = 5;

pub const ROWS: usize = 10;

pub const SLOTS: usize = COLS * ROWS;

pub const CELL_W: f32 = CONTENT_W / COLS as f32;

pub const CELL_H: f32 = 245.0;

pub const GRID_Y0: f32 = 410.0;

pub const GRID_BOTTOM: f32 = GRID_Y0 + CELL_H * ROWS as f32;

pub const FOOT_RULE: f32 = GRID_BOTTOM + 40.0;

pub const FOOT_BASE: f32 = FOOT_RULE + 56.0;

pub const PAPER: Color = Color::rgb(0xFF, 0xFF, 0xFF);

pub const INK: Color = Color::rgb(0x00, 0x00, 0x00);

pub const LINK: Color = Color::rgb(0x00, 0x00, 0xEE);

pub const GREEN: Color = Color::rgb(0x00, 0x80, 0x00);

pub const EDGE: Color = Color::rgb(0x80, 0x80, 0x80);

pub const BEVEL: Color = Color::rgb(0xDF, 0xDF, 0xDF);

pub const HEAD_CELL: Color = Color::rgb(0xC0, 0xC0, 0xC0);

pub const FAINT: Color = Color::rgb(0xA0, 0xA0, 0xA0);

pub const STRIPE: Color = Color::rgb(0xEE, 0xEE, 0xEE);

pub const PAGE: Color = Color::rgb(0xC0, 0xC0, 0xC0);

pub const GAP: f32 = 6.0;

pub const BORDER: f32 = 3.0;

pub const AVATAR_R: f32 = 78.0;

pub const AVATAR_CX: f32 = M + 92.0;

pub const AVATAR_CY: f32 = 188.0;

pub const TEXT_X: f32 = M + 242.0;

pub const NAME_BASE: f32 = 152.0;

pub const KICKER_BASE: f32 = 208.0;

pub const STAT_TOP: f32 = 236.0;

pub const STAT_H: f32 = 72.0;

pub const STAT_SIZE: f32 = 26.0;

pub const STAT_LABEL_SIZE: f32 = 18.0;

pub const HEAD_RULE: f32 = 356.0;

pub const NAME_SIZE: f32 = 66.0;

pub const KICKER_SIZE: f32 = 30.0;

pub const FOOT_SIZE: f32 = 26.0;

pub const CHARACTER_KEY: &str = "characters/对立_tairitsu_1u.png";

pub const CHARACTER_TOP: f32 = 0.0;

pub const CHARACTER_BOTTOM: f32 = HEAD_RULE - 26.0;

pub const CHARACTER_HEIGHT: f32 = CHARACTER_BOTTOM - CHARACTER_TOP;

pub const CHARACTER_RESERVE: f32 = 248.0;

pub const PAD: f32 = 14.0;

pub const JACKET: f32 = 160.0;

pub const JACKET_X: f32 = PAD;

pub const JACKET_Y: f32 = (CELL_H - JACKET) / 2.0;

pub const JACKET_TEXT_X: f32 = JACKET_X + JACKET + 20.0;

pub const JACKET_TEXT_R: f32 = 16.0;

pub const RANK_SIZE: f32 = 21.0;

pub const DIFF_SIZE: f32 = 19.0;

pub const RATE_SIZE: f32 = 19.0;

pub const GRADE_SIZE: f32 = 18.0;

pub const JUDGE_SIZE: f32 = 21.0;

pub const CARD_TITLE_SIZE: f32 = 26.0;

pub const CARD_SCORE_SIZE: f32 = 30.0;

pub const CARD_LINE_TOP: f32 = 48.0;

pub const CARD_LINE_TITLE: f32 = 98.0;

pub const CARD_LINE_SCORE: f32 = 148.0;

pub const CARD_LINE_BOTTOM: f32 = 198.0;

pub fn paint(kit: &CanvasKit<'_>, input: &B50Input) {
    let _scope = theme::enter(input.theme.clone());
    kit.fill_rect(area(0.0, 0.0, W, H), PAGE);
    head::paint(kit, input);
    grid::paint(kit, input);
    foot::paint(kit, input);
}

pub fn area(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect::from_xywh(x, y, width.max(0.0), height.max(0.0))
}

pub fn band(kit: &CanvasKit<'_>, x: f32, y: f32, width: f32, height: f32, ink: Color) {
    kit.fill_rect(area(x, y, width, height), ink);
}

pub fn serif(size: f32, ink: Color) -> TextStyle {
    TextStyle::new(
        theme::family(theme::FONT_DISPLAY).as_str(),
        size.round().max(1.0) as u32,
    )
    .with_color(ink)
}

pub fn body(size: f32, ink: Color) -> TextStyle {
    TextStyle::new(
        theme::family(theme::FONT_TEXT).as_str(),
        size.round().max(1.0) as u32,
    )
    .with_color(ink)
}

pub fn mono(size: f32, ink: Color) -> TextStyle {
    TextStyle::new(
        theme::family(theme::FONT_TYPEWRITER).as_str(),
        size.round().max(1.0) as u32,
    )
    .with_color(ink)
}

pub fn rule(kit: &CanvasKit<'_>, x: f32, y: f32, width: f32) {
    band(kit, x, y, width, BORDER, EDGE);
    band(kit, x, y + BORDER, width, BORDER, BEVEL);
}

pub fn picture(kit: &CanvasKit<'_>, key: Option<&str>, x: f32, y: f32, size: f32) {
    let box_area = area(x, y, size, size);
    sketch::fill_round(kit, box_area, 0.0, FAINT);
    if let Some(key) = key {
        sketch::paste_cover_round(kit, key, box_area, 0.0, FAINT);
    }
    band(kit, x - BORDER, y - BORDER, size + BORDER * 2.0, BORDER, INK);
    band(kit, x - BORDER, y + size, size + BORDER * 2.0, BORDER, INK);
    band(kit, x - BORDER, y - BORDER, BORDER, size + BORDER * 2.0, INK);
    band(kit, x + size, y - BORDER, BORDER, size + BORDER * 2.0, INK);
}

pub fn link(kit: &CanvasKit<'_>, size: f32, value: &str, x: f32, baseline: f32, room: f32) {
    let style = body(size, LINK);
    let text = sketch::ellipsize(kit, &style, value, room);
    let width = sketch::text_width(kit, &style, text.as_str());
    sketch::text(kit, &style, text.as_str(), x, baseline, LINK);
    band(kit, x, baseline + 7.0, width, BORDER, LINK);
}
