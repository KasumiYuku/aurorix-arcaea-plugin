use aurorix_render::skia_safe::{paint::Cap, paint::Join, paint::Style, Paint, PathBuilder, Point, Rect};
use aurorix_render::{CanvasKit, Color};

use crate::cards::sketch;

use super::CREAM;

pub(crate) const DASH: f32 = 15.0;

pub(crate) const DASH_GAP: f32 = 10.0;

pub(crate) fn area(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect::from_xywh(x, y, width.max(0.0), height.max(0.0))
}

pub(crate) fn rotated(kit: &CanvasKit<'_>, cx: f32, cy: f32, degrees: f32, body: impl FnOnce()) {
    let canvas = kit.canvas();
    canvas.save();
    canvas.rotate(degrees, Some(Point::new(cx, cy)));
    body();
    canvas.restore();
}

fn stroke_paint(width: f32, color: Color) -> Paint {
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_style(Style::Stroke);
    paint.set_stroke_width(width.max(0.4));
    paint.set_stroke_cap(Cap::Round);
    paint.set_stroke_join(Join::Round);
    paint.set_color(color.to_skia());
    paint
}

pub(crate) fn dashed_line(
    kit: &CanvasKit<'_>,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    width: f32,
    color: Color,
) {
    let horizontal = (x1 - x0).abs() >= (y1 - y0).abs();
    let length = match horizontal {
        true => (x1 - x0).abs(),
        false => (y1 - y0).abs(),
    };
    let mut start = 0.0_f32;
    while start < length {
        let end = (start + DASH).min(length);
        let span = end - start;
        let box_ = match horizontal {
            true => area(x0 + start, y0 - width / 2.0, span, width),
            false => area(x0 - width / 2.0, y0 + start, width, span),
        };
        kit.fill_rect(box_, color);
        start += DASH + DASH_GAP;
    }
}

pub(crate) fn dashed_rect(kit: &CanvasKit<'_>, box_: Rect, width: f32, color: Color) {
    dashed_line(kit, box_.left(), box_.top(), box_.right(), box_.top(), width, color);
    dashed_line(kit, box_.left(), box_.bottom(), box_.right(), box_.bottom(), width, color);
    dashed_line(kit, box_.left(), box_.top(), box_.left(), box_.bottom(), width, color);
    dashed_line(kit, box_.right(), box_.top(), box_.right(), box_.bottom(), width, color);
}

pub(crate) fn dashed_circle(kit: &CanvasKit<'_>, cx: f32, cy: f32, radius: f32, width: f32, color: Color) {
    let steps = 72;
    let paint = stroke_paint(width, color);
    let mut previous: Option<Point> = None;
    for step in 0..=steps {
        let angle = step as f32 / steps as f32 * std::f32::consts::TAU;
        let point = Point::new(cx + radius * angle.cos(), cy + radius * angle.sin());
        if step % 2 == 1 {
            if let Some(from) = previous {
                kit.canvas().draw_line(from, point, &paint);
            }
        }
        previous = Some(point);
    }
}

pub(crate) fn squiggle(kit: &CanvasKit<'_>, x0: f32, x1: f32, y: f32, amp: f32, width: f32, color: Color) {
    let mut builder = PathBuilder::new();
    let steps = (((x1 - x0) / 18.0).max(4.0)) as i32;
    for step in 0..=steps {
        let t = step as f32 / steps as f32;
        let x = x0 + (x1 - x0) * t;
        let offset = (t * std::f32::consts::TAU * 1.6).sin() * amp;
        match step {
            0 => {
                builder.move_to((x, y + offset));
            }
            _ => {
                builder.line_to((x, y + offset));
            }
        }
    }
    kit.canvas().draw_path(&builder.detach(), &stroke_paint(width, color));
}

pub(crate) fn arrow(kit: &CanvasKit<'_>, x: f32, cy: f32, size: f32, color: Color) {
    sketch::fill_polygon(
        kit,
        &[(x, cy - size), (x + size * 1.7, cy), (x, cy + size)],
        color,
    );
}

pub(crate) fn tape(kit: &CanvasKit<'_>, cx: f32, cy: f32, width: f32, height: f32, color: Color) {
    rotated(kit, cx, cy, -4.0, || {
        let left = cx - width / 2.0;
        let top = cy - height / 2.0;
        let right = left + width;
        let bottom = top + height;
        let tooth = height * 0.28;
        let steps = 4;
        let mut points: Vec<(f32, f32)> = Vec::with_capacity(steps * 4 + 4);
        points.push((left + tooth, top));
        points.push((right - tooth, top));
        for step in 0..=steps {
            let y = top + height * step as f32 / steps as f32;
            let x = match step % 2 {
                0 => right,
                _ => right - tooth,
            };
            points.push((x, y));
        }
        points.push((right - tooth, bottom));
        points.push((left + tooth, bottom));
        for step in 0..=steps {
            let y = bottom - height * step as f32 / steps as f32;
            let x = match step % 2 {
                0 => left,
                _ => left + tooth,
            };
            points.push((x, y));
        }
        sketch::fill_polygon(kit, &points, color);
    });
}

pub(crate) fn note_panel(kit: &CanvasKit<'_>, box_: Rect, shadow: Color, drop: f32, border: f32, ink: Color) {
    kit.fill_rect(
        area(box_.left() + drop, box_.top() + drop, box_.width(), box_.height()),
        shadow,
    );
    kit.fill_rect(box_, CREAM);
    dashed_rect(kit, box_, border, ink);
}

pub(crate) fn pin(kit: &CanvasKit<'_>, cx: f32, cy: f32, radius: f32, color: Color) {
    kit.circle(Point::new(cx + 3.0, cy + 5.0), radius, Color::new(0x2C, 0x2C, 0x2C, 0x2E));
    kit.circle(Point::new(cx, cy), radius, color);
    kit.circle(
        Point::new(cx - radius * 0.32, cy - radius * 0.34),
        radius * 0.3,
        Color::new(0xFF, 0xFE, 0xF5, 0xC0),
    );
}

pub(crate) fn ruled(kit: &CanvasKit<'_>, width: f32, height: f32, step: f32, ink: Color) {
    let mut y = step;
    while y < height {
        kit.fill_rect(area(0.0, y, width, 2.0), ink);
        y += step;
    }
}

pub(crate) fn holes(kit: &CanvasKit<'_>, cx: f32, ys: &[f32], radius: f32) {
    for y in ys {
        kit.circle(Point::new(cx, *y), radius, Color::new(0xE8, 0xE3, 0xD2, 0xFF));
        kit.circle(Point::new(cx, *y), radius - 3.0, CREAM);
        kit.circle(Point::new(cx, *y), radius - 2.0, Color::new(0xD8, 0xD2, 0xBE, 0xFF));
        kit.circle(Point::new(cx, *y), radius - 5.0, CREAM);
    }
}

