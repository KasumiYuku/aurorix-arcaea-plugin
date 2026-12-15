use aurorix_render::skia_safe::{canvas::SrcRectConstraint, ClipOp, Paint, Point, Rect};
use aurorix_render::{CanvasKit, Color};

use crate::cards::avatar;
use crate::cards::pages::b50::{header, header_stats, B50Input, STAT_DECIMALS};
use crate::cards::sketch;

use crate::domain::BoardKind;

use super::{
    area, display, label, skewed, tag, turned, underline, CYAN, INK, M, MUTED, PANEL, ROSE, TEXT, W,
};

const KICKER_BASE: f32 = 150.0;

const KICKER_SIZE: f32 = 66.0;

const AVATAR_CX: f32 = 196.0;

const AVATAR_CY: f32 = 320.0;

const AVATAR_R: f32 = 86.0;

const NAME_X: f32 = 410.0;

const NAME_Y: f32 = 280.0;

const NAME_H: f32 = 104.0;

const STAT_LABEL: f32 = 496.0;

const STAT_VALUE: f32 = 558.0;

const STAT_LEFT: f32 = 110.0;

const STAT_PITCH: f32 = 824.0;

const STAT_ROOM: f32 = 720.0;

const STAT_TILT: f32 = -1.4;

pub(crate) fn paint(kit: &CanvasKit<'_>, input: &B50Input) {
    character(kit, input);
    kicker(kit, input);
    identity(kit, input);
    stats(kit, input);
}

fn character(kit: &CanvasKit<'_>, input: &B50Input) {
    let key = input
        .badge
        .character
        .as_deref()
        .filter(|key| !key.is_empty())
        .unwrap_or(input.theme.b50().character.default_key.as_str());
    let Ok(texture) = kit.asset(key) else {
        return;
    };
    let Some(image) = texture.image() else {
        return;
    };
    let Some((cx, cy, cw, ch)) = header::content_box_cached(image, key) else {
        return;
    };
    if cw <= 0.0 || ch <= 0.0 {
        return;
    }
    let height = 540.0;
    let scale = height / ch;
    let width = cw * scale;
    let target: Rect = area(W - M - 30.0 - width, 16.0, width, height);
    let source = Rect::from_xywh(cx, cy, cw, ch);
    let canvas = kit.canvas();
    canvas.save();
    canvas.clip_rect(target, ClipOp::Intersect, true);
    canvas.draw_image_rect_with_sampling_options(
        image,
        Some((&source, SrcRectConstraint::Fast)),
        target,
        aurorix_render::sampling_for((source.width(), source.height()), target),
        &Paint::default(),
    );
    canvas.restore();
}

fn kicker(kit: &CanvasKit<'_>, input: &B50Input) {
    let raw = input
        .theme
        .b50()
        .kicker(input.board.map(BoardKind::as_str))
        .to_uppercase();
    let text = raw.strip_prefix("PLAYER ").unwrap_or(&raw).to_string();
    let room = (W - M * 2.0 - 620.0).max(600.0);
    let mut size = KICKER_SIZE;
    let measured = sketch::text_width(kit, &display(size, ROSE), text.as_str());
    if measured > room {
        size *= room / measured;
    }
    let style = display(size, ROSE);
    let width = sketch::text_width(kit, &style, text.as_str());
    let base = KICKER_BASE + 16.0;
    super::spray_text(kit, size, ROSE, text.as_str(), M, KICKER_BASE);
    underline(kit, M + 6.0, width, base, CYAN, 0.0);
    super::drip(kit, M + width * 0.33, base, 14.0, 46.0, CYAN, 0xD2);
    super::drip(kit, M + width * 0.61, base, 10.0, 28.0, CYAN, 0xBE);
    super::drip(kit, M + width * 0.82, base, 14.0, 36.0, CYAN, 0xAC);
}

fn identity(kit: &CanvasKit<'_>, input: &B50Input) {
    let badge = avatar::Avatar::new(input.badge.avatar.as_deref())
        .with_ptt(input.ptt.or(input.badge.ptt))
        .with_frame(input.rank_frame)
        .with_global_rank(input.badge.global_rank);
    let name = match input.badge.name.trim().is_empty() {
        true => String::from("UNKNOWN"),
        false => input.badge.name.to_string(),
    };
    let style = display(34.0, TEXT);
    let measured = sketch::text_width(kit, &style, name.as_str());
    let width = (measured + 68.0).clamp(300.0, 1080.0);
    let rect: Rect = area(NAME_X, NAME_Y, width, NAME_H);
    let pivot = Point::new(rect.center_x(), rect.center_y());
    turned(kit, -1.5, pivot, || {
        tag(kit, rect, ROSE, CYAN, PANEL);
        let shown = sketch::ellipsize(kit, &style, name.as_str(), width - 60.0);
        skewed(kit, -2.5, pivot, || {
            let baseline = NAME_Y + NAME_H * 0.5 + sketch::ink_center(kit, &style, shown.as_str());
            super::spray_text(kit, 34.0, TEXT, shown.as_str(), NAME_X + 34.0, baseline);
        });
        super::drips(kit, rect.right() - 20.0, rect.bottom() - 4.0, ROSE, CYAN);
    });
    if !input.friend_code.is_empty() {
        let text = format!("ID {}", input.friend_code);
        chip(kit, rect.right() + 44.0, text.as_str(), CYAN);
    }
    avatar::draw(kit, AVATAR_CX, AVATAR_CY, AVATAR_R, &badge);
}

fn chip(kit: &CanvasKit<'_>, left: f32, text: &str, fill: Color) -> f32 {
    let style = display(26.0, INK);
    let measured = sketch::text_width(kit, &style, text);
    let height = 84.0;
    let top = NAME_Y + 14.0;
    let rect: Rect = area(left, top, measured + 84.0, height);
    let pivot = Point::new(rect.center_x(), rect.center_y());
    let baseline = top + height * 0.5 + sketch::ink_center(kit, &style, text);
    turned(kit, -1.0, pivot, || {
        tag(kit, rect, INK, ROSE, fill);
        sketch::text(kit, &style, text, left + 42.0, baseline, INK);
    });
    left + measured + 84.0 + 30.0
}

fn stats(kit: &CanvasKit<'_>, input: &B50Input) {
    let items: Vec<(String, String)> = header_stats(input, &input.board_rows(), STAT_DECIMALS)
        .into_iter()
        .take(3)
        .collect();
    for (index, (name, value)) in items.iter().enumerate() {
        let x = STAT_LEFT + STAT_PITCH * index as f32;
        let pivot = Point::new(x, STAT_VALUE);
        turned(kit, STAT_TILT, pivot, || {
            label(kit, name.as_str(), x, STAT_LABEL, MUTED);
            let style = display(36.0, super::spray(index));
            let shown = readout(value.as_str());
            let text = sketch::ellipsize(kit, &style, shown.as_str(), STAT_ROOM);
            super::spray_text(kit, 36.0, super::spray(index), text.as_str(), x, STAT_VALUE);
            super::underline(
                kit,
                x,
                sketch::text_width(kit, &style, text.as_str()),
                STAT_VALUE + 12.0,
                super::shade(index),
                1.5,
            );
        });
    }
}

fn readout(value: &str) -> String {
    if !value.contains('.') {
        return value.to_string();
    }
    match value.parse::<f64>() {
        Ok(number) if number.is_finite() => format!("{number:.4}"),
        _ => value.to_string(),
    }
}
