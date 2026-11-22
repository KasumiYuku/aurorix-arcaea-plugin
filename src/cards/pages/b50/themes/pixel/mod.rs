use aurorix_render::skia_safe::Rect;
use aurorix_render::{CanvasKit, Color, TextStyle};

use crate::cards::pages::b50::B50Input;
use crate::cards::sketch;
use crate::cards::theme;

mod backdrop;
mod cards;
mod foot;
mod head;

pub const ID: &str = "pixel";

pub const SIZE: (i32, i32) = (2600, 2160);

pub const W: f32 = SIZE.0 as f32;

pub const H: f32 = SIZE.1 as f32;

pub const M: f32 = 80.0;

pub const U: f32 = 4.0;

pub const INK: f32 = 2.0;

pub const TITLE_TOP: f32 = 56.0;

pub const TITLE_H: f32 = 72.0;

pub const PLATE_TOP: f32 = 132.0;

pub const PLATE_BOTTOM: f32 = 544.0;

pub const ROWS_TOP: f32 = 572.0;

pub const COLS: usize = 5;

pub const ROWS: usize = 10;

pub const CARD_GAP: f32 = 13.0;

pub const CARD_H: f32 = 138.0;

pub const PITCH: f32 = CARD_H + CARD_GAP;

pub const CARD_W: f32 = (W - M * 2.0 - CARD_GAP * (COLS as f32 - 1.0)) / COLS as f32;

pub const GRID_BOTTOM: f32 = ROWS_TOP + PITCH * ROWS as f32 - CARD_GAP;

pub const FOOT_RULE: f32 = GRID_BOTTOM + 12.0;

pub const FOOT_TOP: f32 = FOOT_RULE + 7.0;

pub const FOOT_H: f32 = 56.0;

pub const FOOT_BASELINE: f32 = FOOT_TOP + 38.0;

pub const BG: Color = Color::rgb(0x1B, 0x1B, 0x1D);

pub const BG_DEEP: Color = Color::rgb(0x14, 0x14, 0x16);

pub const BG_ALT: Color = Color::rgb(0x23, 0x23, 0x25);

pub const PANEL: Color = Color::rgb(0x2E, 0x2E, 0x31);

pub const CARD: Color = Color::rgb(0x29, 0x2A, 0x2C);

pub const HI: Color = Color::rgb(0x4A, 0x4A, 0x4E);

pub const LO: Color = Color::rgb(0x17, 0x17, 0x1A);

pub const SLOT: Color = Color::rgb(0x1F, 0x1F, 0x22);

pub const SLOT_HI: Color = Color::rgb(0x13, 0x13, 0x15);

pub const SLOT_LO: Color = Color::rgb(0x3A, 0x3A, 0x3E);

pub const EDGE: Color = Color::rgb(0x1E, 0x1E, 0x1F);

pub const TEXT: Color = Color::rgb(0xFF, 0xFF, 0xFF);

pub const MUTED: Color = Color::rgb(0xAA, 0xAA, 0xAA);

pub const FAINT: Color = Color::rgb(0x7A, 0x7A, 0x7C);

pub const GRASS: Color = Color::rgb(0x47, 0xA0, 0x36);

pub const ART_BG: Color = Color::rgb(0x33, 0x33, 0x36);

pub const INK_WHITE: Color = Color::rgb(0xFF, 0xFF, 0xFF);

pub const DEEP_INK: Color = Color::rgb(0x1B, 0x1B, 0x1D);

pub fn paint(kit: &CanvasKit<'_>, input: &B50Input) {
    let _scope = theme::enter(input.theme.clone());
    backdrop::paint(kit);
    head::paint(kit, input);
    cards::paint(kit, input);
    foot::paint(kit, input);
}

pub fn area(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect::from_xywh(x, y, width.max(0.0), height.max(0.0))
}

pub fn inset(rect: Rect, by: f32) -> Rect {
    area(
        rect.left() + by,
        rect.top() + by,
        rect.width() - by * 2.0,
        rect.height() - by * 2.0,
    )
}

pub fn bevel(kit: &CanvasKit<'_>, rect: Rect, fill: Color) {
    kit.fill_rect(rect, EDGE);
    let body = inset(rect, INK);
    kit.fill_rect(body, fill);
    kit.fill_rect(area(body.left(), body.top(), body.width(), U), HI);
    kit.fill_rect(area(body.left(), body.top(), U, body.height()), HI);
    kit.fill_rect(area(body.left(), body.bottom() - U, body.width(), U), LO);
    kit.fill_rect(area(body.right() - U, body.top(), U, body.height()), LO);
}

pub fn slot(kit: &CanvasKit<'_>, rect: Rect) {
    kit.fill_rect(rect, EDGE);
    let body = inset(rect, INK);
    kit.fill_rect(body, SLOT);
    kit.fill_rect(area(body.left(), body.top(), body.width(), U), SLOT_HI);
    kit.fill_rect(area(body.left(), body.top(), U, body.height()), SLOT_HI);
    kit.fill_rect(area(body.left(), body.bottom() - U, body.width(), U), SLOT_LO);
    kit.fill_rect(area(body.right() - U, body.top(), U, body.height()), SLOT_LO);
}

pub fn rule(kit: &CanvasKit<'_>, x0: f32, x1: f32, y: f32, ink: Color) {
    kit.fill_rect(area(x0, y, x1 - x0, INK), ink);
}

pub fn mono(size: f32, ink: Color) -> TextStyle {
    theme::style(
        theme::family(theme::FONT_DISPLAY).as_str(),
        size.round().max(1.0) as u32,
        ink,
    )
}

pub fn text(size: f32, ink: Color) -> TextStyle {
    theme::style(
        theme::family(theme::FONT_TEXT).as_str(),
        size.round().max(1.0) as u32,
        ink,
    )
}

pub fn patch(kit: &CanvasKit<'_>, key: &str, rect: Rect) {
    kit.fill_rect(rect, SLOT);
    let Ok(texture) = kit.asset(key) else {
        return;
    };
    let Some(image) = texture.image() else {
        return;
    };
    let source = aurorix_render::kit::cover_source_rect(image, rect);
    let canvas = kit.canvas();
    canvas.save();
    canvas.clip_rect(rect, aurorix_render::skia_safe::ClipOp::Intersect, true);
    canvas.draw_image_rect_with_sampling_options(
        image,
        Some((
            &source,
            aurorix_render::skia_safe::canvas::SrcRectConstraint::Fast,
        )),
        rect,
        aurorix_render::skia_safe::SamplingOptions::from(
            aurorix_render::skia_safe::FilterMode::Nearest,
        ),
        &aurorix_render::skia_safe::Paint::default(),
    );
    canvas.restore();
}

pub fn clear_tag(clear: Option<i32>) -> &'static str {
    match clear {
        Some(3) | Some(6) => "PM",
        Some(2) => "FR",
        Some(5) => "HC",
        Some(4) => "EC",
        Some(1) => "NC",
        Some(0) => "TL",
        _ => "--",
    }
}

pub fn tag_ink(clear: Option<i32>) -> Color {
    match clear {
        Some(3) | Some(6) => GRASS,
        Some(2) => Color::rgb(0x55, 0x55, 0xFF),
        Some(5) => Color::rgb(0x2C, 0xBA, 0xA8),
        Some(0) => Color::rgb(0xAA, 0x00, 0x00),
        _ => Color::rgb(0x55, 0x55, 0x55),
    }
}

pub fn centered(kit: &CanvasKit<'_>, style: &TextStyle, value: &str, cx: f32) -> f32 {
    cx - sketch::text_width(kit, style, value) / 2.0
}

pub fn shade(ink: Color) -> Color {
    Color::rgb(ink.r / 2, ink.g / 2, ink.b / 2)
}

pub fn badge(
    kit: &CanvasKit<'_>,
    style: &TextStyle,
    value: &str,
    x: f32,
    baseline: f32,
    plate: Color,
    ink: Color,
) -> f32 {
    let pad = 8.0;
    let size = style.size as f32;
    let (width, height, ascent) = match kit.measure(value, style) {
        Ok(found) => (found.width, found.height, found.baseline),
        Err(_) => (sketch::text_width(kit, style, value), size, size),
    };
    let pad_v = 4.0;
    let box_ = area(
        x,
        baseline - ascent - pad_v,
        width + pad * 2.0,
        height + pad_v * 2.0,
    );
    kit.fill_rect(box_, EDGE);
    kit.fill_rect(inset(box_, INK), plate);
    sketch::text(kit, style, value, x + pad, baseline + 1.0, ink);
    width + pad * 2.0
}

pub fn grass_block(kit: &CanvasKit<'_>, x: f32, y: f32, size: f32) {
    let cell = area(x, y, size, size);
    kit.fill_rect(cell, EDGE);
    let body = inset(cell, INK);
    kit.fill_rect(body, Color::rgb(0x6B, 0x4F, 0x33));
    kit.fill_rect(
        area(body.left(), body.top(), body.width(), body.height() * 0.34),
        GRASS,
    );
    kit.fill_rect(
        area(body.left(), body.top(), body.width(), body.height() * 0.12),
        Color::rgb(0x5C, 0xC0, 0x46),
    );
}

