use aurorix_render::skia_safe::{
    canvas::SrcRectConstraint, Canvas, ClipOp, FilterMode, Paint, Rect, SamplingOptions,
};
use aurorix_render::{CanvasKit, Color, FontWeight, TextStyle};

use crate::cards::pages::b50::B50Input;
use crate::cards::sketch;
use crate::cards::theme;

mod foot;
mod grid;
mod head;

pub const ID: &str = "opart";

pub const SIZE: (i32, i32) = (2600, 3048);

pub const W: f32 = SIZE.0 as f32;

pub const H: f32 = SIZE.1 as f32;

pub const M: f32 = 100.0;

pub const LINE: f32 = 4.0;

pub const HEAD_BOTTOM: f32 = 580.0;

pub const GRID_TOP: f32 = 692.0;

pub const GRID_BOTTOM: f32 = 2872.0;

pub const FOOT_BASELINE: f32 = 2942.0;

pub const BLACK: Color = Color::rgb(0x00, 0x00, 0x00);

pub const WHITE: Color = Color::rgb(0xFF, 0xFF, 0xFF);

pub const RED: Color = Color::rgb(0xFF, 0x33, 0x00);

pub const BLUE: Color = Color::rgb(0x00, 0x66, 0xFF);

pub fn paint(kit: &CanvasKit<'_>, input: &B50Input) {
    let _scope = theme::enter(input.theme.clone());
    kit.fill_rect(area(0.0, 0.0, W, H), WHITE);
    frame(kit, area(48.0, 48.0, W - 96.0, H - 96.0));
    head::paint(kit, input);
    grid::paint(kit, input);
    foot::paint(kit, input);
}

pub fn area(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect::from_xywh(x, y, width.max(0.0), height.max(0.0))
}

pub fn frame(kit: &CanvasKit<'_>, rect: Rect) {
    kit.fill_rect(area(rect.left(), rect.top(), rect.width(), LINE), BLACK);
    kit.fill_rect(
        area(rect.left(), rect.bottom() - LINE, rect.width(), LINE),
        BLACK,
    );
    kit.fill_rect(area(rect.left(), rect.top(), LINE, rect.height()), BLACK);
    kit.fill_rect(
        area(rect.right() - LINE, rect.top(), LINE, rect.height()),
        BLACK,
    );
}

pub fn rule_h(kit: &CanvasKit<'_>, x0: f32, x1: f32, y: f32) {
    kit.fill_rect(area(x0, y - LINE / 2.0, x1 - x0, LINE), BLACK);
}

pub fn rule_v(kit: &CanvasKit<'_>, x: f32, y0: f32, y1: f32) {
    kit.fill_rect(area(x - LINE / 2.0, y0, LINE, y1 - y0), BLACK);
}

pub fn display(size: f32, ink: Color) -> TextStyle {
    style(theme::FONT_DISPLAY, size, ink, FontWeight::Bold)
}

pub fn body(size: f32, ink: Color) -> TextStyle {
    style(theme::FONT_TEXT, size, ink, FontWeight::Medium)
}

fn style(family: &str, size: f32, ink: Color, weight: FontWeight) -> TextStyle {
    theme::style(
        theme::family(family).as_str(),
        size.round().max(1.0) as u32,
        ink,
    )
    .with_weight(weight)
}

pub fn label(kit: &CanvasKit<'_>, text: &str, x: f32, baseline: f32) -> f32 {
    sketch::text_spaced(kit, &display(26.0, BLACK), text, x, baseline, BLACK, 3.0)
}

pub fn label_right(kit: &CanvasKit<'_>, text: &str, right: f32, baseline: f32) {
    sketch::text_spaced(
        kit,
        &display(26.0, BLACK),
        text,
        right - label_width(kit, text),
        baseline,
        BLACK,
        3.0,
    );
}

pub fn label_width(kit: &CanvasKit<'_>, text: &str) -> f32 {
    sketch::text_spaced_width(kit, &display(26.0, BLACK), text, 3.0)
}

pub fn vibrate(kit: &CanvasKit<'_>, rect: Rect) {
    let half = rect.width() / 2.0;
    kit.fill_rect(area(rect.left(), rect.top(), half, rect.height()), RED);
    kit.fill_rect(
        area(rect.left() + half, rect.top(), half, rect.height()),
        BLUE,
    );
    kit.fill_rect(
        area(
            rect.left() + half - LINE / 2.0,
            rect.top(),
            LINE,
            rect.height(),
        ),
        BLACK,
    );
    frame(kit, rect);
}

pub fn chip(kit: &CanvasKit<'_>, rect: Rect, text: &str, fill: Color, ink: Color) {
    kit.fill_rect(rect, fill);
    frame(kit, rect);
    sketch::text_center(
        kit,
        &display(22.0, ink),
        text,
        rect.center_x(),
        rect.center_y() + 8.0,
        ink,
    );
}

pub fn chip_width(kit: &CanvasKit<'_>, text: &str) -> f32 {
    sketch::text_width(kit, &display(22.0, BLACK), text) + 24.0
}

pub fn art(kit: &CanvasKit<'_>, key: &str, rect: Rect) {
    kit.fill_rect(rect, WHITE);
    if let Ok(texture) = kit.asset(key) {
        if let Some(image) = texture.image() {
            let source = aurorix_render::kit::cover_source_rect(image, rect);
            let mut paint = Paint::default();
            paint.set_anti_alias(true);
            let canvas: &Canvas = kit.canvas();
            canvas.save();
            canvas.clip_rect(rect, ClipOp::Intersect, true);
            canvas.draw_image_rect_with_sampling_options(
                image,
                Some((&source, SrcRectConstraint::Fast)),
                rect,
                SamplingOptions::from(FilterMode::Linear),
                &paint,
            );
            canvas.restore();
        }
    }
    frame(kit, rect);
}

pub fn clear_tag(clear: Option<i32>) -> &'static str {
    match clear {
        Some(3) | Some(6) => "PM",
        Some(2) => "FR",
        Some(5) => "HC",
        Some(4) => "EC",
        Some(1) => "NC",
        Some(0) => "TL",
        _ => "—",
    }
}

pub fn is_pure(clear: Option<i32>) -> bool {
    matches!(clear, Some(3) | Some(6))
}
