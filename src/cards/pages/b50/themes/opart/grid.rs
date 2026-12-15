use aurorix_render::skia_safe::Rect;
use aurorix_render::CanvasKit;

use crate::cards::pages::b50::card;
use crate::cards::pages::b50::B50Input;
use crate::cards::sketch;
use crate::domain::{BoardKind, BoardRow};

use super::{
    area, art, body, chip, chip_width, clear_tag, display, frame, is_pure, rule_h, rule_v, BLACK,
    GRID_BOTTOM, GRID_TOP, LINE, M, W, WHITE,
};

const COLS: usize = 5;

const ROWS: usize = 10;

const PAD: f32 = 24.0;

const ART: f32 = 140.0;

const ART_TOP: f32 = 39.0;

const ROW_1: f32 = 64.0;

const ROW_2: f32 = 103.0;

const ROW_3: f32 = 142.0;

const ROW_4: f32 = 178.0;

pub(crate) fn paint(kit: &CanvasKit<'_>, input: &B50Input) {
    let rows = input.board_rows();
    let table = area(M, GRID_TOP, W - M * 2.0, GRID_BOTTOM - GRID_TOP);
    let cell_w = table.width() / COLS as f32;
    let cell_h = table.height() / ROWS as f32;
    for index in 1..COLS {
        rule_v(
            kit,
            table.left() + cell_w * index as f32,
            table.top(),
            table.bottom(),
        );
    }
    for index in 1..ROWS {
        rule_h(
            kit,
            table.left(),
            table.right(),
            table.top() + cell_h * index as f32,
        );
    }
    frame(kit, table);
    for (index, row) in rows.iter().enumerate() {
        let line = index / COLS;
        if line >= ROWS {
            break;
        }
        let cell = area(
            table.left() + (index % COLS) as f32 * cell_w,
            table.top() + line as f32 * cell_h,
            cell_w,
            cell_h,
        );
        entry(kit, input.board, row, index + 1, cell);
    }
}

fn entry(kit: &CanvasKit<'_>, board: Option<BoardKind>, row: &BoardRow, rank: usize, cell: Rect) {
    let left = cell.left() + LINE + PAD;
    let right = cell.right() - PAD;
    let thumb = area(left, cell.top() + ART_TOP, ART, ART);
    match card::jacket_key(kit, row) {
        Some(key) => art(kit, &key, thumb),
        None => {
            kit.fill_rect(thumb, BLACK);
            frame(kit, thumb);
        }
    }
    let text_left = thumb.right() + 20.0;
    let tag = card::over_word(board, row).unwrap_or_else(|| clear_tag(row.clear_type));
    let tag_width = chip_width(kit, tag);
    let chip_left = right - tag_width;
    let (fill, ink) = match is_pure(row.clear_type) {
        true => (BLACK, WHITE),
        false => (WHITE, BLACK),
    };
    chip(
        kit,
        area(chip_left, cell.top() + 35.0, tag_width, 34.0),
        tag,
        fill,
        ink,
    );
    let head = cell.top() + ROW_1;
    let rank_text = format!("#{rank:02}");
    let mut cursor = text_left
        + sketch::text(
            kit,
            &display(26.0, BLACK),
            rank_text.as_str(),
            text_left,
            head,
            BLACK,
        ) + 14.0;
    cursor += sketch::text(
        kit,
        &display(20.0, BLACK),
        row.difficulty.as_str(),
        cursor,
        head,
        BLACK,
    ) + 10.0;
    if row.has_constant && row.constant > 0.0 {
        let constant = format!("{:.1}", row.constant);
        let width = sketch::text_width(kit, &body(20.0, BLACK), constant.as_str());
        if cursor + width <= chip_left - 16.0 {
            sketch::text(
                kit,
                &body(20.0, BLACK),
                constant.as_str(),
                cursor,
                head,
                BLACK,
            );
        }
    }
    let title_style = body(26.0, BLACK);
    let title = sketch::ellipsize(kit, &title_style, &row.title, right - text_left);
    sketch::text(kit, &title_style, &title, text_left, cell.top() + ROW_2, BLACK);
    let score = sketch::thousands(row.score);
    sketch::text(
        kit,
        &display(32.0, BLACK),
        score.as_str(),
        text_left,
        cell.top() + ROW_3,
        BLACK,
    );
    let rating_style = display(16.0, BLACK);
    let rating = match row.rating > 0.0 {
        true => format!("{:.5}", row.rating),
        false => String::from("—"),
    };
    let rating_width = sketch::text_width(kit, &rating_style, rating.as_str());
    sketch::text_right(
        kit,
        &rating_style,
        rating.as_str(),
        right,
        cell.top() + ROW_4,
        BLACK,
    );
    judge(
        kit,
        row,
        text_left,
        cell.top() + ROW_4,
        right - text_left - rating_width - 12.0,
    );
}

fn judge(kit: &CanvasKit<'_>, row: &BoardRow, x: f32, baseline: f32, limit: f32) {
    let style = body(16.0, BLACK);
    let (full, short) = judge_text(row);
    let text = match sketch::text_width(kit, &style, full.as_str()) <= limit {
        true => full,
        false => match sketch::text_width(kit, &style, short.as_str()) <= limit {
            true => short,
            false => sketch::ellipsize(kit, &style, short.as_str(), limit),
        },
    };
    sketch::text(kit, &style, text.as_str(), x, baseline, BLACK);
}

fn judge_text(row: &BoardRow) -> (String, String) {
    if !row.has_judgement {
        return (String::from("—"), String::from("—"));
    }
    let pure = (row.object_amount - row.far - row.lost).max(0);
    let far = sketch::thousands(row.far);
    let lost = sketch::thousands(row.lost);
    let short = format!("P{} F{} L{}", sketch::thousands(pure), far, lost);
    let full = match row.normal_perfect > 0 {
        true => format!(
            "P{}(-{}) F{} L{}",
            sketch::thousands(pure),
            row.normal_perfect,
            far,
            lost
        ),
        false => short.clone(),
    };
    (full, short)
}
