use aurorix_render::skia_safe::{canvas::SrcRectConstraint, ClipOp, Paint, Rect};
use aurorix_render::CanvasKit;

use crate::cards::avatar;
use crate::cards::pages::b50::{header, header_stats, B50Input, STAT_DECIMALS};
use crate::cards::sketch;

use super::super::board_name;
use super::{
    area, bevel, grass_block, mono, slot, ART_BG, FAINT, M, MUTED,
    PANEL, PLATE_BOTTOM, PLATE_TOP, TEXT, TITLE_H, TITLE_TOP, W,
};

const AVATAR_CX: f32 = 182.0;

const AVATAR_CY: f32 = 286.0;

const AVATAR_R: f32 = 74.0;

const NAME_X: f32 = 380.0;

const NAME_LIMIT: f32 = 1480.0;

const NAME_BASE: f32 = 282.0;

const CODE_BASE: f32 = 344.0;

const STAT_TOP: f32 = 424.0;

const STAT_H: f32 = 92.0;

const STAT_COLS: usize = 3;

const STAT_LABEL: f32 = 38.0;

const STAT_VALUE: f32 = 78.0;

const LABEL_BASE: f32 = 186.0;

const STAT_LEFT: f32 = M + 24.0;

const STAT_GAP: f32 = 16.0;

const ART_TOP: f32 = 164.0;

const ART_H: f32 = 352.0;

const ART_W: f32 = 480.0;

const ART_RIGHT_GAP: f32 = 40.0;

pub(crate) fn paint(kit: &CanvasKit<'_>, input: &B50Input) {
    title(kit, input);
    let plate = area(M, PLATE_TOP, W - M * 2.0, PLATE_BOTTOM - PLATE_TOP);
    bevel(kit, plate, PANEL);
    grass_block(kit, M + 24.0, LABEL_BASE - 22.0, 24.0);
    sketch::text(
        kit,
        &mono(20.0, FAINT),
        "PLAYER",
        M + 60.0,
        LABEL_BASE,
        FAINT,
    );
    identity(kit, input);
    profile(kit, input);
    character(kit, input);
}

fn title(kit: &CanvasKit<'_>, input: &B50Input) {
    let name = board_name(input);
    let bar = area(M, TITLE_TOP, W - M * 2.0, TITLE_H);
    bevel(kit, bar, PANEL);
    grass_block(kit, M + 22.0, TITLE_TOP + 20.0, 32.0);
    let code = format!("ARC-{name}");
    let code_style = mono(32.0, TEXT);
    let code_text = sketch::ellipsize(kit, &code_style, code.as_str(), W - M - 300.0);
    sketch::text(
        kit,
        &code_style,
        code_text.as_str(),
        M + 68.0,
        TITLE_TOP + 48.0,
        TEXT,
    );
    sketch::text_right(
        kit,
        &mono(24.0, MUTED),
        name.as_str(),
        W - M - 24.0,
        TITLE_TOP + 48.0,
        MUTED,
    );
}

fn identity(kit: &CanvasKit<'_>, input: &B50Input) {
    let badge = avatar::Avatar::new(input.badge.avatar.as_deref())
        .with_ptt(input.ptt.or(input.badge.ptt))
        .with_frame(input.rank_frame)
        .with_global_rank(input.badge.global_rank);
    avatar::draw(kit, AVATAR_CX, AVATAR_CY, AVATAR_R, &badge);
    let name_style = mono(48.0, TEXT);
    let name = match input.badge.name.trim().is_empty() {
        true => String::from("UNKNOWN"),
        false => input.badge.name.to_string(),
    };
    let name = sketch::ellipsize(kit, &name_style, name.as_str(), NAME_LIMIT - NAME_X);
    sketch::text(kit, &name_style, name.as_str(), NAME_X, NAME_BASE, TEXT);
    let code = spaced_code(input.friend_code.as_str());
    sketch::text(kit, &mono(32.0, MUTED), code.as_str(), NAME_X, CODE_BASE, MUTED);
}

fn spaced_code(code: &str) -> String {
    let digits: Vec<char> = code.chars().filter(|ch| ch.is_ascii_digit()).collect();
    if digits.is_empty() {
        return String::from("--- --- ---");
    }
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, ch) in digits.iter().enumerate() {
        let remain = digits.len() - index;
        if index > 0 && remain.is_multiple_of(3) {
            out.push(' ');
        }
        out.push(*ch);
    }
    out
}

fn profile(kit: &CanvasKit<'_>, input: &B50Input) {
    let items: Vec<(String, String)> = header_stats(input, &input.board_rows(), STAT_DECIMALS)
        .into_iter()
        .take(STAT_COLS)
        .collect();
    let right = W - M - ART_RIGHT_GAP - ART_W - 16.0;
    let pitch = (right - STAT_LEFT) / STAT_COLS as f32;
    let width = pitch - STAT_GAP;
    let label_style = mono(24.0, FAINT);
    let value_style = mono(40.0, TEXT);
    for (index, (name, value)) in items.iter().enumerate() {
        let cell = area(STAT_LEFT + pitch * index as f32, STAT_TOP, width, STAT_H);
        slot(kit, cell);
        let label = sketch::ellipsize(kit, &label_style, name.as_str(), width - 48.0);
        sketch::text(
            kit,
            &label_style,
            label.as_str(),
            cell.left() + 24.0,
            STAT_TOP + STAT_LABEL,
            MUTED,
        );
        let value = readout(value.as_str());
        let value = sketch::ellipsize(kit, &value_style, value.as_str(), width - 48.0);
        sketch::text_right(
            kit,
            &value_style,
            value.as_str(),
            cell.right() - 24.0,
            STAT_TOP + STAT_VALUE,
            TEXT,
        );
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

fn character(kit: &CanvasKit<'_>, input: &B50Input) {
    let theme = input.theme.b50();
    let key = input
        .badge
        .character
        .as_deref()
        .filter(|key| !key.is_empty())
        .unwrap_or(theme.character.default_key.as_str());
    let box_ = area(W - M - ART_RIGHT_GAP - ART_W, ART_TOP, ART_W, ART_H);
    bevel(kit, box_, ART_BG);
    texture_lines(kit, box_);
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
    let inner = area(
        box_.left() + 12.0,
        box_.top() + 12.0,
        box_.width() - 24.0,
        box_.height() - 24.0,
    );
    let scale = (inner.width() / cw).min(inner.height() / ch);
    let target = area(
        inner.left() + (inner.width() - cw * scale) / 2.0,
        inner.top() + inner.height() - ch * scale,
        cw * scale,
        ch * scale,
    );
    let source = Rect::from_xywh(cx, cy, cw, ch);
    let canvas = kit.canvas();
    canvas.save();
    canvas.clip_rect(inner, ClipOp::Intersect, true);
    canvas.draw_image_rect_with_sampling_options(
        image,
        Some((&source, SrcRectConstraint::Fast)),
        target,
        aurorix_render::skia_safe::SamplingOptions::from(
            aurorix_render::skia_safe::FilterMode::Linear,
        ),
        &Paint::default(),
    );
    canvas.restore();
}

fn texture_lines(kit: &CanvasKit<'_>, box_: Rect) {
    let mut x = box_.left() + 32.0;
    while x < box_.right() - 8.0 {
        kit.fill_rect(
            area(x.round(), box_.top() + 8.0, 2.0, box_.height() - 16.0),
            super::BG_ALT,
        );
        x += 32.0;
    }
    let mut y = box_.top() + 32.0;
    while y < box_.bottom() - 8.0 {
        kit.fill_rect(
            area(box_.left() + 8.0, y.round(), box_.width() - 16.0, 2.0),
            super::BG_ALT,
        );
        y += 32.0;
    }
}
