use aurorix_render::skia_safe::Rect;
use aurorix_render::CanvasKit;

use crate::cards::avatar::{self, Avatar};
use crate::cards::pages::b50::{header_stats, B50Input, STAT_DECIMALS};
use crate::cards::sketch;
use crate::domain::BoardKind;

use super::{
    area, band, mono, rule, serif, AVATAR_CX, AVATAR_CY, AVATAR_R, BORDER, CHARACTER_HEIGHT,
    CHARACTER_KEY, CHARACTER_RESERVE, CHARACTER_TOP, CONTENT_W, EDGE, HEAD_CELL, HEAD_RULE, INK,
    KICKER_BASE, KICKER_SIZE, M, NAME_BASE, NAME_SIZE, PAPER, STAT_H, STAT_LABEL_SIZE, STAT_SIZE,
    STAT_TOP, TEXT_X,
};

pub(crate) fn paint(kit: &CanvasKit<'_>, input: &B50Input) {
    character(kit, input);
    face(kit, input);
    identity(kit, input);
    stats(kit, input);
    rule(kit, M, HEAD_RULE, CONTENT_W);
}

fn face(kit: &CanvasKit<'_>, input: &B50Input) {
    let frame = avatar::resolved_frame(
        input.badge.ptt,
        input.rank_frame.or(input.badge.frame),
    );
    let face = Avatar::new(input.badge.avatar.as_deref())
        .with_ptt(input.ptt.or(input.badge.ptt))
        .with_frame(frame);
    avatar::draw(kit, AVATAR_CX, AVATAR_CY, AVATAR_R, &face);
}

fn character(kit: &CanvasKit<'_>, input: &B50Input) {
    let key = input
        .badge
        .character
        .as_deref()
        .filter(|key| !key.is_empty())
        .unwrap_or(CHARACTER_KEY);
    let Ok(texture) = kit.asset(key) else {
        return;
    };
    let Some(image) = texture.image() else {
        return;
    };
    let Some((bx, by, bw, bh)) = crate::cards::pages::b50::header::content_box_cached(image, key)
    else {
        return;
    };
    if bw <= 0.0 || bh <= 0.0 {
        return;
    }
    let bounds = Rect::from_xywh(bx, by, bw, bh);
    let scale = (CHARACTER_HEIGHT / bh).min(CHARACTER_RESERVE / bw);
    let width = (bw * scale).round().max(1.0);
    let height = (bh * scale).round().max(1.0);
    let dst = area(
        M + CONTENT_W - width,
        CHARACTER_TOP + CHARACTER_HEIGHT - height,
        width,
        height,
    );
    sketch::paste_crop_clip(kit, key, bounds, dst);
}

fn room() -> f32 {
    M + CONTENT_W - CHARACTER_RESERVE - TEXT_X
}

fn identity(kit: &CanvasKit<'_>, input: &B50Input) {
    let name = input.badge.name.trim();
    let name = match name.is_empty() {
        true => "UNKNOWN",
        false => name,
    };
    let style = serif(NAME_SIZE, INK);
    let text = sketch::ellipsize(kit, &style, name, room());
    sketch::text(kit, &style, text.as_str(), TEXT_X, NAME_BASE, INK);

    let skin = input.theme.b50();
    let headline = skin
        .kicker(input.board.map(BoardKind::as_str))
        .to_uppercase();
    let kicker = serif(KICKER_SIZE, INK);
    let label = sketch::ellipsize(kit, &kicker, headline.as_str(), room());
    sketch::text(kit, &kicker, label.as_str(), TEXT_X, KICKER_BASE, INK);
}

fn stats(kit: &CanvasKit<'_>, input: &B50Input) {
    let rows = input.board_rows();
    let items = header_stats(input, rows.as_slice(), STAT_DECIMALS);
    if items.is_empty() {
        return;
    }
    let width = room();
    let col = width / items.len() as f32;
    let head_h = STAT_H / 2.0;
    let top = STAT_TOP;
    let bottom = STAT_TOP + STAT_H;
    band(kit, TEXT_X, top, width, STAT_H, PAPER);
    band(kit, TEXT_X, top, width, head_h, HEAD_CELL);
    for index in 0..=items.len() {
        let x = TEXT_X + index as f32 * col - BORDER / 2.0;
        band(kit, x, top - BORDER / 2.0, BORDER, STAT_H + BORDER, EDGE);
    }
    band(kit, TEXT_X - BORDER / 2.0, top, width + BORDER, BORDER, EDGE);
    band(
        kit,
        TEXT_X - BORDER / 2.0,
        top + head_h - BORDER / 2.0,
        width + BORDER,
        BORDER,
        EDGE,
    );
    band(
        kit,
        TEXT_X - BORDER / 2.0,
        bottom - BORDER / 2.0,
        width + BORDER,
        BORDER,
        EDGE,
    );

    let label_style = serif(STAT_LABEL_SIZE, INK);
    let value_style = mono(STAT_SIZE, INK);
    for (index, (label, value)) in items.iter().enumerate() {
        let cx = TEXT_X + index as f32 * col + col / 2.0;
        let title = sketch::ellipsize(kit, &label_style, label.as_str(), col - 24.0);
        let label_base = top + head_h / 2.0 + STAT_LABEL_SIZE * 0.34;
        sketch::text_center(kit, &label_style, title.as_str(), cx, label_base, INK);
        let text = sketch::ellipsize(kit, &value_style, value.as_str(), col - 24.0);
        let value_base = top + head_h * 1.5 + STAT_SIZE * 0.34;
        sketch::text_center(kit, &value_style, text.as_str(), cx, value_base, INK);
    }
}
