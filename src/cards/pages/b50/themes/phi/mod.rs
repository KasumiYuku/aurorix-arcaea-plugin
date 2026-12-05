use std::sync::{Mutex, OnceLock};

use aurorix_render::skia_safe::{
    ClipOp, Image, Paint, PaintStyle, Path, PathBuilder, Rect, RRect, Vector,
};
use aurorix_render::{CanvasKit, Color, GradientStop, LinearGradient, TextStyle};

use crate::cards::core::bake;
use crate::cards::memo::{self, Memo};
use crate::cards::pages::b50::B50Input;
use crate::cards::{sketch, theme};

mod card;
mod foot;
mod head;

pub const ID: &str = "phi";

pub const SIZE: (i32, i32) = (1920, 2170);

pub const W: f32 = SIZE.0 as f32;

pub const H: f32 = SIZE.1 as f32;

pub const MARGIN: f32 = 56.0;

pub const CARD_W: f32 = 340.8;

pub const CARD_H: f32 = 158.0;

pub const COL_GAP: f32 = 26.0;

pub const ROW_GAP: f32 = 30.0;

pub const COLS: usize = 5;

pub const ROWS: usize = 10;

pub const CARD_RADIUS: f32 = 11.0;

pub const CARD_BIG_EXTRA: f32 = 10.0;

pub const CARD_SMALL_RATIO: f32 = 0.7;

pub const CARD_EDGE_W: f32 = 3.2;

pub const CARD_SHADOW_STEPS: i32 = 6;

pub const CARD_SHADOW_STEP_W: f32 = 1.0;

pub const CARD_PHI_W: f32 = 5.0;

pub const CARD_BAND_H: f32 = 72.0;

pub const CARD_BAND_PLATEAU: f32 = 24.0;

pub const CARD_BAND_MIX: f32 = 0.28;

pub const CARD_TOP_SCRIM_H: f32 = 0.52;

pub const CARD_PAD: f32 = 14.0;

pub const CARD_RIGHT_PAD: f32 = 12.0;

pub const CARD_RANK_BASELINE: f32 = 30.0;

pub const CARD_RANK_SIZE: f32 = 26.0;

pub const CARD_GRADE_MID: f32 = 25.0;

pub const CARD_GRADE_H: f32 = 42.0;

pub const CARD_GRADE_SLOT: f32 = 42.0;

pub const GRADE_SHADOW_DY: f32 = 1.6;

pub const GRADE_SHADOW_BLUR: f32 = 1.6;

pub const CARD_TITLE_DROP: f32 = 37.5;

pub const CARD_SUB_DROP: f32 = 13.5;

pub const CARD_TITLE_GAP: f32 = 34.0;

pub const CARD_SHADOW_OFFSET: f32 = 1.1;

pub const SIZE_TITLE: f32 = 23.0;

pub const SIZE_SCORE: f32 = 29.0;

pub const SIZE_SUB: f32 = 17.0;

pub const CARD_SEP: &str = " > ";

pub const CARD_FOCUS_Y: f32 = 0.0;

pub const PLATE_STAT_DECIMALS: usize = 4;

pub const SKEW: f32 = 0.2679492;

pub const SCENE_SCALE: f32 = 1920.0 / 2072.0;

pub const CALIB_WIDTH: f32 = 1920.0;

pub const CALIB_HEIGHT: f32 = 886.0;

pub const PANEL_TOP: f32 = 27.8;

pub const PANEL_HEIGHT: f32 = 97.3;

pub const PANEL_BASE_WIDTH: f32 = 304.0;

pub const CONTENT_OFFSET: f32 = 20.0;

pub const NICKNAME_RIGHT: f32 = 1598.0;

pub const NICKNAME_BASELINE: f32 = 87.2;

pub const NICKNAME_SIZE: f32 = 30.0;

pub const NICKNAME_MAX: f32 = 420.0;

pub const NICKNAME_PAD: f32 = 26.0;

pub const RANK_BADGE_TOP: f32 = 51.0;

pub const RANK_BADGE_W: f32 = 61.0;

pub const RANK_BADGE_H: f32 = 20.0;

pub const PILL_TOP: f32 = 83.7;

pub const PILL_HEIGHT: f32 = 29.7;

pub const PILL_LEFT: f32 = 1799.0;

pub const PILL_SIZE: f32 = 26.0;

pub const PILL_PAD: f32 = 3.0;

pub const PLATE_BAND_BOTTOM: f32 = 161.0;

pub const PLATE_TITLE_BASELINE: f32 = 88.0;

pub const PLATE_TITLE_SIZE: f32 = 58.0;

pub const PLATE_NOTE_BASELINE: f32 = 118.0;

pub const PLATE_NOTE_SIZE: f32 = 17.0;

pub const STATS_H: f32 = 52.0;

pub const STATS_BAR_H: f32 = 16.0;

pub const STATS_PAD: f32 = 8.0;

pub const STATS_GAP: f32 = 10.0;

pub const STATS_SIZE: f32 = 20.0;

pub const STATS_LIFT: f32 = STATS_SIZE * 0.36;

pub const STATS_COLS: usize = 5;

pub const TOP_BAND_GAP: f32 = 18.0;

pub const FOOTER_H: f32 = 96.0;

pub const FOOT_SIZE: f32 = 19.0;

pub const FOOT_TRACKING: f32 = 1.4;

pub const FOOT_SHADOW_OFFSET: f32 = 1.0;

pub const FOOT_INK_TOP: f32 = 0.84;

pub const FOOT_INK_BOTTOM: f32 = 0.20;

pub const PANEL_INK: Color = Color::new(0x08, 0x08, 0x0C, 0x89);

pub const PILL_INK: Color = Color::new(0xFF, 0xFF, 0xFF, 0xFF);

pub const PILL_TEXT_INK: Color = Color::new(0x00, 0x00, 0x00, 0xFF);

pub const SCORE_INK: Color = Color::new(0xFF, 0xFF, 0xFF, 0xFF);

pub const LABEL_INK: Color = Color::new(0xB4, 0xBA, 0xC6, 0xFF);

pub const TITLE_INK: Color = Color::new(0xFF, 0xFF, 0xFF, 0xFF);

pub const PLACEHOLDER_INK: Color = Color::new(0x8A, 0x92, 0xA2, 0xFF);

pub const NOTE_INK: Color = Color::new(0xC6, 0xCC, 0xD8, 0xFF);

pub const RANK_ACCENT: Color = Color::new(0x57, 0xCB, 0xD0, 0xFF);

pub const COVER_FALLBACK: Color = Color::new(0x22, 0x26, 0x30, 0xFF);

pub const SLOT_FILL: Color = Color::new(0x2B, 0x30, 0x3C, 0xFF);

pub const EDGE_INK_BASE: Color = Color::new(0x57, 0xCB, 0xD0, 0x40);

pub const SHADE_INK: Color = Color::new(0x06, 0x07, 0x0B, 0x0E);

pub const BAND_BOTTOM_INK: Color = Color::new(0x06, 0x07, 0x0B, 0xE6);

pub const TOP_SCRIM_INK: Color = Color::new(0x05, 0x06, 0x0A, 0x73);

pub const TOP_SCRIM_CLEAR: Color = Color::new(0x05, 0x06, 0x0A, 0x00);

pub const CARD_SHADOW_INK: Color = Color::new(0x04, 0x05, 0x09, 0x3C);

pub const GLOW_THEORY_INK: Color = Color::new(0xF0, 0xC7, 0x5E, 0xFF);

pub const GLOW_FULL_INK: Color = Color::new(0xF2, 0xF7, 0xFF, 0x6E);

pub const GLOW_REACH: f32 = CARD_W * 0.06;

pub const GLOW_CORE: f32 = 1.5;

pub const GLOW_STEP: f32 = 0.5;

pub const CARD_GRADE_MARGIN: f32 = 6.0 + GRADE_SHADOW_DY + GRADE_SHADOW_BLUR;

pub const TEXT_SHADOW_INK: Color = Color::new(0x08, 0x08, 0x0C, 0xC4);

pub const GRADE_SHADOW_INK: Color = Color::new(0x05, 0x06, 0x0A, 0xB3);

pub const SIGN_SHADOW_INK: Color = Color::new(0x04, 0x05, 0x09, 0xB4);

pub const BACKDROP_BLUR: f32 = 26.0;

pub const BACKDROP_SCALE: f32 = 8.0;

static BACKDROP_MEMO: OnceLock<Mutex<Memo<Image>>> = OnceLock::new();

#[derive(Clone, Copy, PartialEq)]
pub enum Side {
    Left,
    Right,
    Center,
}

#[derive(Clone, Copy)]
pub struct Anchor {
    pub min_x: f32,
    pub min_y: f32,
    pub max_x: f32,
    pub max_y: f32,
    pub pivot_x: f32,
    pub pivot_y: f32,
}

pub const TOP_RIGHT: Anchor = Anchor {
    min_x: 1.0,
    min_y: 1.0,
    max_x: 1.0,
    max_y: 1.0,
    pivot_x: 1.0,
    pivot_y: 1.0,
};

pub const LEFT_MIDDLE: Anchor = Anchor {
    min_x: 0.0,
    min_y: 0.5,
    max_x: 0.0,
    max_y: 0.5,
    pivot_x: 0.5,
    pivot_y: 0.5,
};

pub fn paint(kit: &CanvasKit<'_>, input: &B50Input) {
    let _scope = theme::enter(input.theme.clone());
    backdrop(kit, input);
    head::paint(kit, input);
    card::paint(kit, input);
    foot::paint(kit, input);
}

pub fn area(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect::from_xywh(x, y, width.max(0.0), height.max(0.0))
}

pub fn card_rect(index: usize) -> Rect {
    let column = index % COLS;
    let line = index / COLS;
    area(
        (MARGIN + column as f32 * (CARD_W + COL_GAP)).round(),
        (grid_top() + line as f32 * (CARD_H + ROW_GAP)).round(),
        CARD_W.round(),
        CARD_H.round(),
    )
}

pub fn with_alpha(color: Color, alpha: u8) -> Color {
    Color::new(color.r, color.g, color.b, alpha)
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
        size.round().max(1.0) as u32,
        ink,
    )
}

pub fn line(kit: &CanvasKit<'_>, style: &TextStyle, value: &str, x: f32, baseline: f32, side: Side, ink: Color) {
    match side {
        Side::Left => {
            sketch::text(kit, style, value, x, baseline, ink);
        }
        Side::Right => {
            sketch::text_right(kit, style, value, x, baseline, ink);
        }
        Side::Center => {
            sketch::text_center(kit, style, value, x, baseline, ink);
        }
    }
}

pub fn width_of(kit: &CanvasKit<'_>, style: &TextStyle, value: &str) -> f32 {
    sketch::text_width(kit, style, value)
}

pub fn shape(rect: Rect, inset: f32) -> RRect {
    let big = (CARD_RADIUS + CARD_BIG_EXTRA - inset).max(0.0);
    let small = (CARD_RADIUS * CARD_SMALL_RATIO - inset).max(0.0);
    let inner = Rect::from_ltrb(
        rect.left() + inset,
        rect.top() + inset,
        rect.right() - inset,
        rect.bottom() - inset,
    );
    RRect::new_rect_radii(
        inner,
        &[
            Vector::new(big, big),
            Vector::new(small, small),
            Vector::new(big, big),
            Vector::new(small, small),
        ],
    )
}

pub fn fill_shape(kit: &CanvasKit<'_>, figure: RRect, color: Color) {
    if color.a == 0 {
        return;
    }
    let mut brush = Paint::default();
    brush.set_anti_alias(true);
    brush.set_color(color.to_skia());
    kit.canvas().draw_rrect(figure, &brush);
}

pub fn stroke_shape(kit: &CanvasKit<'_>, figure: RRect, thick: f32, color: Color) {
    if color.a == 0 || thick <= 0.0 {
        return;
    }
    let mut brush = Paint::default();
    brush.set_anti_alias(true);
    brush.set_style(PaintStyle::Stroke);
    brush.set_stroke_width(thick);
    brush.set_color(color.to_skia());
    kit.canvas().draw_rrect(figure, &brush);
}

pub fn clip_shape<R>(kit: &CanvasKit<'_>, figure: RRect, body: impl FnOnce() -> R) -> R {
    let canvas = kit.canvas();
    canvas.save();
    canvas.clip_rrect(figure, ClipOp::Intersect, true);
    let out = body();
    canvas.restore();
    out
}

pub fn fill(kit: &CanvasKit<'_>, rect: Rect, color: Color) {
    kit.fill_rect(rect, color);
}

pub fn gradient_fill(kit: &CanvasKit<'_>, rect: Rect, stops: Vec<GradientStop>) {
    let Ok(shader) = LinearGradient::vertical(stops).shader(rect) else {
        return;
    };
    let mut brush = Paint::default();
    brush.set_anti_alias(true);
    brush.set_shader(shader);
    kit.canvas().draw_rect(rect, &brush);
}

pub fn shadow(kit: &CanvasKit<'_>, rect: Rect) {
    let steps = CARD_SHADOW_STEPS.max(1);
    let step_w = CARD_SHADOW_STEP_W.max(1.0);
    let dy = (steps - 1) as f32 * step_w;
    let mut k = steps - 1;
    while k >= 0 {
        let delta = k as f32 * step_w;
        let alpha = (i32::from(CARD_SHADOW_INK.a) * (steps - k) / steps) as u8;
        k -= 1;
        if alpha == 0 {
            continue;
        }
        let moved = area(rect.left(), rect.top() + dy, rect.width(), rect.height());
        fill_shape(kit, shape(moved, -delta), with_alpha(CARD_SHADOW_INK, alpha));
    }
}

#[derive(Clone, Copy)]
pub struct Glow {
    pub ink: Color,
    pub reach: f32,
    pub core: f32,
}

pub const GLOW_NONE: Glow = Glow {
    ink: Color::new(0x00, 0x00, 0x00, 0x00),
    reach: 0.0,
    core: 0.0,
};

pub fn shadow_margin() -> f32 {
    CARD_SHADOW_STEPS as f32 * CARD_SHADOW_STEP_W + CARD_SHADOW_OFFSET
}

pub fn glow_margin(reach: f32, core: f32) -> f32 {
    reach.max(core).ceil().max(shadow_margin())
}

pub fn glow(kit: &CanvasKit<'_>, rect: Rect, stroke: Glow) {
    if stroke.ink.a == 0 || stroke.reach <= 0.0 {
        return;
    }
    let core = stroke.core.clamp(0.0, stroke.reach);
    let spread = stroke.reach - core;
    let steps = (stroke.reach / GLOW_STEP).ceil().max(1.0) as i32;
    let canvas = kit.canvas();
    canvas.save();
    canvas.clip_rrect(shape(rect, 0.0), ClipOp::Difference, true);
    let mut covered = 0.0_f32;
    for index in (0..steps).rev() {
        let distance = ((index as f32 + 1.0) * GLOW_STEP).min(stroke.reach);
        let cover = if distance <= core {
            1.0
        } else if spread <= 0.0 || distance >= stroke.reach {
            0.0
        } else {
            let t = (distance - core) / spread;
            (1.0 - t) * (1.0 - t)
        };
        let target = cover * f32::from(stroke.ink.a) / 255.0;
        if target <= covered {
            continue;
        }
        let alpha = ((target - covered) / (1.0 - covered)).clamp(0.0, 1.0);
        let alpha = (alpha * 255.0).round() as u8;
        if alpha > 0 {
            fill_shape(
                kit,
                shape(rect, -distance),
                with_alpha(stroke.ink, alpha),
            );
        }
        covered = target;
    }
    canvas.restore();
}

pub fn band(kit: &CanvasKit<'_>, rect: Rect, figure: RRect, ink: Color) {
    let bottom = rect.bottom();
    let middle = bottom - CARD_BAND_PLATEAU;
    let top = bottom - CARD_BAND_H;
    if middle <= top {
        return;
    }
    let steps = 16;
    let mut stops = Vec::with_capacity(steps + 1);
    for j in 0..=steps {
        let t = j as f32 / steps as f32;
        let alpha = (f32::from(ink.a) * (1.0 - (1.0 - t).powf(2.8))).round() as u8;
        stops.push(GradientStop::new(t, with_alpha(ink, alpha)));
    }
    let fade = Rect::from_ltrb(rect.left(), top, rect.right(), middle);
    clip_shape(kit, figure, || {
        gradient_fill(kit, fade, stops);
        fill(
            kit,
            Rect::from_ltrb(rect.left(), middle, rect.right(), bottom),
            ink,
        );
    });
}

pub fn skew_path(rect: Rect, lean: f32) -> Path {
    let cut = lean * rect.height() / 2.0;
    let mut builder = PathBuilder::new();
    builder.move_to((rect.left() + cut, rect.top()));
    builder.line_to((rect.right() + cut, rect.top()));
    builder.line_to((rect.right() - cut, rect.bottom()));
    builder.line_to((rect.left() - cut, rect.bottom()));
    builder.close();
    builder.detach()
}

pub fn fill_skew(kit: &CanvasKit<'_>, rect: Rect, lean: f32, color: Color) {
    if color.a == 0 || rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let mut brush = Paint::default();
    brush.set_anti_alias(true);
    brush.set_color(color.to_skia());
    kit.canvas().draw_path(&skew_path(rect, lean), &brush);
}

pub fn stroke_skew(kit: &CanvasKit<'_>, rect: Rect, lean: f32, thick: f32, color: Color) {
    if color.a == 0 || thick <= 0.0 {
        return;
    }
    let mut brush = Paint::default();
    brush.set_anti_alias(true);
    brush.set_style(PaintStyle::Stroke);
    brush.set_stroke_width(thick);
    brush.set_color(color.to_skia());
    kit.canvas().draw_path(&skew_path(rect, lean), &brush);
}

pub fn focus_source(image: &aurorix_render::skia_safe::Image, rect: Rect, focus: f32) -> Rect {
    let source = (image.width() as f32, image.height() as f32);
    let (left, top, width, height) = cover_box(source, rect, focus);
    Rect::from_xywh(left, top, width, height)
}

pub fn cover_box(source: (f32, f32), rect: Rect, focus: f32) -> (f32, f32, f32, f32) {
    let (source_width, source_height) = source;
    if source_width <= 0.0 || source_height <= 0.0 {
        return (0.0, 0.0, 0.0, 0.0);
    }
    let target_width = rect.width().abs().max(1.0);
    let target_height = rect.height().abs().max(1.0);
    let scale = (source_width / target_width).min(source_height / target_height);
    let width = (target_width * scale).min(source_width).round().max(1.0);
    let height = (target_height * scale)
        .min(source_height)
        .round()
        .max(1.0);
    let left = (source_width - width) / 2.0;
    let free = (source_height - height).max(0.0);
    let top = (free * focus.clamp(0.0, 1.0)).clamp(0.0, free);
    (left.round(), top.round(), width, height)
}

pub fn image_fill(kit: &CanvasKit<'_>, image: &aurorix_render::skia_safe::Image, rect: Rect) {
    let sampling = aurorix_render::sampling_for((image.width() as f32, image.height() as f32), rect);
    kit.image_rect_with_sampling(image, rect, sampling);
}

pub fn paste_skew(kit: &CanvasKit<'_>, key: &str, rect: Rect, lean: f32, zoom: f32) -> bool {
    let Ok(texture) = kit.asset(key) else {
        return false;
    };
    let Some(image) = texture.image() else {
        return false;
    };
    let side = rect.width().max(rect.height()) * zoom.max(1.0);
    let dest = area(
        rect.center_x() - side / 2.0,
        rect.center_y() - side / 2.0,
        side,
        side,
    );
    let source = Rect::from_xywh(
        0.0,
        0.0,
        image.width() as f32,
        image.height() as f32,
    );
    let sampling = aurorix_render::sampling_for((source.width(), source.height()), dest);
    let canvas = kit.canvas();
    canvas.save();
    canvas.clip_path(&skew_path(rect, lean), ClipOp::Intersect, true);
    canvas.draw_image_rect_with_sampling_options(
        image,
        Some((
            &source,
            aurorix_render::skia_safe::canvas::SrcRectConstraint::Fast,
        )),
        dest,
        sampling,
        &Paint::default(),
    );
    canvas.restore();
    true
}

pub fn backdrop(kit: &CanvasKit<'_>, input: &B50Input) {
    let full = area(0.0, 0.0, W, H);
    let small = area(
        0.0,
        0.0,
        (W / BACKDROP_SCALE).round().max(1.0),
        (H / BACKDROP_SCALE).round().max(1.0),
    );
    let rows: Vec<&str> = input
        .board_rows()
        .iter()
        .map(|row| row.song_id.as_str())
        .collect();
    let image = backdrop_art(kit, rows.as_slice())
        .and_then(|art| backdrop_image(kit, art.as_str(), small));
    match image {
        Some(image) => {
            kit.image_rect_with_sampling(&image, full, aurorix_render::sampling_nearest());
        }
        None => fill(kit, full, COVER_FALLBACK),
    }
}

fn backdrop_art(kit: &CanvasKit<'_>, rows: &[&str]) -> Option<String> {
    let id = crate::cards::jacket_pool::board_art(rows)?;
    let full = format!("jackets/{id}.jpg");
    if kit.asset(full.as_str()).is_ok() {
        return Some(full);
    }
    let thumb = format!("jacket_thumbs/{id}.jpg");
    kit.asset(thumb.as_str()).is_ok().then_some(thumb)
}

fn backdrop_image(kit: &CanvasKit<'_>, art: &str, small: Rect) -> Option<Image> {
    let width = small.width().round() as i32;
    let height = small.height().round() as i32;
    if width <= 0 || height <= 0 {
        return None;
    }
    let key = format!("phi-bg|{art}|{width}x{height}");
    memo::cached(&BACKDROP_MEMO, key.as_str(), || {
        let image = bake::raster(kit, width, height, 1.0, |inner| {
            let canvas = area(0.0, 0.0, width as f32, height as f32);
            fill(inner, canvas, COVER_FALLBACK);
            let Ok(texture) = inner.asset(art) else {
                return;
            };
            let Some(cover) = texture.image() else {
                return;
            };
            let source = focus_source(cover, canvas, 0.5);
            inner.blur_layer_in(canvas, BACKDROP_BLUR / BACKDROP_SCALE, |inner| {
                inner.canvas().draw_image_rect_with_sampling_options(
                    cover,
                    Some((
                        &source,
                        aurorix_render::skia_safe::canvas::SrcRectConstraint::Fast,
                    )),
                    canvas,
                    aurorix_render::sampling_linear(),
                    &Paint::default(),
                );
            });
            gradient_fill(
                inner,
                canvas,
                vec![
                    GradientStop::new(0.0, Color::new(0x05, 0x06, 0x0A, 0x8C)),
                    GradientStop::new(0.55, Color::new(0x05, 0x06, 0x0A, 0xAA)),
                    GradientStop::new(1.0, Color::new(0x03, 0x04, 0x08, 0xD2)),
                ],
            );
        })?;
        Some((image, width as usize * height as usize * 4))
    })
}

fn from_scene(parent: Rect, anchor: Anchor, x: f32, y: f32, w: f32, h: f32) -> Rect {
    let ax = parent.width() * (anchor.min_x + (anchor.max_x - anchor.min_x) * anchor.pivot_x);
    let ay = parent.height() * (anchor.min_y + (anchor.max_y - anchor.min_y) * anchor.pivot_y);
    let width = w * SCENE_SCALE + (anchor.max_x - anchor.min_x) * parent.width();
    let height = h * SCENE_SCALE + (anchor.max_y - anchor.min_y) * parent.height();
    let min_x = ax + x * SCENE_SCALE - width * anchor.pivot_x;
    let min_y = ay + y * SCENE_SCALE - height * anchor.pivot_y;
    area(
        parent.left() + min_x,
        parent.bottom() - (min_y + height),
        width,
        height,
    )
}

pub fn player_bar() -> Rect {
    from_scene(
        area(0.0, 0.0, CALIB_WIDTH, CALIB_HEIGHT),
        TOP_RIGHT,
        0.0,
        -30.0,
        326.3,
        105.0,
    )
}

pub fn avatar_window() -> Rect {
    let inner = from_scene(player_bar(), LEFT_MIDDLE, 125.0, 0.0, 210.0, 120.0);
    area(
        inner.left() - CONTENT_OFFSET,
        inner.top(),
        inner.width(),
        inner.height(),
    )
}

pub fn panel_rect(nickname_width: f32) -> Rect {
    let mut width = PANEL_BASE_WIDTH;
    if nickname_width > 0.0 {
        let need = CALIB_WIDTH - NICKNAME_RIGHT + nickname_width + NICKNAME_PAD;
        if need > width {
            width = need;
        }
    }
    let flush = SKEW * PANEL_HEIGHT / 2.0;
    area(CALIB_WIDTH - width, PANEL_TOP, width + flush, PANEL_HEIGHT)
}

pub fn pill_rect() -> Rect {
    let right = CALIB_WIDTH + SKEW * PILL_HEIGHT / 2.0;
    area(PILL_LEFT, PILL_TOP, right - PILL_LEFT, PILL_HEIGHT)
}

pub fn skew_shift(y0: f32, y1: f32, y: f32) -> f32 {
    (SKEW * ((y0 + y1 - 1.0) / 2.0 - y)).round()
}

pub fn pill_visible_center() -> f32 {
    let avatar = avatar_window();
    let pill = pill_rect();
    let center = PILL_TOP + PILL_HEIGHT / 2.0;
    let left = avatar.right() + skew_shift(avatar.top(), avatar.bottom(), center);
    let right = (pill.right() + skew_shift(pill.top(), pill.bottom(), center)).min(CALIB_WIDTH);
    (left + right) / 2.0
}

pub fn rank_badge() -> Rect {
    area(
        pill_visible_center() + 2.0 - RANK_BADGE_W / 2.0,
        RANK_BADGE_TOP,
        RANK_BADGE_W,
        RANK_BADGE_H,
    )
}

pub fn player_bar_dy() -> f32 {
    PLATE_BAND_BOTTOM * 0.5 - (player_bar().top() + player_bar().bottom()) / 2.0
}

pub fn player_bar_bottom() -> f32 {
    let panel = panel_rect(0.0);
    let avatar = avatar_window();
    player_bar_dy() + panel.bottom().max(avatar.bottom())
}

pub fn top_band_top() -> f32 {
    player_bar_bottom() + TOP_BAND_GAP
}

pub fn grid_top() -> f32 {
    top_band_top() + STATS_H + TOP_BAND_GAP
}

pub fn stats_band() -> Rect {
    area(MARGIN, top_band_top(), W - MARGIN * 2.0, STATS_H)
}

pub fn stats_slot(index: usize) -> Rect {
    if index >= STATS_COLS {
        return area(0.0, 0.0, 0.0, 0.0);
    }
    let band = stats_band();
    let width = band.width() / STATS_COLS as f32;
    area(
        band.left() + index as f32 * width,
        band.top(),
        width,
        band.height(),
    )
}

pub fn stats_baseline() -> f32 {
    let band = stats_band();
    band.top() + band.height() / 2.0 + STATS_LIFT
}

pub fn footer_baseline(height: f32) -> f32 {
    let band = FOOTER_H;
    let ink = FOOT_SIZE * (FOOT_INK_TOP + FOOT_INK_BOTTOM);
    height - band + (band - ink) / 2.0 + FOOT_SIZE * FOOT_INK_TOP
}

pub fn three_decimals(value: f64) -> String {
    format!("{:.3}", value.max(0.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card() -> Rect {
        area(0.0, 0.0, CARD_W, CARD_H)
    }

    #[test]
    fn cover_box_keeps_the_card_aspect_instead_of_stretching() {
        let (left, top, width, height) = cover_box((1024.0, 1024.0), card(), 0.38);
        let target = CARD_W / CARD_H;
        assert!(
            ((width / height) - target).abs() < 0.02,
            "取景框必须和卡片同比例, 实际 {width}×{height}"
        );
        assert!(width <= 1024.0 && height <= 1024.0, "取景框不能超出原图");
        assert!(height < 1024.0, "方图只能裁出一条横带, 不能整张塞进卡片");
        assert_eq!(left, 0.0, "横带左右已经占满, 不该留白");
        let expected = (1024.0 - height) * 0.38;
        assert!((top - expected).abs() <= 1.0, "焦点要落在 38% 的位置");
    }

    #[test]
    fn cover_box_crops_the_other_axis_for_tall_cards() {
        let (left, _, width, height) = cover_box((1000.0, 1000.0), area(0.0, 0.0, 200.0, 400.0), 0.5);
        assert!(((width / height) - 0.5).abs() < 0.02, "竖向卡片同理, 实际 {width}×{height}");
        assert!(width < 1000.0 && height <= 1000.0);
        assert!(
            (left - (1000.0 - width) / 2.0).abs() <= 1.0,
            "裁掉的空白要左右平分"
        );
    }

    #[test]
    fn cover_box_up_scales_small_sources_without_breaking_the_ratio() {
        let (_, _, width, height) = cover_box((100.0, 60.0), card(), 0.5);
        assert_eq!(width, 100.0, "横向已经占满, 只能从纵向裁");
        assert!(
            ((width / height) - CARD_W / CARD_H).abs() < 0.05,
            "小图放大也要保住比例, 实际 {width}×{height}"
        );
    }

    #[test]
    fn cover_box_survives_a_missing_image() {
        assert_eq!(cover_box((0.0, 0.0), card(), 0.5), (0.0, 0.0, 0.0, 0.0));
    }
}

#[cfg(test)]
mod focus_tests {
    use super::*;

    #[test]
    fn card_cover_starts_from_the_top_so_heads_survive() {
        let (_, top, _, _) = cover_box(
            (1024.0, 1024.0),
            area(0.0, 0.0, CARD_W, CARD_H),
            CARD_FOCUS_Y,
        );
        assert_eq!(top, 0.0, "很多曲绘的人头在最上面, 取景必须贴着上沿");
    }
}
