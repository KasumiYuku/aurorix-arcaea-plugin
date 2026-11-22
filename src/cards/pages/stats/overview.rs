use super::*;

use aurorix_plugin::RenderCard;
use aurorix_render::{CanvasKit, Color, RenderRequest};
use aurorix_render::skia_safe::Rect;
use crate::cards::{CardKind, sketch};

pub const STATS_WIDTH: i32 = 1080;

const HEAD_SIZE: f32 = 16.0 * 0.75 * K;

const COMP_BAR_GAP: f32 = 10.0 * 0.75 * K;

const PROFILE_COL_INSET_R: f32 = 16.0 * 0.75 * K;

const PROFILE_COL_GAP: f32 = 28.0 * 0.75 * K;

const STATS_BAND_ROW_H: f32 = 76.0 * 0.75 * K;

const STATS_BAND_GAP: f32 = 12.0 * 0.75 * K;

pub(super) const STATS_BAND_BAR_H: f32 = 16.0 * 0.75 * K;

const STATS_BAND_NAME_W: f32 = 112.0 * 0.75 * K;

pub(super) const STATS_CONST_PLOT_H: f32 = 210.0 * 0.75 * K;

const STATS_CONST_HEADROOM: f32 = 56.0 * 0.75 * K;

const STATS_CONST_LABEL_SIZE: f32 = SIZE_XS;

const STATS_CONST_VALUE_SIZE: f32 = SIZE_M;

const STATS_CONST_FOOT_ROOM: f32 = 12.0 * 0.75 * K + STATS_CONST_LABEL_SIZE + 10.0 * 0.75 * K;

const STATS_CONST_BAR_MAX_W: f32 = 120.0 * 0.75 * K;

const STATS_GRADE_ROW_H: f32 = 58.0 * 0.75 * K;

const STATS_GRADE_PAIR_W: f32 = 124.0 * 0.75 * K;

const STATS_GRADE_GAP: f32 = 6.0 * 0.75 * K;

const STATS_GRADE_VALUE_SIZE: f32 = 28.0 * 0.75 * K;

const STATS_SHORT_ROW_H: f32 = 64.0 * 0.75 * K;

const STATS_SHORT_THUMB: f32 = 44.0 * 0.75 * K;

const STATS_SHORT_GAP: f32 = 18.0 * 0.75 * K;

const STATS_SHORT_NOTE_TOP: f32 = 36.0 * 0.75 * K;

const STATS_BAND_COLS: [f32; 5] = [150.0, 96.0, 96.0, 96.0, 130.0];

const STATS_SHORT_COLS: [f32; 5] = [140.0, 72.0, 170.0, 72.0, 72.0];

const SECTION_RULE: Color = Color::new(0xC1, 0xBA, 0xCB, 0xB4);

const BAND_NONE: Color = Color::new(0xDE, 0xD8, 0xE2, 0xFF);

const BAND_UNCLEAR: Color = Color::new(0xBC, 0xB2, 0xC8, 0xFF);

const BAND_CLEARED: Color = Color::new(0x93, 0x87, 0x9F, 0xFF);

const BAND_FC: Color = Color::new(0x5F, 0x52, 0x69, 0xFF);

const BAND_PM: Color = Color::new(0x7C, 0x5F, 0x33, 0xFF);

const CONST_REST: Color = Color::new(0xC3, 0xBA, 0xCC, 0xFF);

const KICKER_STATS: &str = "PLAYER REPORT";

fn ledger_foot(kit: &CanvasKit<'_>, foot_y: f32, x0: f32, x1: f32) {
    foot_rule(kit, foot_y, x0, x1);
    sketch::text(
        kit,
        &font_text(SIZE_S, INK_SUB),
        FOOT_SIGN,
        x0,
        foot_y + FOOT_TEXT_TOP,
        INK_SUB,
    );
}

fn stats_band_scale(width: f32) -> f32 {
    let full = LEDGER_W - 2.0 * MARGIN_X;
    if width <= 0.0 || width >= full {
        return 1.0;
    }
    let need = full - STATS_BAND_NAME_W - 90.0 * 0.75 * K;
    let avail = width - STATS_BAND_NAME_W - 90.0 * 0.75 * K;
    if need <= 0.0 {
        return 1.0;
    }
    (avail / need).max(0.55)
}

fn stats_band_right(x1: f32, width: f32, index: usize) -> f32 {
    let k = stats_band_scale(width);
    let mut x = x1 - PROFILE_COL_INSET_R;
    for col in STATS_BAND_COLS.iter().take(index) {
        x -= col * 0.75 * K * k + PROFILE_COL_GAP * k;
    }
    x
}

pub(super) fn stats_band_bar(row: Rect) -> Rect {
    let k = stats_band_scale(row.width());
    let last = STATS_BAND_COLS.len() - 1;
    let x0 = row.left() + STATS_BAND_NAME_W;
    let x1 = stats_band_right(row.right(), row.width(), last)
        - STATS_BAND_COLS[last] * 0.75 * K * k
        - 20.0 * 0.75 * K;
    area(
        x0,
        row.top() + (row.height() - STATS_BAND_BAR_H) / 2.0,
        (x1 - x0).max(0.0),
        STATS_BAND_BAR_H,
    )
}

fn grade_pair_x(x0: f32, width: f32, index: usize, count: usize) -> f32 {
    if count <= 1 {
        return x0;
    }
    let spare = (width - count as f32 * STATS_GRADE_PAIR_W).max(0.0);
    x0 + index as f32 * (STATS_GRADE_PAIR_W + spare / (count as f32 - 1.0))
}

fn grade_pair_cells(width: f32) -> usize {
    let width = if width <= 0.0 {
        LEDGER_W - 2.0 * MARGIN_X
    } else {
        width
    };
    ((width / (120.0 * 0.75 * K + STATS_GRADE_GAP)) as usize).max(1)
}

fn short_col_right(x1: f32, index: usize) -> f32 {
    let mut x = x1;
    for col in STATS_SHORT_COLS.iter().take(index) {
        x -= col * 0.75 * K + 36.0 * 0.75 * K;
    }
    x
}

pub(super) fn stats_plan(input: &StatsInput) -> StatsPlan {
    let col_x = MARGIN_X;
    let col_w = LEDGER_W - 2.0 * MARGIN_X;
    let grid_top = player_bottom(compact_center_y()) + COMPACT_GRID_GAP;
    let short_note = !input.short_title.is_empty() && input.short.is_empty();
    let mut plan = StatsPlan::default();
    let mut flow = Flow::new(grid_top);
    if !input.bands.is_empty() {
        flow.open(&mut plan.bands);
        plan.bands.head_base = flow.y + 26.0 * 0.75 * K;
        flow.advance(plan.bands.head_base + 18.0 * 0.75 * K - flow.y);
        plan.band_rows =
            flow.rows(input.bands.len(), STATS_BAND_ROW_H, STATS_BAND_GAP, col_x, col_w);
    }
    if !input.consts.is_empty() {
        flow.open(&mut plan.consts);
        flow.advance(STATS_CONST_HEADROOM);
        plan.plot = area(col_x, flow.y, col_w, STATS_CONST_PLOT_H);
        flow.advance(STATS_CONST_PLOT_H + STATS_CONST_FOOT_ROOM);
    }
    if !input.grades.is_empty() {
        flow.open(&mut plan.grades);
        flow.advance(STATS_GRADE_ROW_H);
    }
    if !input.short.is_empty() || short_note {
        flow.open(&mut plan.short);
        if !input.short.is_empty() {
            plan.short.head_base = flow.y + 26.0 * 0.75 * K;
            flow.advance(plan.short.head_base + 18.0 * 0.75 * K - flow.y);
            plan.short_rows = flow.rows(input.short.len(), STATS_SHORT_ROW_H, 0.0, col_x, col_w);
        }
        if short_note {
            let base = plan.short.rule_y + STATS_SHORT_NOTE_TOP;
            flow.advance(base + 10.0 * 0.75 * K - flow.y);
        }
    }
    plan.last_bottom = flow.y;
    plan.height = plan.last_bottom + FOOTER_H;
    plan
}

pub fn stats_size(input: &StatsInput) -> (i32, i32) {
    (STATS_WIDTH, clamp_height(stats_plan(input).height))
}

pub fn stats_request(input: &StatsInput) -> RenderRequest {
    let (width, height) = stats_size(input);
    request_for(width, height).with_scale(1.5)
}

pub fn stats_card(input: StatsInput) -> RenderCard {
    let request = stats_request(&input);
    let label = format!(
        "{} {}x{}",
        CardKind::Stats.label(),
        request.width,
        request.height
    );
    let cache_key = crate::cards::memo::fingerprint("stats", &input);
    RenderCard::new(request, label, move |kit| paint_stats(kit, &input)).with_cache_key(cache_key)
}

pub fn paint_stats(kit: &CanvasKit<'_>, input: &StatsInput) {
    let plan = stats_plan(input);
    let width = STATS_WIDTH as f32;
    let height = stats_size(input).1 as f32;
    let right = LEDGER_W - MARGIN_X;
    paper_backdrop(kit, width, height);
    ledger_art_wash(kit, &input.art_key(), width, height);
    let frame = LedgerFrame {
        left: MARGIN_X,
        right,
        brand_right: false,
        no_brand: true,
        brand_rule_y: 0.0,
    };
    let (plate_w, plate_x) = plate_box(kit, &input.badge, right);
    let plate_left = if plate_w > 0.0 { plate_x } else { 0.0 };
    ledger_head(
        kit,
        &frame,
        input.title.trim(),
        &input.note,
        KICKER_STATS,
        plate_left,
    );
    player_block(kit, &input.badge, right, compact_center_y());
    paint_stats_bands(kit, input, &plan, right);
    paint_stats_consts(kit, input, &plan, right);
    paint_stats_grades(kit, input, &plan, right);
    paint_stats_short(kit, input, &plan, right);
    ledger_foot(kit, plan.last_bottom, MARGIN_X, right);
}

fn paint_stats_short(kit: &CanvasKit<'_>, input: &StatsInput, plan: &StatsPlan, right: f32) {
    if input.short_title.is_empty() || !plan.short.have {
        return;
    }
    section_head(
        kit,
        MARGIN_X,
        right,
        plan.short.title_base,
        &input.short_title,
        "",
        SECTION_RULE,
    );
    let (x0, x1) = (MARGIN_X, right);
    if input.short.is_empty() {
        let base = plan.short.rule_y + STATS_SHORT_NOTE_TOP;
        let style = font_text(SECTION_SIZE * 0.62, INK_SUB);
        sketch::text(kit, &style, &input.short_note, x0, base, INK_SUB);
        return;
    }
    let head_style = font_text(HEAD_SIZE, INK_HEAD);
    sketch::text(
        kit,
        &head_style,
        "曲目",
        x0 + STATS_SHORT_THUMB + STATS_SHORT_GAP,
        plan.short.head_base,
        INK_HEAD,
    );
    for (index, name) in stats_short_heads().iter().enumerate() {
        sketch::text_right(
            kit,
            &head_style,
            name,
            short_col_right(x1, index),
            plan.short.head_base,
            INK_HEAD,
        );
    }
    for (index, item) in input.short.iter().enumerate() {
        let Some(row) = plan.short_rows.get(index) else {
            break;
        };
        stats_short_row(kit, *row, item);
        if index + 1 < plan.short_rows.len() {
            kit.fill_rect(area(x0, row.bottom(), x1 - x0, 1.0), ROW_RULE);
        }
    }
}

fn stats_short_row(kit: &CanvasKit<'_>, row: Rect, item: &StatsRow) {
    let box_ = area(
        row.left(),
        row.top() + (row.height() - STATS_SHORT_THUMB) / 2.0,
        STATS_SHORT_THUMB,
        STATS_SHORT_THUMB,
    );
    thumb(kit, box_, &item.song_id);
    let width = stats_short_title_w(row);
    if width > 0.0 && !item.title.is_empty() {
        let style = font_text(SIZE_M, INK_STRONG);
        let text = sketch::ellipsize(kit, &style, &item.title, width);
        let base = row.top() + row.height() / 2.0 + SIZE_M * 0.36;
        sketch::text(kit, &style, &text, stats_short_title_x(row), base, INK_STRONG);
    }
    let base = row.top() + row.height() / 2.0 + SIZE_S * 0.36;
    let cell = font_number(SIZE_S, INK_SUB);
    sketch::text_right(kit, &cell, &item.diff, short_col_right(row.right(), 4), base, INK_SUB);
    sketch::text_right(
        kit,
        &cell,
        &stats_const_text(item),
        short_col_right(row.right(), 3),
        base,
        INK_SUB,
    );
    let score = font_number(SIZE_S, INK_STRONG);
    sketch::text_right(
        kit,
        &score,
        &thousands(item.score),
        short_col_right(row.right(), 2),
        base,
        INK_STRONG,
    );
    let ink = stats_grade_ink(&item.grade);
    let grade = font_number(SIZE_S, ink);
    sketch::text_right(kit, &grade, &item.grade, short_col_right(row.right(), 1), base, ink);
    sketch::text_right(
        kit,
        &cell,
        &stats_need_text(item),
        short_col_right(row.right(), 0),
        base,
        INK_SUB,
    );
}

fn stats_short_title_x(row: Rect) -> f32 {
    row.left() + STATS_SHORT_THUMB + STATS_SHORT_GAP
}

fn stats_short_title_w(row: Rect) -> f32 {
    short_col_left(row.right(), 4) - 24.0 * 0.75 * K - stats_short_title_x(row)
}

fn short_col_left(x1: f32, index: usize) -> f32 {
    short_col_right(x1, index) - STATS_SHORT_COLS[index] * 0.75 * K
}

fn stats_short_heads() -> [&'static str; 5] {
    ["距下一档", "评级", "分数", "定数", "难度"]
}

fn stats_const_text(item: &StatsRow) -> String {
    if !item.known {
        return String::from("—");
    }
    format!("{:.1}", item.constant)
}

fn stats_need_text(item: &StatsRow) -> String {
    if item.need <= 0 {
        return String::from("满分");
    }
    format!("+{}", thousands(item.need))
}

fn stats_grade_ink(grade: &str) -> Color {
    if grade == "PM" {
        BAND_PM
    } else {
        INK_SUB
    }
}

fn band_heads() -> [&'static str; 5] {
    ["均分", "PM", "FR", "通关", "已记录/总"]
}

fn band_segments(band: &StatsBand) -> Vec<(f32, Color)> {
    let total = band.total.max(0);
    let pm = band.pm.clamp(0, total);
    let fc = band.full_combo.clamp(pm, total);
    let cleared = band.cleared.clamp(fc, total);
    let played = band.played.clamp(cleared, total);
    vec![
        ((total - played) as f32, BAND_NONE),
        ((played - cleared) as f32, BAND_UNCLEAR),
        ((cleared - fc) as f32, BAND_CLEARED),
        ((fc - pm) as f32, BAND_FC),
        (pm as f32, BAND_PM),
    ]
}

fn band_avg_text(band: &StatsBand) -> String {
    if band.played <= 0 {
        return String::from("—");
    }
    thousands((band.avg_score + 0.5) as i64)
}

const BAND_LEGEND: [(&str, Color); 5] = [
    ("未打", BAND_NONE),
    ("未通", BAND_UNCLEAR),
    ("通关", BAND_CLEARED),
    ("FR", BAND_FC),
    ("PM", BAND_PM),
];

fn band_legend(kit: &CanvasKit<'_>, x: f32, base: f32) {
    let style = font_text(HEAD_SIZE, INK_SUB);
    let mut cursor = x;
    cursor += sketch::text(kit, &style, "条 =", cursor, base, INK_SUB) + 10.0 * 0.75 * K;
    for (label, ink) in BAND_LEGEND {
        kit.fill_rect(
            area(cursor, base - 10.0 * 0.75 * K, 6.0 * 0.75 * K, 6.0 * 0.75 * K),
            ink,
        );
        cursor += 6.0 * 0.75 * K + 8.0 * 0.75 * K;
        cursor += sketch::text(kit, &style, label, cursor, base, INK_SUB) + 12.0 * 0.75 * K;
    }
}

fn paint_stats_grades(kit: &CanvasKit<'_>, input: &StatsInput, plan: &StatsPlan, right: f32) {
    if input.grades.is_empty() || !plan.grades.have {
        return;
    }
    section_head(kit, MARGIN_X, right, plan.grades.title_base, "评级构成", "", SECTION_RULE);
    let col_w = right - MARGIN_X;
    let count = input.grades.len().min(grade_pair_cells(col_w));
    let base = plan.grades.rule_y + STATS_GRADE_ROW_H / 2.0 + STATS_GRADE_VALUE_SIZE * 0.34;
    for (index, grade) in input.grades.iter().take(count).enumerate() {
        let pair = grade_pair_x(MARGIN_X, col_w, index, count);
        sketch::text_right(
            kit,
            &font_text(SIZE_M, INK_STRONG),
            &grade.name,
            pair + 44.0 * 0.75 * K,
            base,
            INK_STRONG,
        );
        sketch::text(
            kit,
            &font_number(STATS_GRADE_VALUE_SIZE, INK_STRONG),
            &grade.count.to_string(),
            pair + 60.0 * 0.75 * K,
            base,
            INK_STRONG,
        );
    }
}

fn paint_stats_consts(kit: &CanvasKit<'_>, input: &StatsInput, plan: &StatsPlan, right: f32) {
    if input.consts.is_empty() || plan.plot.width() <= 0.0 {
        return;
    }
    let mut note = String::from("柱高 谱面 · 青色 已玩");
    if !input.const_note.is_empty() {
        note.push_str(" · ");
        note.push_str(&input.const_note);
    }
    section_head(kit, MARGIN_X, right, plan.consts.title_base, "定数细分", &note, SECTION_RULE);
    let max = input.consts.iter().map(|item| item.total).max().unwrap_or(0).max(0) as f32;
    let n = input.consts.len();
    let axis_y = plan.plot.bottom() - 1.0;
    kit.fill_rect(area(plan.plot.left(), axis_y, plan.plot.width(), 1.0), SECTION_RULE);
    let plot_h = (axis_y - plan.plot.top()).max(0.0);
    for (index, item) in input.consts.iter().enumerate() {
        let slot = plan.plot.width() / n as f32;
        let mut width = slot - COMP_BAR_GAP;
        if width <= 0.0 {
            width = slot;
        }
        let mut left = plan.plot.left() + index as f32 * slot + COMP_BAR_GAP / 2.0;
        if width > STATS_CONST_BAR_MAX_W {
            left += (width - STATS_CONST_BAR_MAX_W) / 2.0;
            width = STATS_CONST_BAR_MAX_W;
        }
        let value = item.total as f32;
        let bar_h = if value <= 0.0 || max <= 0.0 || plot_h <= 0.0 {
            0.0
        } else if value >= max {
            plot_h
        } else {
            plot_h * value / max
        };
        let top = axis_y - bar_h;
        if bar_h > 0.0 {
            kit.fill_rect(area(left, top, width, bar_h), CONST_REST);
            let ratio = if item.total <= 0 { 0.0 } else { item.played as f32 / item.total as f32 };
            let fill = if ratio <= 0.0 { 0.0 } else if ratio >= 1.0 { bar_h } else { bar_h * ratio };
            if fill > 0.0 {
                kit.fill_rect(area(left, axis_y - fill, width, fill), BAND_FC);
            }
        }
        let text = format!("{}/{}", item.played, item.total);
        let value_style = font_text(STATS_CONST_VALUE_SIZE, INK_STRONG);
        sketch::text_center(kit, &value_style, &text, left + width / 2.0, top - COMP_BAR_GAP, INK_STRONG);
        let label = format!("{:.1}", item.constant);
        let label_style = font_text(STATS_CONST_LABEL_SIZE, INK_SUB);
        let label_base = plan.plot.bottom() + COMP_BAR_GAP + STATS_CONST_LABEL_SIZE;
        sketch::text_center(kit, &label_style, &label, left + width / 2.0, label_base, INK_SUB);
    }
}

fn paint_stats_bands(kit: &CanvasKit<'_>, input: &StatsInput, plan: &StatsPlan, right: f32) {
    if input.bands.is_empty() || !plan.bands.have {
        return;
    }
    section_head(kit, MARGIN_X, right, plan.bands.title_base, "完成度", "", SECTION_RULE);
    let head_style = font_text(HEAD_SIZE, INK_SUB);
    for (index, name) in band_heads().iter().enumerate() {
        sketch::text_right(
            kit,
            &head_style,
            name,
            stats_band_right(right, right - MARGIN_X, index),
            plan.bands.head_base,
            INK_SUB,
        );
    }
    if let Some(row) = plan.band_rows.first() {
        let bar = stats_band_bar(*row);
        if bar.width() >= 300.0 * 0.75 * K {
            band_legend(kit, bar.left(), plan.bands.head_base);
        }
    }
    for (index, band) in input.bands.iter().enumerate() {
        let Some(row) = plan.band_rows.get(index) else {
            break;
        };
        let base = row.top() + row.height() / 2.0;
        sketch::text(
            kit,
            &font_number(SIZE_M, INK_STRONG),
            &band.name,
            row.left(),
            base + SIZE_M * 0.36,
            INK_STRONG,
        );
        stack(kit, stats_band_bar(*row), &band_segments(band));
        let cells = [
            (band_avg_text(band), INK_STRONG),
            (band.pm.to_string(), INK_SUB),
            (band.full_combo.to_string(), INK_SUB),
            (band.cleared.to_string(), INK_SUB),
            (format!("{}/{}", band.played, band.total), INK_STRONG),
        ];
        for (cell, (value, ink)) in cells.iter().enumerate() {
            sketch::text_right(
                kit,
                &font_number(SIZE_S, *ink),
                value,
                stats_band_right(row.right(), row.width(), cell),
                base + SIZE_S * 0.36,
                *ink,
            );
        }
    }
}
