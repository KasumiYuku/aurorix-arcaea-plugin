use aurorix_render::skia_safe::{Paint, PaintStyle, Point, Rect};
use aurorix_render::{CanvasKit, Color, TextStyle};

use crate::cards::pages::b50::B50Input;
use crate::cards::sketch;
use crate::cards::theme;

mod cards;
mod foot;
mod head;

pub const ID: &str = "construct";

pub const SCALE: f32 = 2.1667;

pub const SIZE: (i32, i32) = (2600, 2920);

pub const W: f32 = SIZE.0 as f32;

pub const H: f32 = SIZE.1 as f32;

pub const M: f32 = 72.0;

pub const RULE: f32 = 9.0;

pub const SHIFT: f32 = 9.0;

pub const BAR: f32 = 18.0;

pub const PAPER: Color = Color::rgb(0xF2, 0xE8, 0xD5);

pub const RED: Color = Color::rgb(0xCC, 0x00, 0x00);

pub const INK: Color = Color::rgb(0x1A, 0x1A, 0x1A);

pub const GOLD: Color = Color::rgb(0xD4, 0xA8, 0x43);

pub const OCHRE: Color = Color::rgb(0x8B, 0x45, 0x13);

pub const COLS: usize = 5;

pub const ROWS: usize = 10;

pub const GAP: f32 = 22.0;

pub const CARD_H: f32 = 186.0;

pub const PITCH: f32 = CARD_H + GAP;

pub const CARD_W: f32 = (W - M * 2.0 - GAP * (COLS as f32 - 1.0)) / COLS as f32;

pub const GRID_TOP: f32 = 720.0;

pub const GRID_BOTTOM: f32 = GRID_TOP + PITCH * ROWS as f32 - GAP;

pub const FOOT_TOP: f32 = GRID_BOTTOM + 44.0;

pub const FOOT_BASELINE: f32 = FOOT_TOP + 46.0;

pub fn paint(kit: &CanvasKit<'_>, input: &B50Input) {
    let _scope = theme::enter(input.theme.clone());
    kit.fill_rect(area(0.0, 0.0, W, H), PAPER);
    planes(kit);
    head::paint(kit, input);
    bar(kit, GRID_TOP - 40.0);
    cards::paint(kit, input);
    foot::paint(kit, input);
}

pub fn area(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect::from_xywh(x, y, width.max(0.0), height.max(0.0))
}

pub fn frame(kit: &CanvasKit<'_>, rect: Rect, ink: Color, thick: f32) {
    let mut paint = Paint::default();
    paint.set_anti_alias(false);
    paint.set_style(PaintStyle::Stroke);
    paint.set_stroke_width(thick);
    paint.set_color(ink.to_skia());
    kit.canvas().draw_rect(rect, &paint);
}

pub fn shadow(kit: &CanvasKit<'_>, rect: Rect, dx: f32, dy: f32) {
    kit.fill_rect(
        area(rect.left() + dx, rect.top() + dy, rect.width(), rect.height()),
        INK,
    );
}

pub fn block(kit: &CanvasKit<'_>, rect: Rect, ink: Color, degrees: f32, pivot: Point) {
    let canvas = kit.canvas();
    canvas.save();
    if degrees != 0.0 {
        canvas.rotate(degrees, Some(pivot));
    }
    canvas.skew((0.052, 0.0));
    kit.fill_rect(rect, ink);
    frame(kit, rect, INK, RULE);
    canvas.restore();
}

pub fn sheet(kit: &CanvasKit<'_>, rect: Rect, fill: Color) {
    shadow(kit, rect, SHIFT, SHIFT);
    kit.fill_rect(rect, fill);
    frame(kit, rect, INK, RULE);
}

pub fn bar(kit: &CanvasKit<'_>, y: f32) {
    kit.fill_rect(area(-40.0, y, W + 80.0, BAR), INK);
}

fn planes(kit: &CanvasKit<'_>) {
    block(
        kit,
        area(W * 0.68, -480.0, W * 0.5, 700.0),
        RED,
        -6.0,
        Point::new(W * 0.74, 60.0),
    );
    block(
        kit,
        area(-360.0, H - 420.0, 900.0, 620.0),
        RED,
        3.0,
        Point::new(0.0, H - 120.0),
    );
}

pub fn display(size: f32, ink: Color) -> TextStyle {
    sized(theme::FONT_DISPLAY, size, ink)
}

pub fn body(size: f32, ink: Color) -> TextStyle {
    sized(theme::FONT_TEXT, size, ink)
}

fn sized(family: &str, size: f32, ink: Color) -> TextStyle {
    theme::style(
        theme::family(family).as_str(),
        (size * SCALE).round().max(1.0) as u32,
        ink,
    )
}

pub fn label(kit: &CanvasKit<'_>, value: &str, x: f32, baseline: f32, ink: Color) {
    let upper = value.to_uppercase();
    sketch::text_spaced(kit, &body(16.0, ink), upper.as_str(), x, baseline, ink, 1.8);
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
