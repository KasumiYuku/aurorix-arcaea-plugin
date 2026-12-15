use aurorix_render::skia_safe::Rect;
use aurorix_render::{CanvasKit, Color, FontWeight, TextStyle};

use crate::cards::pages::b50::B50Input;
use crate::cards::sketch;
use crate::cards::theme;

mod backdrop;
mod cards;
mod foot;
mod head;

pub const ID: &str = "glitch";

pub const SIZE: (i32, i32) = (2600, 2160);

pub const W: f32 = SIZE.0 as f32;

pub const H: f32 = SIZE.1 as f32;

pub const M: f32 = 80.0;

pub const BARS_H: f32 = 20.0;

pub const STATUS_TOP: f32 = 20.0;

pub const STATUS_H: f32 = 72.0;

pub const HEAD_BOTTOM: f32 = 400.0;

pub const ROWS_TOP: f32 = 460.0;

pub const COLS: usize = 5;

pub const ROWS: usize = 10;

pub const CARD_GAP: f32 = 14.0;

pub const CARD_H: f32 = 145.6;

pub const PITCH: f32 = CARD_H + CARD_GAP;

pub const CARD_W: f32 = (W - M * 2.0 - CARD_GAP * (COLS as f32 - 1.0)) / COLS as f32;

pub const GRID_BOTTOM: f32 = ROWS_TOP + PITCH * ROWS as f32 - CARD_GAP;

pub const FOOT_RULE: f32 = GRID_BOTTOM + 12.0;

pub const FOOT_BASELINE: f32 = FOOT_RULE + 60.0;

pub const BG: Color = Color::rgb(0x0B, 0x0B, 0x0E);

pub const PANEL: Color = Color::rgb(0x11, 0x11, 0x16);

pub const CARD: Color = Color::rgb(0x0C, 0x0C, 0x12);

pub const WHITE: Color = Color::rgb(0xED, 0xED, 0xED);

pub const RED: Color = Color::rgb(0xFF, 0x2E, 0x4C);

pub const CYAN: Color = Color::rgb(0x00, 0xE5, 0xD8);

pub const YELLOW: Color = Color::rgb(0xF5, 0xE0, 0x00);

pub const DIM: Color = Color::new(0xED, 0xED, 0xED, 0xA0);

pub const FAINT: Color = Color::new(0xED, 0xED, 0xED, 0x8A);

pub const MID: Color = Color::new(0xED, 0xED, 0xED, 0xB0);

pub const LINE: Color = Color::new(0xED, 0xED, 0xED, 0x3D);

pub fn paint(kit: &CanvasKit<'_>, input: &B50Input) {
    let _scope = theme::enter(input.theme.clone());
    kit.fill_rect(area(0.0, 0.0, W, H), BG);
    backdrop::paint(kit);
    head::paint(kit, input);
    cards::paint(kit, input);
    foot::paint(kit, input);
    scanlines(kit);
}

pub fn area(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect::from_xywh(x, y, width.max(0.0), height.max(0.0))
}

pub fn bars(kit: &CanvasKit<'_>, top: f32, height: f32) {
    let palette = [
        WHITE,
        YELLOW,
        CYAN,
        Color::rgb(0x2B, 0xFF, 0x88),
        RED,
        Color::rgb(0xE0, 0x20, 0x40),
        Color::rgb(0x30, 0x60, 0xFF),
    ];
    let step = W / palette.len() as f32;
    for (index, ink) in palette.iter().enumerate() {
        let left = step * index as f32;
        let right = match index + 1 == palette.len() {
            true => W,
            false => step * (index + 1) as f32,
        };
        kit.fill_rect(area(left, top, right - left, height), *ink);
    }
}

pub fn patch(kit: &CanvasKit<'_>, key: &str, rect: Rect) {
    kit.fill_rect(rect, PANEL);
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
            aurorix_render::skia_safe::FilterMode::Linear,
        ),
        &aurorix_render::skia_safe::Paint::default(),
    );
    canvas.restore();
}

pub fn frame(kit: &CanvasKit<'_>, rect: Rect, ink: Color) {
    kit.fill_rect(area(rect.left(), rect.top(), rect.width(), 1.0), ink);
    kit.fill_rect(
        area(rect.left(), rect.bottom() - 1.0, rect.width(), 1.0),
        ink,
    );
    kit.fill_rect(area(rect.left(), rect.top(), 1.0, rect.height()), ink);
    kit.fill_rect(
        area(rect.right() - 1.0, rect.top(), 1.0, rect.height()),
        ink,
    );
}

pub fn rule(kit: &CanvasKit<'_>, x0: f32, x1: f32, y: f32, ink: Color) {
    kit.fill_rect(area(x0, y, x1 - x0, 1.0), ink);
}

pub fn mono(size: f32, ink: Color) -> TextStyle {
    sized(theme::FONT_DISPLAY, size, ink, FontWeight::Black)
}

pub fn text(size: f32, ink: Color) -> TextStyle {
    sized(theme::FONT_TEXT, size, ink, FontWeight::Normal)
}

fn sized(family: &str, size: f32, ink: Color, weight: FontWeight) -> TextStyle {
    theme::style(
        theme::family(family).as_str(),
        size.round().max(1.0) as u32,
        ink,
    )
    .with_weight(weight)
}

pub fn label(kit: &CanvasKit<'_>, value: &str, x: f32, baseline: f32) {
    let name = value.to_uppercase();
    sketch::text_spaced(kit, &mono(15.0, DIM), name.as_str(), x, baseline, DIM, 5.0);
}

pub fn split(kit: &CanvasKit<'_>, size: f32, value: &str, x: f32, baseline: f32, ink: Color) {
    let offset = (size * 0.02).max(1.5);
    let left = fade(RED, 0xB4);
    let right = fade(CYAN, 0xB4);
    sketch::text(kit, &mono(size, left), value, x - offset, baseline, left);
    sketch::text(kit, &mono(size, right), value, x + offset, baseline, right);
    sketch::text(kit, &mono(size, ink), value, x, baseline, ink);
}

pub fn fade(ink: Color, alpha: u8) -> Color {
    Color::new(ink.r, ink.g, ink.b, alpha)
}

pub fn clear_tag(clear: Option<i32>) -> &'static str {
    match clear {
        Some(3) | Some(6) => "PM",
        Some(2) => "FR",
        Some(5) => "HC",
        Some(4) => "EC",
        Some(1) => "NC",
        Some(0) => "TL",
        _ => "NA",
    }
}

pub fn is_pure(clear: Option<i32>) -> bool {
    matches!(clear, Some(3) | Some(6))
}

pub fn tag_ink(clear: Option<i32>) -> Color {
    match clear {
        Some(3) | Some(6) => WHITE,
        Some(2) => CYAN,
        Some(5) => DIM,
        Some(0) => RED,
        _ => FAINT,
    }
}

fn scanlines(kit: &CanvasKit<'_>) {
    let mut lines = Vec::with_capacity(H as usize / 4 + 1);
    let mut y = 0.0;
    while y < H {
        lines.push(area(0.0, y, W, 1.0));
        y += 4.0;
    }
    kit.fill_rects_batch(&lines, Color::new(0x00, 0x00, 0x00, 0x3D));
}
