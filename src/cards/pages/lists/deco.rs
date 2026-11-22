use std::sync::{Mutex, OnceLock};

use aurorix_render::skia_safe::{Image, Rect};
use aurorix_render::{CanvasKit, Color};

use super::hand;
use crate::cards::core::bake;
use crate::cards::memo::Memo;

const VARIANTS: u32 = 6;

const PAD: f32 = 3.0;

static BASE: OnceLock<Mutex<Memo<Image>>> = OnceLock::new();

static LOCKED: OnceLock<Mutex<Memo<Image>>> = OnceLock::new();

static RAIL: OnceLock<Mutex<Memo<Image>>> = OnceLock::new();

static BADGE: OnceLock<Mutex<Memo<Image>>> = OnceLock::new();

static CORNER: OnceLock<Mutex<Memo<Image>>> = OnceLock::new();

static TAG: OnceLock<Mutex<Memo<Image>>> = OnceLock::new();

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

pub(super) fn card_base<F>(
    kit: &CanvasKit<'_>,
    card: Rect,
    seed: u32,
    face: Color,
    key: &str,
    shadow: f32,
    extra: F,
) where
    F: FnOnce(&CanvasKit<'_>, Rect),
{
    let area = grow(card, shadow.max(0.0).ceil() + PAD);
    let local = shift(card, area);
    let tag = format!("{key}|{}", variant(seed));
    let mut extra = Some(extra);
    let baked = bake::sheet(kit, &BASE, tag.as_str(), area.width(), area.height(), |inner| {
        hand::hard_shadow(inner, local, seed, shadow, shadow);
        let points = hand::wobble(local, seed, 1.5);
        hand::fill_shape(inner, &points, face);
        if let Some(extra) = extra.take() {
            extra(inner, local);
        }
    });
    match baked {
        Some(image) => bake::paste(kit, &image, area),
        None => {
            hand::hard_shadow(kit, card, seed, shadow, shadow);
            hand::fill_shape(kit, &hand::wobble(card, seed, 1.5), face);
            if let Some(extra) = extra.take() {
                extra(kit, card);
            }
        }
    }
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
    cx: f32,
    cy: f32,
    rx: f32,
    ry: f32,
    seed: u32,
    thick: f32,
    ink: Color,
) {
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
            local_cx,
            local_cy,
            rx,
            ry * 0.88,
            seed,
            thick,
            ink,
        );
    });
    match baked {
        Some(image) => bake::paste(kit, &image, area),
        None => {
            hand::blob(kit, cx, cy, rx, ry, seed ^ 0x77, hand::fade(hand::PAPER, 0xE8));
            hand::scribble(kit, cx, cy, rx, ry * 0.88, seed, thick, ink);
        }
    }
}

pub(super) fn corner(kit: &CanvasKit<'_>, card: Rect, size: f32, seed: u32, tone: Color) {
    let pad = 4.0;
    let area = Rect::from_xywh(
        (card.right() - size - pad).round(),
        (card.bottom() - size - pad).round(),
        (size + pad * 2.0).round(),
        (size + pad * 2.0).round(),
    );
    let local = shift(card, area);
    let tag = format!("corner|{size:.1}|{:02x}{:02x}{:02x}|{}", tone.r, tone.g, tone.b, variant(seed));
    let baked = bake::sheet(kit, &CORNER, tag.as_str(), area.width(), area.height(), |inner| {
        hand::corner_mark(inner, local, size, seed, tone);
    });
    match baked {
        Some(image) => bake::paste(kit, &image, area),
        None => hand::corner_mark(kit, card, size, seed, tone),
    }
}

pub(super) fn card_tag(
    kit: &CanvasKit<'_>,
    left: f32,
    top: f32,
    width: f32,
    height: f32,
    thick: f32,
    seed: u32,
    tone: Color,
) {
    let pad = PAD;
    let area = Rect::from_xywh(
        (left - pad).round(),
        (top - pad).round(),
        (width + pad * 2.0).round(),
        (height + pad * 2.0).round(),
    );
    let local_x = left - area.left();
    let local_y = top - area.top();
    let tag = format!(
        "tag|{width:.0}x{height:.1}x{thick:.2}|{:02x}{:02x}{:02x}|{}",
        tone.r,
        tone.g,
        tone.b,
        variant(seed)
    );
    let baked = bake::sheet(kit, &TAG, tag.as_str(), area.width(), area.height(), |inner| {
        let points = hand::tape(local_x, local_y, width, height, seed);
        hand::fill_shape(inner, &points, tone);
        hand::stroke_closed(inner, &points, thick, hand::fade(hand::PENCIL, 0x4D));
    });
    match baked {
        Some(image) => bake::paste(kit, &image, area),
        None => {
            let points = hand::tape(left, top, width, height, seed);
            hand::fill_shape(kit, &points, tone);
            hand::stroke_closed(kit, &points, thick, hand::fade(hand::PENCIL, 0x4D));
        }
    }
}
