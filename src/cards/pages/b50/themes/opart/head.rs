use aurorix_render::skia_safe::{canvas::SrcRectConstraint, Paint, Rect};
use aurorix_render::CanvasKit;

use crate::cards::pages::b50::{header, header_stats, B50Input, STAT_DECIMALS};
use crate::cards::sketch;

use super::super::board_kicker;
use super::{area, body, display, frame, label, rule_h, vibrate, BLACK, HEAD_BOTTOM, M, W};

const CHAR: (f32, f32, f32, f32) = (M, M, 300.0, HEAD_BOTTOM - M);

const COL: f32 = 470.0;

const STAT_LEFT: f32 = 1444.0;

const STAT_PAD: f32 = 24.0;

const PLATE_RIGHT: f32 = 1404.0;

const PAIR_W: f32 = 240.0;

const PAIR_H: f32 = 46.0;

const KICKER_BASELINE: f32 = 650.0;

pub(crate) fn paint(kit: &CanvasKit<'_>, input: &B50Input) {
    character(kit, input);
    profile(kit, input);
    stats(kit, input);
    rule_h(kit, M, W - M, HEAD_BOTTOM);
    let pair_left = W - M - PAIR_W;
    let kicker_style = display(64.0, BLACK);
    let kicker = board_kicker(input);
    let kicker_text = sketch::ellipsize(kit, &kicker_style, &kicker, pair_left - M - 48.0);
    sketch::text(kit, &kicker_style, &kicker_text, M, KICKER_BASELINE, BLACK);
    vibrate(
        kit,
        area(pair_left, KICKER_BASELINE - PAIR_H, PAIR_W, PAIR_H),
    );
}

fn character(kit: &CanvasKit<'_>, input: &B50Input) {
    let theme = input.theme.b50();
    let key = input
        .badge
        .character
        .as_deref()
        .filter(|key| !key.is_empty())
        .unwrap_or(theme.character.default_key.as_str());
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
    let (x, y, width, height) = CHAR;
    let box_ = area(x, y, width, height);
    let scale = (width / cw).max(height / ch);
    let target = area(
        x + (width - cw * scale) / 2.0,
        y + height - ch * scale,
        cw * scale,
        ch * scale,
    );
    let source = Rect::from_xywh(cx, cy, cw, ch);
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    let canvas = kit.canvas();
    canvas.save();
    canvas.clip_rect(box_, aurorix_render::skia_safe::ClipOp::Intersect, true);
    canvas.draw_image_rect_with_sampling_options(
        image,
        Some((&source, SrcRectConstraint::Fast)),
        target,
        aurorix_render::sampling_for((cw, ch), target),
        &paint,
    );
    canvas.restore();
    frame(kit, box_);
}

fn profile(kit: &CanvasKit<'_>, input: &B50Input) {
    let block_bottom = player_block(kit, input).unwrap_or(M + 14.0);
    let center = (block_bottom + HEAD_BOTTOM) / 2.0;
    let number_baseline = center + 50.0;
    let label_baseline = number_baseline - 90.0;
    soft_label(kit, "POTENTIAL", COL, label_baseline, false);
    let value = match input.ptt.or(input.badge.ptt) {
        Some(ptt) => format!("{ptt:.3}"),
        None => String::from("—"),
    };
    sketch::text(
        kit,
        &body(72.0, BLACK),
        value.as_str(),
        COL,
        number_baseline,
        BLACK,
    );
    rank_stat(kit, input, label_baseline, number_baseline);
}

fn soft_label(kit: &CanvasKit<'_>, text: &str, x: f32, baseline: f32, right: bool) {
    let style = body(26.0, BLACK);
    let width = sketch::text_width(kit, &style, text);
    let start = match right {
        true => x - width,
        false => x,
    };
    sketch::text(kit, &style, text, start, baseline, BLACK);
}

fn player_block(kit: &CanvasKit<'_>, input: &B50Input) -> Option<f32> {
    let source = header::player_block_area(kit, input)?;
    if source.width() <= 0.0 || source.height() <= 0.0 {
        return None;
    }
    let top = M + 14.0;
    let scale = (PLATE_RIGHT - COL) / source.width();
    let canvas = kit.canvas();
    canvas.save();
    canvas.translate((COL - source.left() * scale, top - source.top() * scale));
    canvas.scale((scale, scale));
    header::draw_player_block(kit, input);
    canvas.restore();
    Some(top + source.height() * scale)
}

fn rank_stat(kit: &CanvasKit<'_>, input: &B50Input, label_baseline: f32, number_baseline: f32) {
    let right = PLATE_RIGHT;
    soft_label(kit, "BOT RANK", right, label_baseline, true);
    let text = match (input.bot_rank, input.bot_total) {
        (Some(rank), Some(total)) if total > 0 => format!("#{rank}/{total}"),
        (Some(rank), _) => format!("#{rank}"),
        _ => String::from("—"),
    };
    sketch::text_right(kit, &body(72.0, BLACK), text.as_str(), right, number_baseline, BLACK);
}

fn stats(kit: &CanvasKit<'_>, input: &B50Input) {
    let rows = header_stats(input, &input.board_rows(), STAT_DECIMALS);
    let shown = rows.len().clamp(1, 3);
    let right = W - M;
    let height = (HEAD_BOTTOM - M) / shown as f32;
    for index in 0..=shown {
        rule_h(kit, STAT_LEFT, right, M + height * index as f32);
    }
    for (index, (name, value)) in rows.iter().take(shown).enumerate() {
        let top = M + height * index as f32;
        label(kit, name, STAT_LEFT + STAT_PAD, top + height / 2.0 + 9.0);
        sketch::text_right(
            kit,
            &display(52.0, BLACK),
            value,
            right,
            top + height / 2.0 + 19.0,
            BLACK,
        );
    }
}
