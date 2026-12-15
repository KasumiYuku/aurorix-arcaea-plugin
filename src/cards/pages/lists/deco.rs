use std::sync::OnceLock;

use aurorix_render::skia_safe::{Image, Rect};
use aurorix_render::{CanvasKit, Color};

use super::hand;
use crate::cards::core::bake;
use crate::cards::memo::Memo;

const VARIANTS: u32 = 6;

const PAD: f32 = 3.0;

static LOCKED: OnceLock<Memo<Image>> = OnceLock::new();

static RAIL: OnceLock<Memo<Image>> = OnceLock::new();

static BADGE: OnceLock<Memo<Image>> = OnceLock::new();

fn variant(seed: u32) -> u32 {
    (seed ^ (seed >> 11)).wrapping_mul(0x9E37_79B9) % VARIANTS
}

fn grow(area: Rect, pad: f32) -> Rect {
    Rect::from_xywh(
        (area.left() - pad).round(),
        (area.top() - pad).round(),
        (area.width() + pad * 2.0).round(),
        (area.height() + pad * 2.0).round(),
    )
}

fn shift(area: Rect, origin: Rect) -> Rect {
    Rect::from_xywh(
        area.left() - origin.left(),
        area.top() - origin.top(),
        area.width(),
        area.height(),
    )
}


pub(super) fn locked(kit: &CanvasKit<'_>, box_: Rect) {
    let area = grow(box_, PAD + 2.0);
    let local = shift(box_, area);
    let seed = hand::seed_of(box_.left(), box_.top(), 11);
    let tag = format!("locked|{}", variant(seed));
    let baked = bake::sheet(kit, &LOCKED, tag.as_str(), area.width(), area.height(), |inner| {
        let points = hand::wobble(local, seed, 1.8);
        hand::clip_shape(inner, &points, || {
            hand::fill_shape(inner, &points, hand::fade(hand::PENCIL, 0x0B));
            hand::cross_hatch(inner, local, 13.0, hand::fade(hand::PENCIL, 0x17));
        });
        hand::dash_shape(inner, &points, 1.8, 8.0, 6.0, hand::fade(hand::PENCIL, 0x7A));
    });
    match baked {
        Some(image) => bake::paste(kit, &image, area),
        None => {
            let points = hand::wobble(box_, seed, 1.8);
            hand::clip_shape(kit, &points, || {
                hand::fill_shape(kit, &points, hand::fade(hand::PENCIL, 0x0B));
                hand::cross_hatch(kit, box_, 13.0, hand::fade(hand::PENCIL, 0x17));
            });
            hand::dash_shape(kit, &points, 1.8, 8.0, 6.0, hand::fade(hand::PENCIL, 0x7A));
        }
    }
}

pub(super) fn rail(kit: &CanvasKit<'_>, area: Rect, seed: u32, k: f32) {
    let box_ = grow(area, PAD + 2.0);
    let local = shift(area, box_);
    let tag = format!("rail|{k:.2}|{}", variant(seed));
    let baked = bake::sheet(kit, &RAIL, tag.as_str(), box_.width(), box_.height(), |inner| {
        let points = hand::wobble(local, seed, 2.2);
        hand::clip_shape(inner, &points, || {
            hand::fill_shape(inner, &points, hand::fade(hand::PAPER, 0x8C));
            hand::cross_hatch(inner, local, 16.0, hand::fade(hand::PENCIL, 0x12));
        });
        hand::dash_shape(
            inner,
            &points,
            2.0 * k,
            9.0 * k,
            7.0 * k,
            hand::fade(hand::PENCIL, 0xB0),
        );
    });
    match baked {
        Some(image) => bake::paste(kit, &image, box_),
        None => {
            let points = hand::wobble(area, seed, 2.2);
            hand::clip_shape(kit, &points, || {
                hand::fill_shape(kit, &points, hand::fade(hand::PAPER, 0x8C));
                hand::cross_hatch(kit, area, 16.0, hand::fade(hand::PENCIL, 0x12));
            });
            hand::dash_shape(
                kit,
                &points,
                2.0 * k,
                9.0 * k,
                7.0 * k,
                hand::fade(hand::PENCIL, 0xB0),
            );
        }
    }
}

pub(super) fn badge(
    kit: &CanvasKit<'_>,
    center: (f32, f32),
    radii: (f32, f32),
    seed: u32,
    thick: f32,
    ink: Color,
) {
    let (cx, cy) = center;
    let (rx, ry) = radii;
    let pad = thick + PAD;
    let area = grow(
        Rect::from_xywh(cx - rx, cy - ry, rx * 2.0, ry * 2.0),
        pad + rx * 0.08,
    );
    let local_cx = cx - area.left();
    let local_cy = cy - area.top();
    let tag = format!(
        "badge|{:02x}{:02x}{:02x}|{thick:.1}|{}",
        ink.r,
        ink.g,
        ink.b,
        variant(seed)
    );
    let baked = bake::sheet(kit, &BADGE, tag.as_str(), area.width(), area.height(), |inner| {
        hand::blob(
            inner,
            local_cx,
            local_cy,
            rx,
            ry,
            seed ^ 0x77,
            hand::fade(hand::PAPER, 0xE8),
        );
        hand::scribble(
            inner,
            (local_cx, local_cy),
            (rx, ry * 0.88),
            seed,
            thick,
            ink,
        );
    });
    match baked {
        Some(image) => bake::paste(kit, &image, area),
        None => {
            hand::blob(kit, cx, cy, rx, ry, seed ^ 0x77, hand::fade(hand::PAPER, 0xE8));
            hand::scribble(kit, (cx, cy), (rx, ry * 0.88), seed, thick, ink);
        }
    }
}
