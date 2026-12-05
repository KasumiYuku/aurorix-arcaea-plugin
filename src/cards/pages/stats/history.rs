use super::*;

use aurorix_plugin::RenderCard;
use aurorix_render::{CanvasKit, RenderRequest};
use aurorix_render::skia_safe::Rect;
use crate::cards::{CardKind, sketch};
use crate::model::Grade;

pub const HIS_WIDTH: i32 = 804;

pub(super) const HIS_SHEET_W: f32 = HIS_WIDTH as f32;

pub(super) const HISTORY_ROW_H: f32 = 72.0 * 0.75 * K;

const HISTORY_HEAD_GAP: f32 = 26.0 * 0.75 * K;

const HISTORY_HEAD_H: f32 = 20.0 * 0.75 * K;

const HISTORY_COLS: [f32; 6] = [100.0, 0.0, 80.0, 140.0, 55.0, 120.0];

const HISTORY_DATE_W: f32 = 160.0 * 0.75 * K;

pub(super) const HISTORY_DATE_SIZE: f32 = SIZE_S;

pub(super) const HISTORY_SCORE_SIZE: f32 = SIZE_M;

const HISTORY_GRADE_SIZE: f32 = SIZE_S;

const HISTORY_JUDGE_SIZE: f32 = SIZE_XS;

const HISTORY_PTT_SIZE: f32 = SIZE_S;

const HISTORY_DELTA_SIZE: f32 = SIZE_S;

pub(super) const HISTORY_COL_DELTA: usize = 0;

const HISTORY_COL_PTT: usize = 2;

const HISTORY_COL_JUDGE: usize = 3;

const HISTORY_COL_GRADE: usize = 4;

pub(super) const HISTORY_COL_SCORE: usize = 5;

pub(super) const HISTORY_COL_DATE: usize = 6;

fn grade_label(grade: Grade) -> &'static str {
    match grade {
        Grade::ExPlus => "EX+",
        Grade::Pm => "PM",
        Grade::Fr => "FR",
        Grade::Ex => "EX",
        Grade::Aa => "AA",
        Grade::A => "A",
        Grade::B => "B",
        Grade::C => "C",
        Grade::D => "D",
    }
}

pub(super) fn his_subtitle(input: &HisInput) -> String {
    let title = input.song_title.trim();
    let artist = input.artist.trim();
    match (title.is_empty(), artist.is_empty()) {
        (true, true) => String::new(),
        (false, true) => title.to_string(),
        (true, false) => artist.to_string(),
        (false, false) => format!("{title} - {artist}"),
    }
}

fn history_gap() -> f32 {
    let used: f32 = HISTORY_DATE_W + HISTORY_COLS.iter().sum::<f32>() * 0.75 * K;
    let gap = (HIS_SHEET_W - 2.0 * MARGIN_X - used) / HISTORY_COLS.len() as f32;
    gap.max(12.0 * 0.75 * K)
}

pub(super) fn history_col_right(index: usize) -> f32 {
    let mut x = HIS_SHEET_W - MARGIN_X;
    let gap = history_gap();
    for col in HISTORY_COLS.iter().take(index) {
        x -= col * 0.75 * K + gap;
    }
    x
}

pub(super) fn history_col_left(index: usize) -> f32 {
    if index >= HISTORY_COLS.len() {
        return 0.0;
    }
    history_col_right(index) - HISTORY_COLS[index] * 0.75 * K
}

pub(super) fn history_cell_at(row: Rect, index: usize, size: f32) -> (f32, f32, bool) {
    let baseline = row.top() + row.height() / 2.0 + size * 0.36;
    match index {
        HISTORY_COL_DATE => (row.left(), baseline, false),
        HISTORY_COL_JUDGE => (history_col_left(index), baseline, false),
        _ => (history_col_right(index), baseline, true),
    }
}

const HISTORY_HEADS: [(usize, &str); 6] = [
    (HISTORY_COL_DATE, "日期"),
    (HISTORY_COL_SCORE, "分数"),
    (HISTORY_COL_GRADE, "评级"),
    (HISTORY_COL_JUDGE, "判定"),
    (HISTORY_COL_PTT, "单曲 PTT"),
    (HISTORY_COL_DELTA, "变化"),
];

pub(super) fn his_plan(input: &HisInput) -> HisPlan {
    let grid_top = player_bottom(compact_center_y()) + COMPACT_GRID_GAP;
    let col_x = MARGIN_X;
    let col_w = HIS_SHEET_W - 2.0 * MARGIN_X;
    let mut plan = HisPlan::default();
    let mut flow = Flow::new(grid_top);
    for section in &input.sections {
        let mut block = Block::default();
        let top = flow.open(&mut block);
        let head_base = top + HISTORY_HEAD_GAP;
        flow.advance(HISTORY_HEAD_GAP + HISTORY_HEAD_H);
        let rows = flow.rows(section.records.len(), HISTORY_ROW_H, 0.0, col_x, col_w);
        plan.sections.push(HisSectionPlan {
            block,
            head_base,
            rows,
        });
    }
    plan.last_bottom = flow.y;
    plan.height = plan.last_bottom + FOOTER_H;
    plan
}

pub fn his_size(input: &HisInput) -> (i32, i32) {
    (HIS_WIDTH, clamp_height(his_plan(input).height))
}

pub fn his_request(input: &HisInput) -> RenderRequest {
    let (width, height) = his_size(input);
    request_for(width, height).with_scale(1.5)
}

pub fn his_card(input: HisInput) -> RenderCard {
    let request = his_request(&input);
    let label = format!(
        "{} {}x{}",
        CardKind::His.label(),
        request.width,
        request.height
    );
    let cache_key = crate::cards::memo::fingerprint("his", &input);
    RenderCard::new(request, label, move |kit| paint_his(kit, &input)).with_cache_key(cache_key)
}

pub fn paint_his(kit: &CanvasKit<'_>, input: &HisInput) {
    let plan = his_plan(input);
    let width = HIS_WIDTH as f32;
    let height = his_size(input).1 as f32;
    let right = HIS_SHEET_W - MARGIN_X;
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
    let subtitle = his_subtitle(input);
    ledger_head(
        kit,
        &frame,
        input.title.trim(),
        subtitle.as_str(),
        "",
        plate_left,
    );
    player_block(kit, &input.badge, right, compact_center_y());
    for (index, section) in input.sections.iter().enumerate() {
        let Some(planned) = plan.sections.get(index) else {
            break;
        };
        let heading = section.heading();
        let note = section.note();
        section_head(
            kit,
            MARGIN_X,
            right,
            planned.block.title_base,
            heading.as_str(),
            note.as_str(),
            SECTION_RULE_STRONG,
        );
        let row_area = area(MARGIN_X, planned.head_base, right - MARGIN_X, 0.0);
        let head_style = font_text(SIZE_XS, INK_HEAD);
        for (column, label) in HISTORY_HEADS {
            let (x, _, align_right) = history_cell_at(row_area, column, SIZE_XS);
            if align_right {
                sketch::text_right(kit, &head_style, label, x, planned.head_base, INK_HEAD);
            } else {
                sketch::text(kit, &head_style, label, x, planned.head_base, INK_HEAD);
            }
        }
        for (position, record) in section.records.iter().enumerate() {
            let Some(row) = planned.rows.get(position) else {
                break;
            };
            paint_his_row(kit, *row, record, position + 1 == section.records.len());
        }
    }
    ledger_foot_dated(kit, plan.last_bottom, MARGIN_X, right);
}

fn paint_his_row(kit: &CanvasKit<'_>, row: Rect, record: &HisRecord, first: bool) {
    let date_style = font_text(HISTORY_DATE_SIZE, INK_SUB);
    let date = sketch::ellipsize(kit, &date_style, &record.label, HISTORY_DATE_W);
    let (x, base, _) = history_cell_at(row, HISTORY_COL_DATE, HISTORY_DATE_SIZE);
    sketch::text(kit, &date_style, &date, x, base, INK_SUB);
    let (x, base, _) = history_cell_at(row, HISTORY_COL_SCORE, HISTORY_SCORE_SIZE);
    sketch::text_right(
        kit,
        &font_number(HISTORY_SCORE_SIZE, INK_STRONG),
        &thousands(record.score),
        x,
        base,
        INK_STRONG,
    );
    let (x, base, _) = history_cell_at(row, HISTORY_COL_GRADE, HISTORY_GRADE_SIZE);
    sketch::text_right(
        kit,
        &font_display(HISTORY_GRADE_SIZE, INK_STRONG),
        grade_label(record.grade_or_computed()),
        x,
        base,
        INK_STRONG,
    );
    let (x, base, _) = history_cell_at(row, HISTORY_COL_JUDGE, HISTORY_JUDGE_SIZE);
    let style = font_text(HISTORY_JUDGE_SIZE, INK_SUB);
    let mut cursor = x;
    let segments = match record.has_judgement() {
        true => vec![
            match record.normal_perfect > 0 {
                true => format!("P{}(-{})", record.perfect, record.normal_perfect),
                false => format!("P{}", record.perfect),
            },
            format!("F{}", record.far),
            format!("L{}", record.lost),
        ],
        false => vec![String::from("—")],
    };
    for segment in segments {
        let text = format!("{segment}  ");
        cursor += sketch::text(kit, &style, &text, cursor, base, INK_SUB);
    }
    let (x, base, _) = history_cell_at(row, HISTORY_COL_PTT, HISTORY_PTT_SIZE);
    let ptt_text = if record.ptt > 0.0 {
        format!("{:.3}", record.ptt)
    } else {
        String::from("—")
    };
    sketch::text_right(
        kit,
        &font_number(HISTORY_PTT_SIZE, INK_SUB),
        &ptt_text,
        x,
        base,
        INK_SUB,
    );
    let (x, base, _) = history_cell_at(row, HISTORY_COL_DELTA, HISTORY_DELTA_SIZE);
    sketch::text_right(
        kit,
        &font_display(HISTORY_DELTA_SIZE, INK_SUB),
        &record.delta_text(first),
        x,
        base,
        INK_SUB,
    );
    kit.fill_rect(
        area(row.left(), row.bottom() - 1.0, row.width(), 1.0),
        ROW_RULE,
    );
}
