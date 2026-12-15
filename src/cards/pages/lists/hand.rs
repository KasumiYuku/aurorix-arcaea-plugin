use aurorix_render::skia_safe::{
    Paint, PaintCap, PaintJoin, PaintStyle, Path, PathBuilder, PathEffect, Rect,
};
use aurorix_render::{CanvasKit, Color, TextStyle};

use super::Tone;
use crate::cards::theme;
use crate::model::Difficulty;

pub(super) const PAPER: Color = Color::new(0xF5, 0xF0, 0xE8, 0xFF);

pub(super) const PAPER_DIM: Color = Color::new(0xDF, 0xD5, 0xC3, 0xFF);

pub(super) const PENCIL: Color = Color::new(0x2C, 0x2C, 0x2C, 0xFF);

pub(super) const PENCIL_SHADOW: Color = Color::new(0x2C, 0x2C, 0x2C, 0x26);

pub(super) const VERMILION: Color = Color::new(0xE7, 0x4C, 0x3C, 0xFF);

pub(super) const LAKE: Color = Color::new(0x34, 0x98, 0xDB, 0xFF);

pub(super) const GRASS: Color = Color::new(0x27, 0xAE, 0x60, 0xFF);

pub(super) const AMBER: Color = Color::new(0xF3, 0x9C, 0x12, 0xFF);

const PLUM: Color = Color::new(0x9B, 0x5C, 0x93, 0xFF);

const STONE: Color = Color::new(0x6B, 0x72, 0x7D, 0xFF);

const RUST: Color = Color::new(0xB8, 0x43, 0x35, 0xFF);

const INDIGO: Color = Color::new(0x4E, 0x5C, 0x86, 0xFF);

pub(super) const FONT_HAND: &str = "ComicNeue-Bold";

pub(super) fn hand(size: f32, color: Color) -> TextStyle {
    theme::style(FONT_HAND, size.round().max(1.0) as u32, color)
}

pub(super) fn sans_bold(size: f32, color: Color) -> TextStyle {
    theme::style(theme::FONT_DISPLAY, size.round().max(1.0) as u32, color)
}

pub(super) fn number(size: f32, color: Color) -> TextStyle {
    theme::style(theme::FONT_NUMBER, size.round().max(1.0) as u32, color)
}

pub(super) fn label(size: f32, color: Color) -> TextStyle {
    theme::style(theme::FONT_TEXT, size.round().max(1.0) as u32, color)
}

pub(super) fn fade(color: Color, alpha: u8) -> Color {
    Color::new(color.r, color.g, color.b, alpha)
}

pub(super) fn muted(difficulty: Difficulty) -> Tone {
    let bg = match difficulty {
        Difficulty::Past => LAKE,
        Difficulty::Present => GRASS,
        Difficulty::Future => PLUM,
        Difficulty::Eternal => STONE,
        Difficulty::Beyond => RUST,
        Difficulty::Ins => INDIGO,
    };
    Tone { bg }
}

fn mix(value: u32) -> u32 {
    let mut out = value;
    out ^= out >> 16;
    out = out.wrapping_mul(0x7FEB_352D);
    out ^= out >> 15;
    out = out.wrapping_mul(0x846C_A68B);
    out ^ (out >> 16)
}

pub(super) fn seed_of(x: f32, y: f32, salt: u32) -> u32 {
    let xi = x.round() as i64 as u32;
    let yi = y.round() as i64 as u32;
    mix(xi.wrapping_mul(0x9E37_79B9) ^ yi.wrapping_mul(0x85EB_CA6B) ^ salt.wrapping_mul(0xC2B2_AE35))
}

pub(super) fn jitter(seed: u32, salt: u32, amp: f32) -> f32 {
    if amp <= 0.0 {
        return 0.0;
    }
    let noise = mix(seed ^ salt.wrapping_mul(0x27D4_EB2D));
    let unit = (noise & 0xFFFF) as f32 / 65535.0;
    (unit * 2.0 - 1.0) * amp
}

fn fill_paint(color: Color) -> Paint {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(color.to_skia());
    paint
}

fn stroke_paint(color: Color, thick: f32) -> Paint {
    let mut paint = fill_paint(color);
    paint.set_style(PaintStyle::Stroke);
    paint.set_stroke_width(thick.max(0.1));
    paint.set_stroke_cap(PaintCap::Round);
    paint.set_stroke_join(PaintJoin::Round);
    paint
}

pub(super) fn polygon(builder: &mut PathBuilder, points: &[(f32, f32)], closed: bool) {
    let Some((x, y)) = points.first() else {
        return;
    };
    builder.move_to((*x, *y));
    for (x, y) in &points[1..] {
        builder.line_to((*x, *y));
    }
    if closed {
        builder.close();
    }
}

pub(super) fn path_of(points: &[(f32, f32)], closed: bool) -> Path {
    let mut builder = PathBuilder::new();
    polygon(&mut builder, points, closed);
    builder.detach()
}

pub(super) fn wobble(box_: Rect, seed: u32, amp: f32) -> [(f32, f32); 8] {
    let left = box_.left();
    let top = box_.top();
    let right = box_.right();
    let bottom = box_.bottom();
    let mid_x = (left + right) / 2.0;
    let mid_y = (top + bottom) / 2.0;
    let mut salt = 1;
    let mut edge = |x: f32, y: f32| {
        let point = (
            x + jitter(seed, salt, amp),
            y + jitter(seed, salt + 1, amp),
        );
        salt += 2;
        point
    };
    [
        edge(left, top),
        edge(mid_x, top),
        edge(right, top),
        edge(right, mid_y),
        edge(right, bottom),
        edge(mid_x, bottom),
        edge(left, bottom),
        edge(left, mid_y),
    ]
}

pub(super) fn shadow_path(builder: &mut PathBuilder, box_: Rect, offset: f32, seed: u32) {
    if offset <= 0.0 {
        return;
    }
    let near = wobble(box_, seed, 1.5);
    let far = wobble(
        Rect::from_ltrb(
            box_.left() + offset,
            box_.top() + offset,
            box_.right() + offset,
            box_.bottom() + offset,
        ),
        seed ^ 0x5A5A,
        1.4,
    );
    let strip = [
        far[2], far[3], far[4], far[5], far[6], near[6], near[5], near[4], near[3], near[2],
    ];
    polygon(builder, &strip, true);
}

pub(super) fn wobble_path(builder: &mut PathBuilder, box_: Rect, seed: u32, amp: f32) {
    polygon(builder, &wobble(box_, seed, amp), true);
}

pub(super) fn tape(x: f32, y: f32, w: f32, h: f32, seed: u32) -> [(f32, f32); 4] {
    let cut = (h * 0.16).max(1.0);
    [
        (x + cut + jitter(seed, 1, 1.0), y + jitter(seed, 2, 1.0)),
        (x + w + jitter(seed, 3, 1.4), y + cut + jitter(seed, 4, 1.0)),
        (x + w - cut + jitter(seed, 5, 1.0), y + h + jitter(seed, 6, 1.0)),
        (x + jitter(seed, 7, 1.4), y + h - cut + jitter(seed, 8, 1.0)),
    ]
}

fn wave_steps(span: f32) -> i32 {
    ((span / 6.0).round() as i32).clamp(4, 160)
}

fn wave_point(x0: f32, span: f32, steps: i32, y: f32, amp: f32, seed: u32, index: i32) -> (f32, f32) {
    let frac = index as f32 / steps as f32;
    let mut offset = jitter(seed, 4000 + index as u32, amp);
    if index % 2 == 0 {
        offset = -offset * 0.7;
    }
    (x0 + span * frac, y + offset)
}

pub(super) fn wave_points(x0: f32, x1: f32, y: f32, amp: f32, seed: u32) -> Vec<(f32, f32)> {
    let span = x1 - x0;
    if span <= 0.0 {
        return Vec::new();
    }
    let steps = wave_steps(span);
    (0..=steps)
        .map(|index| wave_point(x0, span, steps, y, amp, seed, index))
        .collect()
}

pub(super) fn wave_path(builder: &mut PathBuilder, x0: f32, x1: f32, y: f32, amp: f32, seed: u32) {
    let span = x1 - x0;
    if span <= 0.0 {
        return;
    }
    let steps = wave_steps(span);
    for index in 0..=steps {
        let point = wave_point(x0, span, steps, y, amp, seed, index);
        if index == 0 {
            builder.move_to(point);
        } else {
            builder.line_to(point);
        }
    }
}

pub(super) fn fill_path(kit: &CanvasKit<'_>, path: &Path, color: Color) {
    kit.canvas().draw_path(path, &fill_paint(color));
}

pub(super) fn stroke_path(kit: &CanvasKit<'_>, path: &Path, thick: f32, color: Color) {
    kit.canvas().draw_path(path, &stroke_paint(color, thick));
}

pub(super) fn dash_path(
    kit: &CanvasKit<'_>,
    path: &Path,
    thick: f32,
    dash: f32,
    gap: f32,
    color: Color,
) {
    let dash = dash.max(0.5);
    let gap = gap.max(0.5);
    let Some(effect) = PathEffect::dash(&[dash, gap], 0.0) else {
        stroke_path(kit, path, thick, color);
        return;
    };
    let mut paint = stroke_paint(color, thick);
    paint.set_path_effect(effect);
    kit.canvas().draw_path(path, &paint);
}

pub(super) fn fill_shape(kit: &CanvasKit<'_>, points: &[(f32, f32)], color: Color) {
    if points.len() < 3 {
        return;
    }
    fill_path(kit, &path_of(points, true), color);
}

pub(super) fn stroke_shape(kit: &CanvasKit<'_>, points: &[(f32, f32)], thick: f32, color: Color) {
    if points.len() < 2 {
        return;
    }
    stroke_path(kit, &path_of(points, false), thick, color);
}

pub(super) fn stroke_closed(kit: &CanvasKit<'_>, points: &[(f32, f32)], thick: f32, color: Color) {
    if points.len() < 3 {
        return;
    }
    stroke_path(kit, &path_of(points, true), thick, color);
}

pub(super) fn dash_shape(
    kit: &CanvasKit<'_>,
    points: &[(f32, f32)],
    thick: f32,
    dash: f32,
    gap: f32,
    color: Color,
) {
    if points.len() < 2 {
        return;
    }
    dash_path(kit, &path_of(points, true), thick, dash, gap, color);
}

pub(super) fn dash_box(
    kit: &CanvasKit<'_>,
    box_: Rect,
    seed: u32,
    amp: f32,
    thick: f32,
    dash: (f32, f32),
    color: Color,
) {
    let points = wobble(box_, seed, amp);
    dash_shape(kit, &points, thick, dash.0, dash.1, color);
}

pub(super) fn clip_shape<R>(
    kit: &CanvasKit<'_>,
    points: &[(f32, f32)],
    body: impl FnOnce() -> R,
) -> R {
    super::clip_polygon(kit, points, body)
}

pub(super) fn hard_shadow(kit: &CanvasKit<'_>, box_: Rect, seed: u32, dx: f32, dy: f32) {
    let shifted = Rect::from_ltrb(
        box_.left() + dx,
        box_.top() + dy,
        box_.right() + dx,
        box_.bottom() + dy,
    );
    let points = wobble(shifted, seed ^ 0x5A5A, 1.4);
    fill_shape(kit, &points, PENCIL_SHADOW);
}

pub(super) fn cross_hatch(kit: &CanvasKit<'_>, box_: Rect, step: f32, color: Color) {
    let width = box_.width();
    let height = box_.height();
    if width <= 0.0 || height <= 0.0 || step <= 0.0 {
        return;
    }
    let canvas = kit.canvas();
    let paint = stroke_paint(color, 1.0);
    canvas.save();
    canvas.clip_rect(box_, aurorix_render::skia_safe::ClipOp::Intersect, true);
    let span = width + height;
    let mut offset = step * 0.5;
    while offset < span {
        let mut builder = PathBuilder::new();
        builder.move_to((box_.left() + offset, box_.top()));
        builder.line_to((box_.left() + offset - height, box_.bottom()));
        canvas.draw_path(&builder.detach(), &paint);
        let mut builder = PathBuilder::new();
        builder.move_to((box_.left() + offset, box_.bottom()));
        builder.line_to((box_.left() + offset - height, box_.top()));
        canvas.draw_path(&builder.detach(), &paint);
        offset += step;
    }
    canvas.restore();
}

pub(super) fn blob(
    kit: &CanvasKit<'_>,
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    seed: u32,
    color: Color,
) {
    let steps = 15;
    let mut points: Vec<(f32, f32)> = Vec::with_capacity(steps);
    for index in 0..steps {
        let angle = index as f32 / steps as f32 * std::f32::consts::TAU;
        let drift = 1.0 + jitter(seed, 700 + index as u32, 0.06);
        points.push((cx + rx * drift * angle.cos(), cy + ry * drift * angle.sin()));
    }
    fill_shape(kit, &points, color);
}

pub(super) fn scribble(
    kit: &CanvasKit<'_>,
    center: (f32, f32),
    radii: (f32, f32),
    seed: u32,
    thick: f32,
    color: Color,
) {
    let (cx, cy) = center;
    let (rx, ry) = radii;
    let steps = 46;
    let turns = 1.13;
    let mut builder = PathBuilder::new();
    for index in 0..=steps {
        let frac = index as f32 / steps as f32;
        let angle = -0.42 + frac * turns * std::f32::consts::TAU;
        let drift = 1.0 + jitter(seed, 900 + index as u32, 0.055);
        let x = cx + rx * drift * angle.cos();
        let y = cy + ry * drift * angle.sin();
        if index == 0 {
            builder.move_to((x, y));
        } else {
            builder.line_to((x, y));
        }
    }
    kit.canvas()
        .draw_path(&builder.detach(), &stroke_paint(color, thick));
}

pub(super) fn swipe(kit: &CanvasKit<'_>, box_: Rect, seed: u32, color: Color) {
    let points = wobble(box_, seed, 1.8);
    fill_shape(kit, &points, color);
}

pub(super) fn check(kit: &CanvasKit<'_>, box_: Rect, thick: f32, color: Color) {
    let points = [
        (box_.left() + box_.width() * 0.08, box_.center_y()),
        (box_.left() + box_.width() * 0.38, box_.bottom() - box_.height() * 0.1),
        (box_.right() - box_.width() * 0.04, box_.top() + box_.height() * 0.08),
    ];
    stroke_shape(kit, &points, thick, color);
}
