use super::*;

use std::sync::OnceLock;

use aurorix_plugin::RenderCard;
use aurorix_render::skia_safe::Image;
use aurorix_render::{CanvasKit, Color, RenderRequest};
use crate::cards::core::bake;
use crate::cards::memo::Memo;
use crate::cards::{CardKind, player, sketch};
use crate::cards::widgets;

pub const CHAP_WIDTH: i32 = 1350;

const CHAP_SCALE: f32 = 1.5;

pub(super) const CHAP_W: f32 = 1350.0 * K;

pub(super) const CHAP_PAD_L: f32 = 60.0 * K;

pub(super) const CHAP_RIGHT: f32 = CHAP_W - 60.0 * K;

const CHAP_TITLE_BASE: f32 = 95.0 * K;

const CHAP_SUB_BASE: f32 = 134.0 * K;

const CHAP_PLAYER_CY: f32 = 99.0 * K;

const CHAP_GRID_TOP: f32 = 189.0 * K;

const CHAP_BAR_W: f32 = 8.0 * K;

const CHAP_BAR_H: f32 = 21.0 * K;

pub(super) const CHAP_TITLE_SIZE: f32 = 48.0 * K;

const CHAP_SUB_SIZE: f32 = 19.5 * K;

const CHAP_NAME_X: f32 = 78.0 * K;

const CHAP_HEAD_BASE: f32 = 18.0 * K;

const CHAP_NAME_SIZE: f32 = 22.5 * K;

const CHAP_FOOT_SIZE: f32 = 19.5 * K;

const CHAP_HEAD_H: f32 = 36.0 * K;

const CHAP_SECTION_GAP: f32 = 27.0 * K;

const PACK_COLS: usize = 2;

const PACK_W: f32 = 600.0 * K;

const PACK_H: f32 = 99.0 * K;

const PACK_GAP_X: f32 = 18.0 * K;

const PACK_GAP_Y: f32 = 15.0 * K;

const PACK_R: f32 = 12.0 * K;

pub(super) const PACK_STEP_X: f32 = PACK_W + PACK_GAP_X;

const PACK_STEP_Y: f32 = PACK_H + PACK_GAP_Y;

const PACK_THUMB_X: f32 = 18.0 * K;

const PACK_THUMB_Y: f32 = 15.0 * K;

const PACK_THUMB_SIZE: f32 = 69.0 * K;

const PACK_THUMB_R: f32 = 9.0 * K;

const PACK_TEXT_X: f32 = 105.0 * K;

const PACK_TEXT_W: f32 = PACK_W - 24.0 * K - PACK_TEXT_X;

const PACK_NAME_BASE: f32 = 30.0 * K;

const PACK_NAME_SIZE: f32 = 21.0 * K;

const PACK_FAN_BASE: f32 = 57.0 * K;

const PACK_FAN_SIZE: f32 = 16.5 * K;

const PACK_BAR_Y: f32 = 75.0 * K;

const PACK_BAR_H: f32 = 9.0 * K;

const PACK_COUNT_BASE: f32 = 33.0 * K;

const PACK_COUNT_SIZE: f32 = 22.5 * K;

const PACK_DENOM_SIZE: f32 = 16.5 * K;

const PACK_MAX_SIZE: f32 = 15.0 * K;

const CHART_COLS: usize = 3;

const CHART_W: f32 = 396.0 * K;

const CHART_H: f32 = 156.0 * K;

const CHART_GAP_X: f32 = 18.0 * K;

const CHART_GAP_Y: f32 = 18.0 * K;

const CHART_R: f32 = 12.0 * K;

const CHART_SPLIT_Y: f32 = 90.0 * K;

pub(super) const CHART_STEP_X: f32 = CHART_W + CHART_GAP_X;

const CHART_STEP_Y: f32 = CHART_H + CHART_GAP_Y;

const CHART_LEFT_X: f32 = 21.0 * K;

const CHART_RIGHT_CX: f32 = CHART_W - 66.0 * K;

const CHART_THUMB_X: f32 = CHART_LEFT_X;

const CHART_THUMB_Y: f32 = 12.0 * K;

const CHART_THUMB_SIZE: f32 = 66.0 * K;

const CHART_THUMB_R: f32 = 9.0 * K;

const CHART_TITLE_X: f32 = CHART_LEFT_X + CHART_THUMB_SIZE + 9.0 * K;

const CHART_TITLE_BASE: f32 = 39.0 * K;

const CHART_TITLE_SIZE: f32 = 18.0 * K;

const CHART_TITLE_W: f32 = 177.0 * K;

const CHART_META_BASE: f32 = 66.0 * K;

const CHART_META_SIZE: f32 = 16.5 * K;

const CHART_GRADE_H: f32 = 51.0 * K;

const CHART_GRADE_CY: f32 = 45.0 * K;

const CHART_ICE_X: f32 = 273.0 * K;

const CHART_ICE_LEAN: f32 = 18.0 * K;

const CHART_SCORE_X: f32 = CHART_LEFT_X;

const CHART_SCORE_BASE: f32 = 121.0 * K;

const CHART_SCORE_SIZE: f32 = 21.0 * K;

const CHART_JUDGE_BASE: f32 = 139.0 * K;

const CHART_JUDGE_SIZE: f32 = 13.5 * K;

const CHART_LOSS_BASE: f32 = 129.0 * K;

const CHART_LOSS_SIZE: f32 = 18.0 * K;

const CHART_IDLE_SIZE: f32 = 21.0 * K;

const CHAP_FOOT_GAP: f32 = 45.0 * K;

const CHAP_BOTTOM_PAD: f32 = 93.0 * K;

const PUSH_INK_MUTED: Color = Color::new(0xCB, 0xD5, 0xE1, 0xFF);

const PUSH_BAR_TRACK: Color = Color::new(0xE8, 0xEE, 0xF6, 0xFF);

const PUSH_BAR_CLEARED: Color = Color::new(0x7D, 0xD3, 0xFC, 0xFF);

const PUSH_BAR_FC: Color = Color::new(0x0E, 0xA5, 0xE9, 0xFF);

const PUSH_BAR_PM: Color = Color::new(0x03, 0x69, 0xA1, 0xFF);

const PUSH_BAR_FAIL: Color = Color::new(0xFD, 0xA4, 0xAF, 0xFF);

const CHAP_INK_NAME: Color = Color::new(0x0F, 0x17, 0x2A, 0xFF);

pub(super) const CHAP_INK_DIM: Color = Color::new(0x94, 0xA3, 0xB8, 0xFF);

pub(super) const CHAP_INK_BLUE: Color = Color::new(0x02, 0x84, 0xC7, 0xFF);

pub(super) const CHAP_INK_MINT: Color = Color::new(0x05, 0x96, 0x69, 0xFF);

const CHAP_INK_MAX: Color = Color::new(0x10, 0xB9, 0x81, 0xFF);

const CHAP_INK_STAT: Color = Color::new(0x33, 0x45, 0x55, 0xFF);

const CHAP_SLOT_BG: Color = Color::new(0xF1, 0xF5, 0xF9, 0xFF);

const CHAP_SLOT_INK: Color = Color::new(0xE2, 0xE8, 0xF0, 0xFF);

const CHAP_SLOT_ICE: Color = Color::new(0xE8, 0xF0, 0xF6, 0xFF);

pub(super) const CHAP_TITLE: &str = "PACK PROGRESS";

fn micro_head(kit: &CanvasKit<'_>, head: MicroHead<'_>) {
    let MicroHead {
        title,
        note,
        x,
        title_base,
        sub_base,
        title_size,
        sub_size,
        avail,
    } = head;
    let title_style = font_display(title_size, PUSH_INK);
    let title = sketch::ellipsize(kit, &title_style, title, avail);
    sketch::text(kit, &title_style, &title, x, title_base, PUSH_INK);
    if note.is_empty() {
        return;
    }
    let note_style = font_text(sub_size, PUSH_INK_SUB);
    let note = sketch::ellipsize(kit, &note_style, note, avail);
    sketch::text(kit, &note_style, &note, x, sub_base, PUSH_INK_SUB);
}

pub fn chap_expanded(input: &ChapInput) -> Vec<bool> {
    match input.expand {
        ChapExpand::All => vec![true; input.packs.len()],
        ChapExpand::Collapsed => vec![false; input.packs.len()],
        ChapExpand::Selected => {
            let target = input
                .focus
                .filter(|index| *index < input.packs.len())
                .unwrap_or(0);
            (0..input.packs.len())
                .map(|index| index == target)
                .collect()
        }
    }
}

fn chap_grid(
    top: f32,
    count: usize,
    cols: usize,
    step_x: f32,
    step_y: f32,
) -> (Vec<GridPoint>, Vec<GridPoint>, usize) {
    let mut cards = Vec::with_capacity(count);
    for index in 0..count {
        let col = index % cols;
        let row = index / cols;
        cards.push((CHAP_PAD_L + col as f32 * step_x, top + row as f32 * step_y));
    }
    let rows = count.div_ceil(cols);
    let mut slots = Vec::new();
    let extra = (cols - count % cols) % cols;
    if extra > 0 {
        let first = cols - extra;
        let y = top + (rows as f32 - 1.0) * step_y;
        for index in 0..extra {
            slots.push((CHAP_PAD_L + (first + index) as f32 * step_x, y));
        }
    }
    (cards, slots, rows)
}

fn chapter_groups(input: &ChapInput) -> Vec<(String, Vec<ChapSong>)> {
    let flags = chap_expanded(input);
    let mut order: Vec<String> = Vec::new();
    let mut buckets: Vec<(String, Vec<ChapSong>)> = Vec::new();
    for (index, pack) in input.packs.iter().enumerate() {
        if !flags.get(index).copied().unwrap_or(false) {
            continue;
        }
        for song in &pack.charts {
            let label = song.difficulty.as_str().to_string();
            if let Some(slot) = buckets.iter_mut().find(|(name, _)| *name == label) {
                slot.1.push(song.clone());
            } else {
                order.push(label.clone());
                buckets.push((label, vec![song.clone()]));
            }
        }
    }
    let rank = |label: &str| -> i32 {
        match label {
            "BYD" | "INS" => 5,
            "ETR" => 4,
            "FTR" => 3,
            "PRS" => 2,
            "PST" => 1,
            _ => 0,
        }
    };
    order.sort_by(|left, right| rank(right).cmp(&rank(left)).then_with(|| left.cmp(right)));
    for (label, songs) in &mut buckets {
        songs.sort_by(|left, right| {
            right
                .constant
                .unwrap_or(0.0)
                .partial_cmp(&left.constant.unwrap_or(0.0))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let _ = label;
    }
    let mut out: Vec<(String, Vec<ChapSong>)> = Vec::new();
    for label in order {
        if let Some(position) = buckets.iter().position(|(name, _)| *name == label) {
            out.push(buckets.remove(position));
        }
    }
    out
}

fn chap_pack_groups(input: &ChapInput) -> Vec<(String, Vec<usize>)> {
    if input.focus.is_some() {
        return Vec::new();
    }
    let mut groups: Vec<(String, Vec<usize>)> = Vec::new();
    for (index, pack) in input.packs.iter().enumerate() {
        let label = pack.section.trim().to_string();
        match groups.iter_mut().find(|(name, _)| *name == label) {
            Some((_, indices)) => indices.push(index),
            None => groups.push((label, vec![index])),
        }
    }
    groups
}

fn chap_section_note(input: &ChapInput, indices: &[usize], groups: usize) -> String {
    let (played, total) = match (input.totals, groups) {
        (Some(totals), 1) => (totals.played, totals.total),
        _ => indices
            .iter()
            .filter_map(|index| input.packs.get(*index))
            .fold((0usize, 0usize), |(played, total), pack| {
                (played + pack.owned_count(), total + pack.song_count)
            }),
    };
    format!("{} 包 · 已记录 {played}/{total}", indices.len())
}

pub(super) fn chap_plan(input: &ChapInput) -> ChapPlan {
    let mut plan = ChapPlan::default();
    let mut y = CHAP_GRID_TOP;
    let groups = chap_pack_groups(input);
    for (position, (label, indices)) in groups.iter().enumerate() {
        if position > 0 {
            y += CHAP_SECTION_GAP;
        }
        let (cards, slots, rows) = chap_grid(
            y + CHAP_HEAD_H,
            indices.len(),
            PACK_COLS,
            PACK_STEP_X,
            PACK_STEP_Y,
        );
        let name = match (label.is_empty(), input.title.trim().is_empty()) {
            (false, _) => label.clone(),
            (true, false) => input.title.clone(),
            (true, true) => CHAP_TITLE.to_string(),
        };
        plan.sections.push(ChapSectionPlan {
            name,
            note: chap_section_note(input, indices, groups.len()),
            top: y,
            cards,
            slots,
            packs: indices.clone(),
            charts: Vec::new(),
        });
        y += CHAP_HEAD_H + (rows as f32 - 1.0) * PACK_STEP_Y + PACK_H;
    }
    for (label, songs) in chapter_groups(input) {
        y += CHAP_SECTION_GAP;
        let (cards, slots, rows) = chap_grid(
            y + CHAP_HEAD_H,
            songs.len(),
            CHART_COLS,
            CHART_STEP_X,
            CHART_STEP_Y,
        );
        plan.sections.push(ChapSectionPlan {
            name: label,
            note: String::new(),
            top: y,
            cards,
            slots,
            packs: Vec::new(),
            charts: songs,
        });
        y += CHAP_HEAD_H + (rows as f32 - 1.0) * CHART_STEP_Y + CHART_H;
    }
    plan.foot_y = y + CHAP_FOOT_GAP;
    plan.height = plan.foot_y + CHAP_BOTTOM_PAD - CHAP_FOOT_GAP;
    plan
}

pub fn chap_size(input: &ChapInput) -> (i32, i32) {
    (CHAP_WIDTH, clamp_height(chap_plan(input).height))
}

pub fn chap_request(input: &ChapInput) -> RenderRequest {
    let (width, height) = chap_size(input);
    request_for(width, height).with_scale(1.5)
}

pub fn chap_card(input: ChapInput) -> RenderCard {
    let request = chap_request(&input);
    let label = format!(
        "{} {}x{}",
        CardKind::Chap.label(),
        request.width,
        request.height
    );
    let cache_key = crate::cards::memo::fingerprint("chap", &input);
    RenderCard::new(request, label, move |kit| paint_chap(kit, &input)).with_cache_key(cache_key)
}

pub fn chap_expand_summary(input: &ChapInput) -> String {
    let (played, total) = match input.totals {
        Some(totals) => (totals.played, totals.total),
        None => (
            input.packs.iter().map(|pack| pack.owned).sum(),
            input.packs.iter().map(|pack| pack.song_count).sum(),
        ),
    };
    format!("{} 包 · 已记录 {played}/{total}", input.packs.len())
}

pub(super) fn pack_counts(pack: &ChapPack) -> (usize, usize, usize, usize, usize) {
    let total = pack.song_count;
    let pm = pack.pure_memory.min(total);
    let fc = pack.full_combo.min(total).max(pm);
    let cleared = pack.cleared.min(total).max(fc);
    let played = pack.owned.min(total).max(cleared);
    (cleared - fc, fc - pm, pm, played - cleared, total - played)
}

pub(super) fn pack_count_ink(pack: &ChapPack) -> Color {
    if pack.song_count == 0 || pack.owned == 0 {
        return CHAP_INK_DIM;
    }
    if pack.owned >= pack.song_count {
        return CHAP_INK_MINT;
    }
    CHAP_INK_BLUE
}

fn pack_card(kit: &CanvasKit<'_>, x: f32, y: f32, pack: &ChapPack) {
    let card = area(x, y, PACK_W, PACK_H);
    sketch::fill_round(kit, card, PACK_R, fade(PUSH_CARD_WHITE));
    let cover = area(
        x + PACK_THUMB_X,
        y + PACK_THUMB_Y,
        PACK_THUMB_SIZE,
        PACK_THUMB_SIZE,
    );
    if kit
        .draw_asset_cover(&pack.pack_key(), cover, PACK_THUMB_R)
        .is_err()
    {
        sketch::fill_round(kit, cover, PACK_THUMB_R, PUSH_CARD_ICE);
    }
    let right = x + PACK_TEXT_X + PACK_TEXT_W;
    let denom = format!("/ {}", pack.song_count);
    let denom_style = font_display(PACK_DENOM_SIZE, CHAP_INK_DIM);
    let denom_w = sketch::text_right(
        kit,
        &denom_style,
        &denom,
        right,
        y + PACK_COUNT_BASE,
        CHAP_INK_DIM,
    );
    let num_style = font_number(PACK_COUNT_SIZE, pack_count_ink(pack));
    let num_text = pack.owned_count().to_string();
    let num_w = sketch::text_right(
        kit,
        &num_style,
        &num_text,
        right - denom_w,
        y + PACK_COUNT_BASE,
        pack_count_ink(pack),
    );
    let name_w = PACK_TEXT_W - denom_w - num_w - 12.0 * K;
    let name_style = font_display(PACK_NAME_SIZE, CHAP_INK_NAME);
    let name = sketch::ellipsize(kit, &name_style, &pack.name, name_w);
    sketch::text(
        kit,
        &name_style,
        &name,
        x + PACK_TEXT_X,
        y + PACK_NAME_BASE,
        CHAP_INK_NAME,
    );
    let (clear_only, fc_only, pm, fail, _) = pack_counts(pack);
    let items = [
        ("PM", pm, PUSH_BAR_PM),
        ("FR", fc_only, PUSH_BAR_FC),
        ("通关", clear_only, PUSH_BAR_CLEARED),
        ("失败", fail, PUSH_BAR_FAIL),
    ];
    let dot = (6.0 * CHAP_SCALE).round();
    let gap = 4.0 * CHAP_SCALE;
    let mut cx = x + PACK_TEXT_X;
    for (index, (label, count, ink)) in items.iter().enumerate() {
        let (dot_ink, text_ink) = if *count == 0 {
            (PUSH_INK_MUTED, PUSH_INK_MUTED)
        } else {
            (*ink, CHAP_INK_STAT)
        };
        if index > 0 {
            cx += 10.0 * CHAP_SCALE;
        }
        let cy = y + PACK_FAN_BASE - PACK_FAN_SIZE * 0.36;
        kit.fill_rect(
            area(cx.round(), (cy - dot / 2.0).round(), dot, dot),
            dot_ink,
        );
        let style = font_text(PACK_FAN_SIZE, text_ink);
        let text = format!("{label} {count}");
        sketch::text(
            kit,
            &style,
            &text,
            cx + dot + gap,
            y + PACK_FAN_BASE,
            text_ink,
        );
        cx = cx + dot + gap + sketch::text_width(kit, &style, &text);
    }
    if pack.song_count > 0 && pack.owned >= pack.song_count {
        sketch::text_right(
            kit,
            &font_display(PACK_MAX_SIZE, CHAP_INK_MAX),
            "100% MAX",
            right,
            y + PACK_FAN_BASE,
            CHAP_INK_MAX,
        );
    } else if pack.loss > 0.0 {
        let style = font_display(PACK_MAX_SIZE, CHAP_INK_DIM);
        let text = format!("TOTAL LOSS {:.3}", pack.loss);
        let width = sketch::text_width(kit, &style, &text);
        if cx + 12.0 * CHAP_SCALE + width <= right {
            sketch::text_right(
                kit,
                &style,
                &text,
                right,
                y + PACK_FAN_BASE,
                CHAP_INK_DIM,
            );
        }
    }
    let bar = area(x + PACK_TEXT_X, y + PACK_BAR_Y, PACK_TEXT_W, PACK_BAR_H);
    stack(
        kit,
        bar,
        &[
            (clear_only as f32, PUSH_BAR_CLEARED),
            (fc_only as f32, PUSH_BAR_FC),
            (pm as f32, PUSH_BAR_PM),
            (fail as f32, PUSH_BAR_FAIL),
            (
                (pack.song_count.saturating_sub(pack.owned)) as f32,
                PUSH_BAR_TRACK,
            ),
        ],
    );
}

fn chapter_judge_text(song: &ChapSong) -> String {
    if !song.played {
        return String::from("P0 · F0 · L0");
    }
    let perfect = song.perfect.max(0);
    let mut pure = format!("P{perfect}");
    let shiny = song.shiny_perfect.max(0).min(perfect);
    if shiny > 0 {
        pure.push_str(&format!("(+{shiny})"));
    }
    format!("{pure} · F{} · L{}", song.near.max(0), song.miss.max(0))
}

static SLOT_MEMO: OnceLock<Memo<Image>> = OnceLock::new();

fn chap_slot(
    kit: &CanvasKit<'_>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: f32,
    ice: Option<(f32, f32)>,
) {
    let tag = match ice {
        Some((ice_x, ice_lean)) => format!("slot|{w}|{h}|{radius}|{ice_x}|{ice_lean}"),
        None => format!("slot|{w}|{h}|{radius}|none"),
    };
    let sheet = bake::sheet(kit, &SLOT_MEMO, tag.as_str(), w, h, |inner| {
        let box_ = area(0.0, 0.0, w, h);
        sketch::clip_round(inner, box_, radius, || {
            sketch::fill_round(inner, box_, radius, CHAP_SLOT_BG);
            hatch(inner, box_, 15, 3, CHAP_SLOT_INK);
            if let Some((ice_x, ice_lean)) = ice {
                sketch::fill_polygon(
                    inner,
                    &[
                        (ice_x, CHART_SPLIT_Y),
                        (w, CHART_SPLIT_Y),
                        (w, h),
                        (ice_x - ice_lean, h),
                    ],
                    CHAP_SLOT_ICE,
                );
            }
        });
    });
    if let Some(image) = sheet {
        bake::paste(kit, &image, area(x, y, w, h));
    }
}

fn chart_card(kit: &CanvasKit<'_>, x: f32, y: f32, song: &ChapSong) {
    let card = area(x, y, CHART_W, CHART_H);
    sketch::clip_round(kit, card, CHART_R, || {
        kit.fill_rect(card, fade(PUSH_CARD_WHITE));
        kit.fill_rect(
            area(x, y + CHART_SPLIT_Y, CHART_ICE_X, CHART_H - CHART_SPLIT_Y),
            fade(PUSH_CARD_ICE),
        );
        sketch::fill_polygon(
            kit,
            &[
                (x + CHART_ICE_X, y + CHART_SPLIT_Y),
                (x + CHART_W, y + CHART_SPLIT_Y),
                (x + CHART_W, y + CHART_H),
                (x + CHART_ICE_X - CHART_ICE_LEAN, y + CHART_H),
            ],
            fade(PUSH_ACCENT_BG),
        );
    });
    let thumb = area(
        x + CHART_THUMB_X,
        y + CHART_THUMB_Y,
        CHART_THUMB_SIZE,
        CHART_THUMB_SIZE,
    );
    if kit
        .draw_asset_cover(&song.jacket_key(), thumb, CHART_THUMB_R)
        .is_err()
    {
        sketch::fill_round(kit, thumb, CHART_THUMB_R, PUSH_CARD_ICE);
    }
    let title_style = font_display(CHART_TITLE_SIZE, PUSH_INK);
    if !song.title.is_empty() {
        let text = sketch::ellipsize(kit, &title_style, &song.title, CHART_TITLE_W);
        sketch::text(
            kit,
            &title_style,
            &text,
            x + CHART_TITLE_X,
            y + CHART_TITLE_BASE,
            PUSH_INK,
        );
    }
    let diff = song.difficulty.as_str().to_string();
    let meta_style = font_display(CHART_META_SIZE, PUSH_INK);
    let diff_w = sketch::text(
        kit,
        &meta_style,
        &diff,
        x + CHART_TITLE_X,
        y + CHART_META_BASE,
        PUSH_INK,
    );
    let mut cursor = x + CHART_TITLE_X + diff_w + 6.0 * K;
    cursor += sketch::text(
        kit,
        &font_number(CHART_META_SIZE, PUSH_ACCENT),
        &format!("· {}", song.const_text()),
        cursor,
        y + CHART_META_BASE,
        PUSH_ACCENT,
    );
    if let Some(rating) = song.rating_text() {
        sketch::text(
            kit,
            &font_display(CHART_META_SIZE, PUSH_INK_SUB),
            &rating,
            cursor + 7.0 * K,
            y + CHART_META_BASE,
            PUSH_INK_SUB,
        );
    }
    let cx = x + CHART_RIGHT_CX;
    let cy = y + CHART_GRADE_CY;
    if !song.played {
        sketch::text_center(
            kit,
            &font_display(CHART_IDLE_SIZE, CHAP_INK_DIM),
            "未记录",
            cx,
            cy + CHART_IDLE_SIZE * 0.36,
            CHAP_INK_DIM,
        );
    } else {
        widgets::grade_badge(kit, cx, cy, CHART_GRADE_H, song.grade);
    }
    sketch::text(
        kit,
        &font_number(CHART_SCORE_SIZE, PUSH_INK),
        &song.score_text(),
        x + CHART_SCORE_X,
        y + CHART_SCORE_BASE,
        PUSH_INK,
    );
    let judge_style = font_text(CHART_JUDGE_SIZE, PUSH_INK_SUB);
    let judge = chapter_judge_text(song);
    let judge_w = CHART_ICE_X - CHART_SCORE_X * 2.0;
    let judge = sketch::ellipsize(kit, &judge_style, &judge, judge_w);
    sketch::text(
        kit,
        &judge_style,
        &judge,
        x + CHART_SCORE_X,
        y + CHART_JUDGE_BASE,
        PUSH_INK_SUB,
    );
    sketch::text_right(
        kit,
        &font_number(CHART_LOSS_SIZE, PUSH_ACCENT),
        &song.loss_text(),
        x + CHART_W - CHART_LEFT_X,
        y + CHART_LOSS_BASE,
        PUSH_ACCENT,
    );
}

pub fn paint_chap(kit: &CanvasKit<'_>, input: &ChapInput) {
    let plan = chap_plan(input);
    let width = CHAP_WIDTH as f32;
    let height = chap_size(input).1 as f32;
    paper_backdrop(kit, width, height);
    let art = input
        .packs
        .first()
        .map(ChapPack::pack_key)
        .unwrap_or_default();
    ledger_art_wash(kit, &art, width, height);
    kit.fill_rect(area(0.0, 0.0, width, height), PUSH_BG_MASK);
    let head = if input.title.trim().is_empty() {
        CHAP_TITLE
    } else {
        input.title.trim()
    };
    let mut avail = CHAP_RIGHT - CHAP_PAD_L;
    let (plate_w, plate_x) = plate_box(kit, &input.badge, CHAP_RIGHT);
    if plate_w > 0.0 {
        avail = avail.min(plate_x - LEDGER_HEAD_BAR_GAP - CHAP_PAD_L);
    }
    micro_head(
        kit,
        MicroHead {
            title: head,
            note: &input.subtitle,
            x: CHAP_PAD_L,
            title_base: CHAP_TITLE_BASE,
            sub_base: CHAP_SUB_BASE,
            title_size: CHAP_TITLE_SIZE,
            sub_size: CHAP_SUB_SIZE,
            avail: avail.max(0.0),
        },
    );
    for section in &plan.sections {
        kit.fill_rect(
            area(CHAP_PAD_L, section.top.round(), CHAP_BAR_W, CHAP_BAR_H),
            PUSH_ACCENT,
        );
        sketch::text(
            kit,
            &font_display(CHAP_NAME_SIZE, PUSH_INK),
            &section.name,
            CHAP_NAME_X,
            section.top + CHAP_HEAD_BASE,
            PUSH_INK,
        );
        if !section.note.is_empty() {
            sketch::text_right(
                kit,
                &font_text(CHAP_FOOT_SIZE, PUSH_INK_SUB),
                &section.note,
                CHAP_RIGHT,
                section.top + CHAP_HEAD_BASE,
                PUSH_INK_SUB,
            );
        }
        for (index, (x, y)) in section.cards.iter().enumerate() {
            if let Some(pack) = section
                .packs
                .get(index)
                .and_then(|position| input.packs.get(*position))
            {
                pack_card(kit, *x, *y, pack);
            } else if let Some(song) = section.charts.get(index) {
                chart_card(kit, *x, *y, song);
            }
        }
        for (x, y) in &section.slots {
            if section.packs.is_empty() {
                chap_slot(
                    kit,
                    *x,
                    *y,
                    CHART_W,
                    CHART_H,
                    CHART_R,
                    Some((CHART_ICE_X, CHART_ICE_LEAN)),
                );
            } else {
                chap_slot(kit, *x, *y, PACK_W, PACK_H, PACK_R, None);
            }
        }
    }
    if !input.note.trim().is_empty() {
        sketch::text_right(
            kit,
            &font_text(CHAP_FOOT_SIZE, PUSH_INK_SUB),
            input.note.trim(),
            CHAP_RIGHT,
            plan.foot_y,
            PUSH_INK_SUB,
        );
    }
    sketch::text(
        kit,
        &font_display(CHAP_FOOT_SIZE, PUSH_INK_SUB),
        FOOT_SIGN.to_uppercase().as_str(),
        CHAP_PAD_L,
        plan.foot_y,
        PUSH_INK_SUB,
    );
    player::paint(
        kit,
        &block_of(&input.badge, CHAP_RIGHT, CHAP_PLAYER_CY).with_scale(CHAP_SCALE),
    );
}
