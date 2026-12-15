use aurorix_render::skia_safe::{canvas::SrcRectConstraint, ClipOp, Paint, Point, Rect};
use aurorix_render::CanvasKit;

use crate::cards::avatar;
use crate::cards::pages::b50::{header, header_stats, B50Input, STAT_DECIMALS};
use crate::cards::player;
use crate::cards::sketch;

use crate::domain::BoardKind;

use super::{area, display, label, INK, M, PAPER, RED, W};

const KICKER_BASE: f32 = 206.0;

const KICKER_TILT: f32 = -3.0;

const KICKER_SIZE: f32 = 72.0;

const AVATAR_CX: f32 = 190.0;

const AVATAR_CY: f32 = 352.0;

const AVATAR_R: f32 = 92.0;

const PLATE_W: f32 = 1010.0;

const STAT_LABEL: f32 = 560.0;

const STAT_VALUE: f32 = 640.0;

const STAT_PITCH: f32 = 620.0;

const STAT_ROOM: f32 = 560.0;

const ART_H: f32 = 600.0;

const ART_GAP: f32 = 40.0;

pub(crate) fn paint(kit: &CanvasKit<'_>, input: &B50Input) {
    character(kit, input);
    kicker(kit, input);
    identity(kit, input);
    stats(kit, input);
}

const ABBREVIATIONS: [(&str, &str); 3] = [
    ("PURE MEMORY", "PURE MEM."),
    ("MEMORY", "MEM."),
    ("PLAYER", ""),
];

fn kicker(kit: &CanvasKit<'_>, input: &B50Input) {
    let raw = input
        .theme
        .b50()
        .kicker(input.board.map(BoardKind::as_str))
        .to_uppercase();
    let mut text = raw.as_str();
    if let Some(rest) = text.strip_prefix("PLAYER ") {
        text = rest;
    }
    let room = (W - M * 2.0 - 620.0).max(600.0);
    let mut size = KICKER_SIZE;
    let mut headline = text.to_string();
    let mut measured = sketch::text_width(kit, &display(size, INK), headline.as_str());
    if measured > room {
        for (long, short) in ABBREVIATIONS {
            headline = headline.replace(long, short);
        }
        headline = headline.replace("  ", " ");
        measured = sketch::text_width(kit, &display(size, INK), headline.as_str());
    }
    if measured > room {
        size *= room / measured;
    }
    let text = headline;
    let canvas = kit.canvas();
    canvas.save();
    canvas.rotate(KICKER_TILT, Some(Point::new(M, KICKER_BASE)));
    sketch::text(kit, &display(size, INK), text.trim(), M, KICKER_BASE, INK);
    canvas.restore();
}

fn identity(kit: &CanvasKit<'_>, input: &B50Input) {
    let badge = avatar::Avatar::new(input.badge.avatar.as_deref())
        .with_ptt(input.ptt.or(input.badge.ptt))
        .with_frame(input.rank_frame)
        .with_global_rank(input.badge.global_rank);
    let half = avatar::frame_half_width(AVATAR_R);
    let plate_h = AVATAR_R * 1.25;
    let plate = area(
        AVATAR_CX - half / 2.0,
        AVATAR_CY - plate_h / 2.0,
        PLATE_W,
        plate_h,
    );
    let banner = input.badge.banner.as_deref().filter(|key| !key.is_empty());
    let mut ink = PAPER;
    if banner.is_some() {
        ink = player::banner_plate(kit, plate, banner, false).0;
    } else {
        kit.fill_rect(plate, INK);
        super::frame(kit, plate, INK, super::RULE);
    }
    let name = match input.badge.name.trim().is_empty() {
        true => String::from("UNKNOWN"),
        false => input.badge.name.to_string(),
    };
    let left = AVATAR_CX + half * 1.05;
    let right = plate.right() - 36.0;
    let style = display(34.0, ink);
    let name = sketch::ellipsize(kit, &style, name.as_str(), right - left);
    sketch::text_center(
        kit,
        &style,
        name.as_str(),
        (left + right) / 2.0,
        plate.center_y() + plate_h * 0.19,
        ink,
    );
    avatar::draw(kit, AVATAR_CX, AVATAR_CY, AVATAR_R, &badge);
}

fn stats(kit: &CanvasKit<'_>, input: &B50Input) {
    let items: Vec<(String, String)> = header_stats(input, &input.board_rows(), STAT_DECIMALS)
        .into_iter()
        .take(3)
        .collect();
    for (index, (name, value)) in items.iter().enumerate() {
        let x = M + STAT_PITCH * index as f32;
        kit.fill_rect(area(x, STAT_LABEL - 20.0, 66.0, super::RULE), RED);
        label(kit, name.as_str(), x + 84.0, STAT_LABEL, INK);
        let style = display(46.0, INK);
        let shown = readout(value.as_str());
        let text = sketch::ellipsize(kit, &style, shown.as_str(), STAT_ROOM);
        sketch::text(kit, &style, text.as_str(), x, STAT_VALUE, INK);
    }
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
    let scale = ART_H / ch;
    let width = cw * scale;
    let target = area(W - M - ART_GAP - width, 14.0, width, ART_H);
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

fn readout(value: &str) -> String {
    if !value.contains('.') {
        return value.to_string();
    }
    match value.parse::<f64>() {
        Ok(number) if number.is_finite() => format!("{number:.4}"),
        _ => value.to_string(),
    }
}
