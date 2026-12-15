use super::*;

use aurorix_plugin::RenderCard;
use aurorix_render::{CanvasKit, Color, RenderRequest, TextStyle};
use crate::cards::{CardKind, sketch};
use crate::cards::theme;
use crate::cards::widgets;
use crate::domain::suggest::SuggestHint;
use crate::model::Grade;

pub const SUGGEST_WIDTH: i32 = 1400;

pub(super) const PUSH_K: f32 = 1400.0 / 1120.0;

const PUSH_W: f32 = 1120.0 * PUSH_K * K;

pub(super) const PUSH_PAD_L: f32 = 36.0 * PUSH_K * K;

const PUSH_PAD_R: f32 = 36.0 * PUSH_K * K;

const PUSH_RIGHT: f32 = PUSH_W - PUSH_PAD_R;

const PUSH_TITLE_BASE: f32 = 56.0 * K;

const PUSH_TITLE_SIZE: f32 = 32.0 * K;

const PUSH_SUB_BASE: f32 = 80.0 * K;

const PUSH_SUB_SIZE: f32 = 13.0 * K;

const PUSH_SUB_GAP: f32 = 10.0 * K;

const PUSH_GRID_TOP: f32 = 126.0 * PUSH_K * K;

pub(super) const PUSH_CARD_W: f32 = 253.0 * PUSH_K * K;

pub(super) const PUSH_CARD_H: f32 = 98.0 * PUSH_K * K;

const PUSH_CARD_GAP_X: f32 = 12.0 * PUSH_K * K;

const PUSH_CARD_GAP_Y: f32 = 12.0 * PUSH_K * K;

const PUSH_CARD_R: f32 = 8.0 * PUSH_K * K;

const PUSH_CARD_COLS: usize = 4;

const PUSH_CARD_STEP_X: f32 = PUSH_CARD_W + PUSH_CARD_GAP_X;

const PUSH_CARD_STEP_Y: f32 = PUSH_CARD_H + PUSH_CARD_GAP_Y;

const PUSH_LEVEL_BAR_X: f32 = PUSH_PAD_L;

const PUSH_LEVEL_BAR_W: f32 = 5.0 * PUSH_K * K;

const PUSH_LEVEL_BAR_H: f32 = 16.0 * PUSH_K * K;

const PUSH_LEVEL_LABEL_X: f32 = 52.0 * PUSH_K * K;

const PUSH_LEVEL_COUNT_X: f32 = 122.0 * PUSH_K * K;

const PUSH_LEVEL_BASE: f32 = 14.0 * PUSH_K * K;

const PUSH_LEVEL_LABEL_SIZE: f32 = 15.0 * PUSH_K * K;

const PUSH_LEVEL_COUNT_SIZE: f32 = 13.0 * PUSH_K * K;

pub(super) const PUSH_LEVEL_H: f32 = 26.0 * PUSH_K * K;

const PUSH_GROUP_TAIL: f32 = 14.0 * PUSH_K * K;

const PUSH_CARD_SPLIT_Y: f32 = 58.0 * PUSH_K * K;

const PUSH_CARD_ICE_W: f32 = 170.0 * PUSH_K * K;

const PUSH_CARD_LEAN_X: f32 = 158.0 * PUSH_K * K;

pub(super) const PUSH_CARD_PAD_X: f32 = 10.0 * PUSH_K * K;

const PUSH_GRADE_CX: f32 = 210.0 * PUSH_K * K;

const PUSH_GRADE_CY: f32 = PUSH_CARD_SPLIT_Y / 2.0;

const PUSH_GRADE_SZ: f32 = 26.0 * PUSH_K * K;

const PUSH_THUMB_X: f32 = 10.0 * PUSH_K * K;

const PUSH_THUMB_Y: f32 = 8.0 * PUSH_K * K;

const PUSH_THUMB_SIZE: f32 = 42.0 * PUSH_K * K;

const PUSH_THUMB_R: f32 = 6.0 * PUSH_K * K;

const PUSH_TITLE_COL_X: f32 = 60.0 * PUSH_K * K;

const PUSH_CARD_TITLE_BASE: f32 = 21.0 * PUSH_K * K;

const PUSH_TITLE_SZ: f32 = 13.0 * PUSH_K * K;

const PUSH_TITLE_W: f32 = 108.0 * PUSH_K * K;

const PUSH_META_BASE: f32 = 49.0 * PUSH_K * K;

const PUSH_META_SZ: f32 = 11.0 * PUSH_K * K;

const PUSH_CONST_TEXT_X: f32 = 60.0 * PUSH_K * K;

const PUSH_RANK_TEXT_X: f32 = 86.0 * PUSH_K * K;

pub(super) const PUSH_TARGET_BASE: f32 = 75.0 * PUSH_K * K;

pub(super) const PUSH_TARGET_SZ: f32 = 20.0 * PUSH_K * K;

const PUSH_FROM_BASE: f32 = 90.0 * PUSH_K * K;

const PUSH_FROM_SZ: f32 = 10.0 * PUSH_K * K;

pub(super) const PUSH_DELTA_CX: f32 = 210.0 * PUSH_K * K;

pub(super) const PUSH_DELTA_BASE: f32 = 83.0 * PUSH_K * K;

pub(super) const PUSH_DELTA_SZ: f32 = 18.0 * PUSH_K * K;

const PUSH_PICK_BAR_W: f32 = 3.0 * PUSH_K * K;

const PUSH_FOOT_GAP: f32 = 16.0 * PUSH_K * K;

const PUSH_FOOT_SZ: f32 = 11.0 * PUSH_K * K;

const PUSH_BOTTOM_PAD: f32 = 48.0 * PUSH_K * K;

const SLOT_BASE: Color = Color::new(0xE2, 0xE9, 0xF2, 0xFF);

const SLOT_LINE: Color = Color::new(0xD5, 0xE0, 0xED, 0xFF);

const SLOT_HI: Color = Color::new(0xFF, 0xFF, 0xFF, 0xD9);

const PUSH_TITLE: &str = "UPSCORE TARGETS";

fn font_score(size: f32, color: Color) -> TextStyle {
    st(theme::FONT_SOFT, size, color)
}

fn hint_note_text(hint: &SuggestHint) -> String {
    if !hint.notes.known {
        return String::new();
    }
    let mut parts: Vec<String> = Vec::new();
    if hint.notes.lost_use > 0 {
        parts.push(format!("-{}L", hint.notes.lost_use));
    }
    if hint.notes.far_use > 0 {
        parts.push(format!("-{}F", hint.notes.far_use));
    }
    parts.join(" ")
}

pub(super) fn push_plan(input: &SuggestInput) -> PushPlan {
    let mut plan = PushPlan::default();
    let mut y = PUSH_GRID_TOP;
    for group in &input.board.groups {
        let count = group.hints.len();
        if count == 0 {
            continue;
        }
        let top = y;
        y += PUSH_LEVEL_H;
        let first = plan.cards.len();
        for index in 0..count {
            let col = index % PUSH_CARD_COLS;
            let row = index / PUSH_CARD_COLS;
            plan.cards.push((
                PUSH_PAD_L + col as f32 * PUSH_CARD_STEP_X,
                y + row as f32 * PUSH_CARD_STEP_Y,
            ));
        }
        let rows = count.div_ceil(PUSH_CARD_COLS);
        y += rows as f32 * PUSH_CARD_STEP_Y + PUSH_GROUP_TAIL;
        plan.groups.push(PushGroupPlan { top, first, count });
    }
    plan.foot_y = y + PUSH_FOOT_GAP;
    plan.height = y + PUSH_BOTTOM_PAD;
    plan
}

fn push_group_slots(plan: PushGroupPlan) -> Vec<(f32, f32)> {
    let slots = (PUSH_CARD_COLS - plan.count % PUSH_CARD_COLS) % PUSH_CARD_COLS;
    if slots == 0 || plan.count == 0 {
        return Vec::new();
    }
    let rows = plan.count.div_ceil(PUSH_CARD_COLS);
    let first = PUSH_CARD_COLS - slots;
    let y = plan.top + PUSH_LEVEL_H + (rows as f32 - 1.0) * PUSH_CARD_STEP_Y;
    (0..slots)
        .map(|index| (PUSH_PAD_L + (first + index) as f32 * PUSH_CARD_STEP_X, y))
        .collect()
}

pub fn suggest_size(input: &SuggestInput) -> (i32, i32) {
    (SUGGEST_WIDTH, clamp_height(push_plan(input).height))
}

pub fn suggest_request(input: &SuggestInput) -> RenderRequest {
    let (width, height) = suggest_size(input);
    request_for(width, height)
}

pub fn suggest_card(input: SuggestInput) -> RenderCard {
    let request = suggest_request(&input);
    let label = format!(
        "{} {}x{}",
        CardKind::Suggest.label(),
        request.width,
        request.height
    );
    let cache_key = crate::cards::memo::fingerprint("suggest", &input);
    RenderCard::new(request, label, move |kit| paint_suggest(kit, &input)).with_cache_key(cache_key)
}

fn push_empty_slot(kit: &CanvasKit<'_>, x: f32, y: f32) {
    let box_ = area(x, y, PUSH_CARD_W, PUSH_CARD_H);
    sketch::clip_round(kit, box_, PUSH_CARD_R, || {
        sketch::fill_round(kit, box_, PUSH_CARD_R, fade(SLOT_BASE));
        hatch(kit, box_, 11, 2, fade(SLOT_LINE));
        kit.fill_rect(
            area(box_.left(), box_.bottom() - 2.0, box_.width(), 2.0),
            fade(SLOT_HI),
        );
        kit.fill_rect(
            area(box_.right() - 2.0, box_.top(), 2.0, box_.height()),
            fade(SLOT_HI),
        );
    });
}

pub(super) fn push_rank_arrow(hint: &SuggestHint) -> String {
    if !hint.has_score {
        return format!("NEW {PUSH_ARROW} B{}", hint.target_rank);
    }
    format!("#{} {PUSH_ARROW} B{}", hint.rank, hint.target_rank)
}

fn push_from_line(hint: &SuggestHint) -> String {
    if !hint.has_score {
        return String::from("NO RECORD");
    }
    let base = format!("from {}", thousands(hint.score));
    let judge = hint_note_text(hint);
    match (judge.is_empty(), hint.notes.short) {
        (true, true) => format!("{base} · 大P"),
        (true, false) => base,
        (false, true) => format!("{base} {PUSH_ARROW} {judge} · 大P"),
        (false, false) => format!("{base} {PUSH_ARROW} {judge}"),
    }
}

pub(super) fn push_delta_text(hint: &SuggestHint) -> String {
    if !hint.has_score {
        return String::from("NEW");
    }
    format!("+{}", thousands(hint.delta.max(0)))
}

fn push_card(kit: &CanvasKit<'_>, x: f32, y: f32, hint: &SuggestHint) {
    let card = area(x, y, PUSH_CARD_W, PUSH_CARD_H);
    sketch::clip_round(kit, card, PUSH_CARD_R, || {
        kit.fill_rect(card, fade(PUSH_CARD_WHITE));
        kit.fill_rect(
            area(
                x,
                y + PUSH_CARD_SPLIT_Y,
                PUSH_CARD_ICE_W,
                PUSH_CARD_H - PUSH_CARD_SPLIT_Y,
            ),
            fade(PUSH_CARD_ICE),
        );
        sketch::fill_polygon(
            kit,
            &[
                (x + PUSH_CARD_ICE_W, y + PUSH_CARD_SPLIT_Y),
                (x + PUSH_CARD_W, y + PUSH_CARD_SPLIT_Y),
                (x + PUSH_CARD_W, y + PUSH_CARD_H),
                (x + PUSH_CARD_LEAN_X, y + PUSH_CARD_H),
            ],
            fade(PUSH_ACCENT_BG),
        );
        if hint.pick {
            kit.fill_rect(
                area(
                    x,
                    y + PUSH_CARD_SPLIT_Y,
                    PUSH_PICK_BAR_W,
                    PUSH_CARD_H - PUSH_CARD_SPLIT_Y,
                ),
                fade(PUSH_ACCENT),
            );
        }
    });
    let thumb = area(
        x + PUSH_THUMB_X,
        y + PUSH_THUMB_Y,
        PUSH_THUMB_SIZE,
        PUSH_THUMB_SIZE,
    );
    if kit
        .draw_asset_cover(&thumb_key(&hint.song_id), thumb, PUSH_THUMB_R)
        .is_err()
    {
        sketch::fill_round(kit, thumb, PUSH_THUMB_R, PUSH_CARD_ICE);
    }
    widgets::grade_badge(
        kit,
        x + PUSH_GRADE_CX,
        y + PUSH_GRADE_CY,
        PUSH_GRADE_SZ,
        hint.has_score.then(|| Grade::from_score(hint.score)),
    );
    let title_style = font_display(PUSH_TITLE_SZ, PUSH_INK);
    if !hint.title.is_empty() {
        let text = sketch::ellipsize(kit, &title_style, &hint.title, PUSH_TITLE_W);
        sketch::text(
            kit,
            &title_style,
            &text,
            x + PUSH_TITLE_COL_X,
            y + PUSH_CARD_TITLE_BASE,
            PUSH_INK,
        );
    }
    let cons = if hint.constant > 0.0 {
        format!("{:.1}", hint.constant)
    } else {
        String::from("—")
    };
    sketch::text(
        kit,
        &font_display(PUSH_META_SZ, PUSH_ACCENT),
        &cons,
        x + PUSH_CONST_TEXT_X,
        y + PUSH_META_BASE,
        PUSH_ACCENT,
    );
    let rank_base = y + PUSH_META_BASE;
    if hint.pick {
        sketch::diamond(
            kit,
            x + PUSH_RANK_TEXT_X + 2.5 * PUSH_K * K,
            rank_base - 3.5 * PUSH_K * K,
            2.6 * PUSH_K * K,
            PUSH_ACCENT,
        );
        sketch::text(
            kit,
            &font_display(PUSH_META_SZ, PUSH_INK_SUB),
            &push_rank_arrow(hint),
            x + PUSH_RANK_TEXT_X + 6.0 * PUSH_K * K,
            rank_base,
            PUSH_INK_SUB,
        );
    } else {
        sketch::text(
            kit,
            &font_display(PUSH_META_SZ, PUSH_INK_SUB),
            &format!("· {}", push_rank_arrow(hint)),
            x + PUSH_RANK_TEXT_X,
            rank_base,
            PUSH_INK_SUB,
        );
    }
    sketch::text(
        kit,
        &font_score(PUSH_TARGET_SZ, PUSH_INK),
        &thousands(hint.target),
        x + PUSH_CARD_PAD_X,
        y + PUSH_TARGET_BASE,
        PUSH_INK,
    );
    sketch::text(
        kit,
        &font_text(PUSH_FROM_SZ, PUSH_INK_SUB),
        &push_from_line(hint),
        x + PUSH_CARD_PAD_X,
        y + PUSH_FROM_BASE,
        PUSH_INK_SUB,
    );
    sketch::text_center(
        kit,
        &font_score(PUSH_DELTA_SZ, PUSH_ACCENT),
        &push_delta_text(hint),
        x + PUSH_DELTA_CX,
        y + PUSH_DELTA_BASE,
        PUSH_ACCENT,
    );
}

pub fn paint_suggest(kit: &CanvasKit<'_>, input: &SuggestInput) {
    let plan = push_plan(input);
    let width = SUGGEST_WIDTH as f32;
    let height = suggest_size(input).1 as f32;
    paper_backdrop(kit, width, height);
    let art = if !input.backdrop.is_empty() {
        format!("jackets/{}.jpg", input.backdrop)
    } else {
        input
            .board
            .all_hints()
            .first()
            .map(|hint| format!("jackets/{}.jpg", hint.song_id))
            .unwrap_or_default()
    };
    ledger_art_wash(kit, &art, width, height);
    kit.fill_rect(area(0.0, 0.0, width, height), PUSH_BG_MASK);
    let ptt_text = match (input.ptt_before, input.ptt_after) {
        (Some(before), Some(after)) => format!("PTT {before:.3} → {after:.3}"),
        _ => String::from("PTT —"),
    };
    let condition = if input.subtitle.trim().is_empty() {
        String::from("ALL CHARTS")
    } else {
        input.subtitle.trim().to_string()
    };
    let rest = format!(
        "·  {}  ·  已记录 {} / {}  ·  可推 {} 曲 (Top {})",
        condition,
        input.board.played,
        input.board.pool,
        input.board.pushable,
        input.board.hint_count
    );
    sketch::text(
        kit,
        &font_display(PUSH_TITLE_SIZE, PUSH_INK),
        PUSH_TITLE,
        PUSH_PAD_L,
        PUSH_TITLE_BASE,
        PUSH_INK,
    );
    let ptt_style = font_display(PUSH_SUB_SIZE, PUSH_ACCENT);
    let ptt_w = sketch::text(
        kit,
        &ptt_style,
        &ptt_text,
        PUSH_PAD_L,
        PUSH_SUB_BASE,
        PUSH_ACCENT,
    );
    sketch::text(
        kit,
        &font_text(PUSH_SUB_SIZE, PUSH_INK_SUB),
        &rest,
        PUSH_PAD_L + ptt_w + PUSH_SUB_GAP,
        PUSH_SUB_BASE,
        PUSH_INK_SUB,
    );
    let mut flat: Vec<&SuggestHint> = Vec::new();
    for group in &input.board.groups {
        flat.extend(group.hints.iter());
    }
    for (index, group) in input.board.groups.iter().enumerate() {
        let Some(group_plan) = plan.groups.get(index) else {
            break;
        };
        kit.fill_rect(
            area(
                PUSH_LEVEL_BAR_X,
                group_plan.top.round(),
                PUSH_LEVEL_BAR_W,
                PUSH_LEVEL_BAR_H,
            ),
            PUSH_ACCENT,
        );
        let heading = group.heading();
        sketch::text(
            kit,
            &font_display(PUSH_LEVEL_LABEL_SIZE, PUSH_INK),
            &heading,
            PUSH_LEVEL_LABEL_X,
            group_plan.top + PUSH_LEVEL_BASE,
            PUSH_INK,
        );
        sketch::text(
            kit,
            &font_text(PUSH_LEVEL_COUNT_SIZE, PUSH_INK_SUB),
            &format!("× {}", group_plan.count),
            PUSH_LEVEL_COUNT_X,
            group_plan.top + PUSH_LEVEL_BASE,
            PUSH_INK_SUB,
        );
        if index == 0 {
            let legend = "曲线拟合首选主推";
            let style = font_text(PUSH_LEVEL_COUNT_SIZE, PUSH_INK_SUB);
            sketch::text_right(
                kit,
                &style,
                legend,
                PUSH_RIGHT,
                group_plan.top + PUSH_LEVEL_BASE,
                PUSH_INK_SUB,
            );
            let gap = 5.0 * PUSH_K * K;
            let diamond_r = 2.6 * PUSH_K * K;
            let mut x = PUSH_RIGHT - sketch::text_width(kit, &style, legend) - gap;
            let cy = group_plan.top + PUSH_LEVEL_BASE - PUSH_LEVEL_COUNT_SIZE * 0.34;
            sketch::diamond(kit, x - diamond_r, cy, diamond_r, PUSH_ACCENT);
            x -= 2.0 * diamond_r;
            x -= gap;
            kit.fill_rect(
                area(
                    x - PUSH_PICK_BAR_W,
                    cy - PUSH_LEVEL_BAR_H / 2.0,
                    PUSH_PICK_BAR_W,
                    PUSH_LEVEL_BAR_H,
                ),
                PUSH_ACCENT,
            );
        }
        for item in 0..group_plan.count {
            let index = group_plan.first + item;
            let Some((x, y)) = plan.cards.get(index) else {
                break;
            };
            let Some(hint) = flat.get(index) else {
                break;
            };
            push_card(kit, *x, *y, hint);
        }
        for (x, y) in push_group_slots(*group_plan) {
            push_empty_slot(kit, x, y);
        }
    }
    if plan.cards.is_empty() {
        sketch::text(
            kit,
            &font_text(14.0 * K, PUSH_INK_SUB),
            "没有能推的谱面了 —— 进 b50 的都已经 PM，或者再推也抬不动 PTT",
            PUSH_PAD_L,
            PUSH_GRID_TOP,
            PUSH_INK_SUB,
        );
    }
    sketch::text(
        kit,
        &font_display(PUSH_FOOT_SZ, PUSH_INK_SUB),
        FOOT_SIGN.to_uppercase().as_str(),
        PUSH_PAD_L,
        plan.foot_y,
        PUSH_INK_SUB,
    );
    player_block(kit, &input.badge, PUSH_RIGHT, compact_center_y());
}
