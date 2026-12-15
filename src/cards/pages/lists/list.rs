use super::*;

use aurorix_plugin::RenderCard;
use aurorix_render::{CanvasKit, Color, RenderRequest, TextStyle};
use aurorix_render::skia_safe::{ClipOp, Rect};
use crate::cards::{CardKind, sketch};
use crate::cards::theme;
use crate::cards::widgets;
use crate::model::{Difficulty, diff_display_weight};

pub const LIST_WIDTH: i32 = 966;

pub(super) const LIST_CARD_W: f32 = 210.0 * K;

pub(super) const LIST_CARD_H: f32 = 98.0 * K;

pub(super) const LIST_CARD_COLS: usize = 4;

const LIST_CARD_GAP_X: f32 = 12.0 * K;

const LIST_CARD_GAP_Y: f32 = 12.0 * K;

const LIST_CARD_R: f32 = 8.0 * K;

const LIST_STEP_X: f32 = LIST_CARD_W + LIST_CARD_GAP_X;

const LIST_STEP_Y: f32 = LIST_CARD_H + LIST_CARD_GAP_Y;

pub(super) const LIST_GRID_TOP: f32 = 126.0 * K;

const LIST_FOOT_GAP: f32 = 30.0 * K;

pub(super) const LIST_BOTTOM_PAD: f32 = 62.0 * K;

pub(super) const LIST_RIGHT: f32 = LIST_PAD_L
    + LIST_CARD_COLS as f32 * LIST_CARD_W
    + (LIST_CARD_COLS as f32 - 1.0) * LIST_CARD_GAP_X;

const LIST_TITLE_X: f32 = LIST_PAD_L;

const LIST_TITLE_BASE: f32 = 56.0 * K;

const LIST_TITLE_SIZE: f32 = 32.0 * K;

const LIST_SUB_BASE: f32 = 80.0 * K;

const LIST_SUB_SIZE: f32 = 13.0 * K;

const LIST_SPLIT_Y: f32 = 58.0 * K;

const LIST_ICE_W: f32 = 142.0 * K;

const LIST_LEAN_X: f32 = 132.0 * K;

const LIST_PAD_X: f32 = 10.0 * K;

const LIST_GRADE_CX: f32 = 176.0 * K;

const LIST_GRADE_CY: f32 = LIST_SPLIT_Y / 2.0;

const LIST_GRADE_SZ: f32 = 24.0 * K;

pub(super) const LIST_THUMB_X: f32 = 10.0 * K;

pub(super) const LIST_THUMB_Y: f32 = 8.0 * K;

pub(super) const LIST_THUMB_SIZE: f32 = 42.0 * K;

const LIST_THUMB_R: f32 = 6.0 * K;

const LIST_ENTRY_TITLE_X: f32 = 58.0 * K;

const LIST_ENTRY_TITLE_BASE: f32 = 21.0 * K;

const LIST_ENTRY_TITLE_SIZE: f32 = 13.0 * K;

const LIST_ENTRY_TITLE_W: f32 = 88.0 * K;

const LIST_ARTIST_BASE: f32 = 35.0 * K;

const LIST_ARTIST_SIZE: f32 = 10.0 * K;

const LIST_ARTIST_W: f32 = 88.0 * K;

const LIST_META_BASE: f32 = 49.0 * K;

const LIST_META_SIZE: f32 = 11.0 * K;

const LIST_TARGET_BASE: f32 = 75.0 * K;

const LIST_TARGET_SIZE: f32 = 14.0 * K;

const LIST_FROM_BASE: f32 = 90.0 * K;

const LIST_FROM_SIZE: f32 = 10.0 * K;

const LIST_LOSS_BASE: f32 = 83.0 * K;

const LIST_LOSS_SIZE: f32 = 12.0 * K;

pub(super) const LIST_BAND_H: f32 = 30.0 * K;

const LIST_BAND_GAP: f32 = 12.0 * K;

const LIST_BAND_TERM: f32 = 20.0 * K;

const LIST_BAND_CHAM: f32 = 9.0 * K;

const LIST_BAND_SIZE: f32 = 14.0 * K;

const LIST_BAND_SUB_SIZE: f32 = 12.0 * K;

const LIST_BAND_MARK_W: f32 = 7.0 * K;

const LIST_BAND_TEXT_X: f32 = 18.0 * K;

const LIST_BAND_TEXT_GAP: f32 = 12.0 * K;

const INK_STRONG: Color = Color::new(0x24, 0x1D, 0x2F, 0xFF);

const INK_SUB: Color = Color::new(0x5A, 0x4F, 0x6A, 0xFF);

const PAPER_TOP: Color = Color::new(0xFB, 0xFC, 0xFE, 0xFF);

const PAPER_HI: Color = Color::new(0xFD, 0xFD, 0xFF, 0xFF);

const PAPER_MID: Color = Color::new(0xFA, 0xFB, 0xFE, 0xFF);

const PAPER_LOW: Color = Color::new(0xF8, 0xF9, 0xFD, 0xFF);

const INK_KICKER: Color = Color::new(0x6D, 0x65, 0x7A, 0xFF);

const LEDGER_RULE: Color = Color::new(0xC8, 0xC1, 0xD2, 0x78);

const BRAND_LOGO_W: f32 = 216.0;

const BRAND_LOGO_Y: f32 = 26.25;

const BRAND_LOGO_MARK: f32 = 0.64;

const BRAND_KICKER_SIZE: f32 = 12.0;

const BRAND_KICKER_TRACK: f32 = 2.4;

const SPACED_RS: f32 = 1.4;

const BRAND_KICKER_BASE: f32 = 96.0;

const BRAND_KICKER_OPT_X: f32 = 3.0;

const BRAND_RULE_Y: f32 = 106.5;

const LEDGER_HEAD_GAP: f32 = 27.0;

const PUSH_CARD_WHITE: Color = Color::new(0xFF, 0xFF, 0xFF, 0xFF);

const PUSH_CARD_ICE: Color = Color::new(0xF1, 0xF5, 0xF9, 0xFF);

const PUSH_ACCENT: Color = Color::new(0x0E, 0xA5, 0xE9, 0xFF);

const PUSH_ACCENT_BG: Color = Color::new(0xE0, 0xF2, 0xFE, 0xFF);

const PUSH_INK: Color = Color::new(0x1E, 0x29, 0x3B, 0xFF);

const PUSH_INK_SUB: Color = Color::new(0x64, 0x74, 0x8B, 0xFF);

const PUSH_INK_MUTED: Color = Color::new(0xCB, 0xD5, 0xE1, 0xFF);

const PUSH_BG_MASK: Color = Color::new(0xF8, 0xFA, 0xFC, 0xDB);

const LIST_HEAD: &str = "SCORE LIST";

fn font_number(size: f32, color: Color) -> TextStyle {
    st(theme::FONT_TITLE, size, color)
}

fn fade(color: Color) -> Color {
    Color::new(
        color.r,
        color.g,
        color.b,
        (color.a as f32 * 0.94).round() as u8,
    )
}

fn mix(a: u8, b: u8, k: f32) -> u8 {
    let value = a as f32 + (b as f32 - a as f32) * k;
    value.clamp(0.0, 255.0).round() as u8
}

fn paper_stop(u: f32) -> Color {
    let stops = [PAPER_TOP, PAPER_HI, PAPER_MID, PAPER_LOW];
    let last = stops.len() - 1;
    let f = (u.clamp(0.0, 1.0)) * last as f32;
    let index = f as usize;
    if index >= last {
        return stops[last];
    }
    let k = f - index as f32;
    let from = stops[index];
    let to = stops[index + 1];
    let mix = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * k) as u8;
    Color::new(
        mix(from.r, to.r),
        mix(from.g, to.g),
        mix(from.b, to.b),
        mix(from.a, to.a),
    )
}

fn ledger_paper(kit: &CanvasKit<'_>, width: f32, height: f32) {
    if width <= 0.0 || height <= 0.0 {
        return;
    }
    let rows = height.round().max(1.0) as i32;
    for y in 0..rows {
        let u = (y as f32 + 0.5) / rows as f32;
        let mut color = paper_stop(u);
        let grain = (y as u32).wrapping_mul(0x9E37_79B1) & 0x8000 == 0;
        if grain && color.r > 0 && color.g > 0 && color.b > 0 {
            color = Color::new(color.r - 1, color.g - 1, color.b - 1, color.a);
        }
        kit.fill_rect(area(0.0, y as f32, width, 1.0), color);
    }
}

fn art_wash(kit: &CanvasKit<'_>, key: &str, width: f32, height: f32, top: u8, mid: u8, bottom: u8) {
    if key.is_empty() || width <= 0.0 || height <= 0.0 {
        return;
    }
    let _ = kit.draw_asset_cover(key, area(0.0, 0.0, width, height), 0.0);
    let upper = mix(top, mid, 0.60);
    let lower = mix(bottom, mid, 0.85);
    let gradient = sketch::gradient_stops(&[
        (0.0, with_alpha(PAPER_TOP, top)),
        (0.25, with_alpha(PAPER_TOP, upper)),
        (0.5, with_alpha(PAPER_TOP, mid)),
        (0.75, with_alpha(PAPER_TOP, lower)),
        (1.0, with_alpha(PAPER_TOP, bottom)),
    ]);
    let _ = kit.fill_gradient(area(0.0, 0.0, width, height), 0.0, &gradient);
}

fn ledger_art_wash(kit: &CanvasKit<'_>, key: &str, width: f32, height: f32) {
    art_wash(kit, key, width, height, 0xC4, 0xE6, 0xF2);
}

fn thumb(kit: &CanvasKit<'_>, x: f32, y: f32, size: f32, radius: f32, key: &str, fallback: Color) {
    let box_ = area(x, y, size, size);
    if key.is_empty() || kit.draw_asset_cover(key, box_, radius).is_err() {
        sketch::fill_round(kit, box_, radius, fallback);
    }
}

fn ledger_logo(kit: &CanvasKit<'_>, x: f32, y: f32, width: f32) {
    let key = "logo/arcaea_logo.png";
    let Ok(texture) = kit.asset(key) else {
        return;
    };
    let Some((iw, ih)) = texture.dimensions() else {
        return;
    };
    if iw <= 0 || ih <= 0 || width <= 0.0 {
        return;
    }
    let Some(image) = texture.image() else {
        return;
    };
    let full_h = width * ih as f32 / iw as f32;
    let canvas = kit.canvas();
    canvas.save();
    canvas.clip_rect(
        area(x, y, width, full_h * BRAND_LOGO_MARK),
        ClipOp::Intersect,
        true,
    );
    let _ = kit.image_rect(image, area(x, y, width, full_h));
    canvas.restore();
}

fn ledger_brand(kit: &CanvasKit<'_>, kicker: &str, frame: &LedgerFrame) {
    let logo_x = if frame.brand_right {
        frame.right - BRAND_LOGO_W
    } else {
        frame.left
    };
    ledger_logo(kit, logo_x, BRAND_LOGO_Y, BRAND_LOGO_W);
    if !kicker.is_empty() {
        let track = BRAND_KICKER_TRACK / SPACED_RS;
        let style = font_display(BRAND_KICKER_SIZE, INK_KICKER);
        let width = sketch::text_spaced_width(kit, &style, kicker, track);
        let x = if frame.brand_right {
            logo_x + (BRAND_LOGO_W - width) / 2.0
        } else {
            logo_x + BRAND_KICKER_OPT_X
        };
        sketch::text_spaced(
            kit,
            &style,
            kicker,
            x,
            BRAND_KICKER_BASE,
            INK_KICKER,
            track,
        );
    }
    let rule_y = if frame.brand_rule_y > 0.0 {
        frame.brand_rule_y
    } else {
        BRAND_RULE_Y
    };
    kit.fill_rect(
        area(frame.left, rule_y, (frame.right - frame.left).max(0.0), 1.0),
        LEDGER_RULE,
    );
}

fn ledger_head(kit: &CanvasKit<'_>, head: LedgerHead<'_>, frame: LedgerFrame) {
    let (title, kicker) = if head.head.trim().is_empty() {
        (head.kicker, "")
    } else {
        (head.head, head.kicker)
    };
    if !frame.no_brand {
        ledger_brand(kit, kicker, &frame);
    }
    let mut avail = (frame.right - frame.left).max(0.0);
    if frame.brand_right {
        let room = frame.right - BRAND_LOGO_W - LEDGER_HEAD_GAP - frame.left;
        if room > 0.0 && room < avail {
            avail = room;
        }
    }
    if avail < 1.0 {
        return;
    }
    if !title.is_empty() {
        let style = font_display(frame.title_size, INK_STRONG);
        let text = sketch::ellipsize(kit, &style, title, avail);
        sketch::text(kit, &style, &text, frame.left, frame.title_base, INK_STRONG);
    }
    if !head.note.is_empty() {
        let style = font_text(frame.note_size, INK_SUB);
        let text = sketch::ellipsize(kit, &style, head.note, avail);
        sketch::text(kit, &style, &text, frame.left, frame.note_base, INK_SUB);
    }
}

fn ledger_foot(kit: &CanvasKit<'_>, foot_y: f32, x0: f32, x1: f32) {
    for offset in [4.0, 7.0] {
        kit.fill_rect(
            area(x0, foot_y + offset * 0.75, (x1 - x0).max(0.0), 1.0),
            Color::new(0xC8, 0xC1, 0xD2, 0x78),
        );
    }
    let base = foot_y + 4.0 * 0.75 + 22.0;
    sketch::text(kit, &font_text(15.0, INK_SUB), FOOT_SIGN, x0, base, INK_SUB);
}

fn empty_slot(kit: &CanvasKit<'_>, box_: Rect, radius: f32) {
    if box_.width() <= 0.0 || box_.height() <= 0.0 {
        return;
    }
    sketch::clip_round(kit, box_, radius, || {
        sketch::fill_round(kit, box_, radius, fade(SLOT_BASE));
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

pub(super) fn plan_list_cards(count: usize) -> CardPlan {
    let mut plan = CardPlan::default();
    for index in 0..count {
        let col = index % LIST_CARD_COLS;
        let row = index / LIST_CARD_COLS;
        plan.cards.push(CardPos {
            x: LIST_PAD_L + col as f32 * LIST_STEP_X,
            y: LIST_GRID_TOP + row as f32 * LIST_STEP_Y,
            entry: index,
        });
    }
    let rows = count.div_ceil(LIST_CARD_COLS);
    let slots = (LIST_CARD_COLS - count % LIST_CARD_COLS) % LIST_CARD_COLS;
    if slots > 0 {
        let first = LIST_CARD_COLS - slots;
        let y = LIST_GRID_TOP + (rows as f32 - 1.0) * LIST_STEP_Y;
        for index in 0..slots {
            plan.slots.push(CardPos {
                x: LIST_PAD_L + (first + index) as f32 * LIST_STEP_X,
                y,
                entry: 0,
            });
        }
    }
    plan.foot_y = LIST_GRID_TOP + rows as f32 * LIST_STEP_Y + LIST_FOOT_GAP;
    plan.height = plan.foot_y + LIST_BOTTOM_PAD - LIST_FOOT_GAP;
    plan
}

const LIST_BAND_ORDER: [Difficulty; 6] = [
    Difficulty::Beyond,
    Difficulty::Ins,
    Difficulty::Eternal,
    Difficulty::Future,
    Difficulty::Present,
    Difficulty::Past,
];

pub(super) fn difficulty_bands(entries: &[ListEntry]) -> Vec<Difficulty> {
    let mut bands: Vec<Difficulty> = LIST_BAND_ORDER
        .into_iter()
        .filter(|band| entries.iter().any(|entry| entry.difficulty == *band))
        .collect();
    bands.sort_by_key(|band| diff_display_weight(*band));
    bands
}

pub(super) fn plan_list_bands(entries: &[ListEntry], bands: &[Difficulty]) -> CardPlan {
    let mut plan = CardPlan {
        banded: true,
        ..CardPlan::default()
    };
    let mut y = LIST_GRID_TOP;
    for band in bands {
        let members: Vec<usize> = entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| entry.difficulty == *band)
            .map(|(index, _)| index)
            .collect();
        plan.heads.push(BandHead {
            box_: area(LIST_PAD_L, y, LIST_RIGHT - LIST_PAD_L, LIST_BAND_H),
            difficulty: *band,
            count: members.len(),
        });
        y += LIST_BAND_H + LIST_BAND_GAP;
        for (slot, index) in members.iter().enumerate() {
            plan.cards.push(CardPos {
                x: LIST_PAD_L + (slot % LIST_CARD_COLS) as f32 * LIST_STEP_X,
                y: y + (slot / LIST_CARD_COLS) as f32 * LIST_STEP_Y,
                entry: *index,
            });
        }
        let rows = members.len().div_ceil(LIST_CARD_COLS);
        let rest = (LIST_CARD_COLS - members.len() % LIST_CARD_COLS) % LIST_CARD_COLS;
        if rest > 0 {
            let last = y + (rows as f32 - 1.0) * LIST_STEP_Y;
            for slot in 0..rest {
                let col = LIST_CARD_COLS - rest + slot;
                plan.slots.push(CardPos {
                    x: LIST_PAD_L + col as f32 * LIST_STEP_X,
                    y: last,
                    entry: 0,
                });
            }
        }
        y += rows as f32 * LIST_STEP_Y - LIST_CARD_GAP_Y + LIST_BAND_TERM;
    }
    let content = (y - LIST_BAND_TERM).max(LIST_GRID_TOP);
    plan.foot_y = content + LIST_FOOT_GAP;
    plan.height = plan.foot_y + LIST_BOTTOM_PAD - LIST_FOOT_GAP;
    plan
}

fn list_pfl_text(entry: &ListEntry) -> String {
    if !entry.has_judgement {
        return String::from("—");
    }
    let mut text = format!("P{}", entry.perfect);
    if entry.shiny > 0 {
        text.push_str(&format!("(-{})", entry.perfect - entry.shiny));
    }
    format!("{text} F{} L{}", entry.far, entry.lost)
}

fn list_const_text(entry: &ListEntry) -> String {
    if !entry.has_constant || entry.constant <= 0.0 {
        return String::from("未收录");
    }
    format!("{:.1}", entry.constant)
}

pub(super) fn list_loss_text(entry: &ListEntry) -> String {
    if !entry.has_constant || entry.constant <= 0.0 {
        return String::from("—");
    }
    match entry.loss {
        Some(loss) if loss > 0.0 => format!("LS {loss:.3}"),
        _ => String::from("—"),
    }
}

pub fn list_rows(count: usize) -> usize {
    count.div_ceil(LIST_CARD_COLS)
}

pub fn list_body(count: usize) -> f32 {
    if count == 0 {
        return LIST_CARD_H;
    }
    list_rows(count) as f32 * LIST_STEP_Y - LIST_CARD_GAP_Y
}

pub fn list_card_pos(index: usize) -> Rect {
    let plan = plan_list_cards(index + 1);
    let pos = plan.cards[index];
    area(pos.x, pos.y, LIST_CARD_W, LIST_CARD_H)
}

pub fn size_of(input: &ListInput) -> (i32, i32) {
    let plan = input.plan();
    (LIST_WIDTH, clamp_height(plan.height))
}

pub const LIST_PIXELS: i64 = 9_000_000;

pub const LIST_SCALE: f32 = 2.0;

fn list_scale(width: i32, height: i32) -> f32 {
    let base = i64::from(width.max(1)) * i64::from(height.max(1));
    if base <= 0 {
        return LIST_SCALE;
    }
    let room = (LIST_PIXELS as f64 / base as f64).sqrt();
    LIST_SCALE.min(room.max(1.0) as f32)
}

pub fn request(input: &ListInput) -> RenderRequest {
    let (width, height) = size_of(input);
    request_for(width, height).with_scale(list_scale(width, height))
}

pub fn card(input: ListInput) -> RenderCard {
    let request = request(&input);
    let label = format!(
        "{} {}x{}",
        CardKind::List.label(),
        request.width,
        request.height
    );
    let cache_key = crate::cards::memo::fingerprint("list", &input);
    RenderCard::new(request, label, move |kit| paint(kit, &input)).with_cache_key(cache_key)
}

pub fn paint(kit: &CanvasKit<'_>, input: &ListInput) {
    let plan = input.plan();
    let width = LIST_WIDTH as f32;
    let height = size_of(input).1 as f32;
    ledger_paper(kit, width, height);
    ledger_art_wash(kit, &input.art_key(), width, height);
    kit.fill_rect(area(0.0, 0.0, width, height), PUSH_BG_MASK);
    ledger_head(
        kit,
        LedgerHead {
            head: LIST_HEAD,
            kicker: "",
            note: &input.subtitle,
        },
        LedgerFrame {
            left: LIST_TITLE_X,
            right: LIST_RIGHT,
            title_base: LIST_TITLE_BASE,
            title_size: LIST_TITLE_SIZE,
            note_base: LIST_SUB_BASE,
            note_size: LIST_SUB_SIZE,
            brand_right: false,
            brand_rule_y: 0.0,
            no_brand: true,
        },
    );
    for head in &plan.heads {
        paint_band_head(kit, head);
    }
    if plan.cards.is_empty() {
        sketch::text(
            kit,
            &font_text(14.0 * K, PUSH_INK_SUB),
            "没有命中的成绩",
            LIST_PAD_L,
            LIST_GRID_TOP,
            PUSH_INK_SUB,
        );
    }
    for pos in &plan.cards {
        if let Some(entry) = input.entries.get(pos.entry) {
            paint_card(kit, *pos, entry);
        }
    }
    for pos in &plan.slots {
        list_slot(
            kit,
            area(pos.x, pos.y, LIST_CARD_W, LIST_CARD_H),
            plan.banded,
        );
    }
    ledger_foot(kit, plan.foot_y, LIST_PAD_L, LIST_RIGHT);
    player_block(
        kit,
        &input.badge,
        LIST_RIGHT,
        crate::cards::stats::compact_center_y(),
        1.0,
    );
}

fn paint_band_head(kit: &CanvasKit<'_>, head: &BandHead) {
    let tone = tone_of(head.difficulty);
    let path = cg_chamfer(head.box_, 0.0, LIST_BAND_CHAM, 0.0, LIST_BAND_CHAM);
    clip_polygon(kit, &path, || {
        sketch::fill_polygon(kit, &path, fade(PUSH_CARD_WHITE));
        kit.fill_rect(
            area(
                head.box_.left(),
                head.box_.top(),
                LIST_BAND_MARK_W,
                head.box_.height(),
            ),
            tone.bg,
        );
        kit.fill_rect(
            area(
                head.box_.left(),
                head.box_.top(),
                head.box_.width(),
                1.0 * K,
            ),
            PUSH_INK_MUTED,
        );
    });
    let label_style = font_display(LIST_BAND_SIZE, tone.bg);
    let label = head.difficulty.as_str();
    let baseline = head.box_.top() + LIST_BAND_H / 2.0 + LIST_BAND_SIZE * 0.36;
    sketch::text(
        kit,
        &label_style,
        label,
        head.box_.left() + LIST_BAND_TEXT_X,
        baseline,
        tone.bg,
    );
    let label_w = sketch::text_width(kit, &label_style, label);
    sketch::text(
        kit,
        &font_text(LIST_BAND_SUB_SIZE, PUSH_INK_SUB),
        &format!("{} 首", head.count),
        head.box_.left() + LIST_BAND_TEXT_X + label_w + LIST_BAND_TEXT_GAP,
        head.box_.top() + LIST_BAND_H / 2.0 + LIST_BAND_SUB_SIZE * 0.36,
        PUSH_INK_SUB,
    );
}

fn list_slot(kit: &CanvasKit<'_>, box_: Rect, banded: bool) {
    if !banded {
        empty_slot(kit, box_, LIST_CARD_R);
        return;
    }
    let path = cg_chamfer(box_, 0.0, LIST_BAND_CHAM, 0.0, LIST_BAND_CHAM);
    clip_polygon(kit, &path, || {
        sketch::fill_polygon(kit, &path, fade(PUSH_CARD_ICE));
        hatch(kit, box_, CG_LOCK_STEP, CG_LOCK_LINE, SLOT_LINE);
    });
}

fn paint_card(kit: &CanvasKit<'_>, pos: CardPos, entry: &ListEntry) {
    let x = pos.x;
    let y = pos.y;
    let card = area(x, y, LIST_CARD_W, LIST_CARD_H);
    sketch::clip_round(kit, card, LIST_CARD_R, || {
        kit.fill_rect(card, fade(PUSH_CARD_WHITE));
        kit.fill_rect(
            area(
                x,
                y + LIST_SPLIT_Y,
                LIST_ICE_W,
                LIST_CARD_H - LIST_SPLIT_Y,
            ),
            fade(PUSH_CARD_ICE),
        );
        sketch::fill_polygon(
            kit,
            &[
                (x + LIST_ICE_W, y + LIST_SPLIT_Y),
                (x + LIST_CARD_W, y + LIST_SPLIT_Y),
                (x + LIST_CARD_W, y + LIST_CARD_H),
                (x + LIST_LEAN_X, y + LIST_CARD_H),
            ],
            fade(PUSH_ACCENT_BG),
        );
    });
    thumb(
        kit,
        x + LIST_THUMB_X,
        y + LIST_THUMB_Y,
        LIST_THUMB_SIZE,
        LIST_THUMB_R,
        &entry.jacket_key(),
        PUSH_CARD_ICE,
    );
    widgets::grade_badge(
        kit,
        x + LIST_GRADE_CX,
        y + LIST_GRADE_CY,
        LIST_GRADE_SZ,
        entry.grade_or_computed(),
    );
    let title_style = font_display(LIST_ENTRY_TITLE_SIZE, PUSH_INK);
    if !entry.title.is_empty() {
        let text = sketch::ellipsize(kit, &title_style, &entry.title, LIST_ENTRY_TITLE_W);
        sketch::text(
            kit,
            &title_style,
            &text,
            x + LIST_ENTRY_TITLE_X,
            y + LIST_ENTRY_TITLE_BASE,
            PUSH_INK,
        );
    }
    let artist = entry.artist.trim();
    if !artist.is_empty() {
        let style = font_text(LIST_ARTIST_SIZE, PUSH_INK_SUB);
        let text = sketch::ellipsize(kit, &style, artist, LIST_ARTIST_W);
        sketch::text(
            kit,
            &style,
            &text,
            x + LIST_ENTRY_TITLE_X,
            y + LIST_ARTIST_BASE,
            PUSH_INK_SUB,
        );
    }
    let meta_base = y + LIST_META_BASE;
    let mut cursor = x + LIST_ENTRY_TITLE_X;
    let diff = entry.difficulty.as_str();
    if !diff.trim().is_empty() {
        cursor += sketch::text(
            kit,
            &font_display(LIST_META_SIZE, PUSH_INK_SUB),
            diff,
            cursor,
            meta_base,
            PUSH_INK_SUB,
        ) + 6.0;
    }
    let cons = list_const_text(entry);
    cursor += sketch::text(
        kit,
        &font_display(LIST_META_SIZE, PUSH_ACCENT),
        &cons,
        cursor,
        meta_base,
        PUSH_ACCENT,
    ) + 7.0;
    let rating = entry.rating();
    if rating > 0.0 {
        sketch::text(
            kit,
            &font_display(LIST_META_SIZE, PUSH_INK_SUB),
            &format!("> {rating:.4}"),
            cursor,
            meta_base,
            PUSH_INK_SUB,
        );
    }
    sketch::text(
        kit,
        &font_number(LIST_TARGET_SIZE, PUSH_INK),
        &thousands(entry.score),
        x + LIST_PAD_X,
        y + LIST_TARGET_BASE,
        PUSH_INK,
    );
    sketch::text(
        kit,
        &font_text(LIST_FROM_SIZE, PUSH_INK_SUB),
        &list_pfl_text(entry),
        x + LIST_PAD_X,
        y + LIST_FROM_BASE,
        PUSH_INK_SUB,
    );
    sketch::text_right(
        kit,
        &font_number(LIST_LOSS_SIZE, PUSH_ACCENT),
        &list_loss_text(entry),
        x + LIST_CARD_W - LIST_PAD_X,
        y + LIST_LOSS_BASE,
        PUSH_ACCENT,
    );
}
