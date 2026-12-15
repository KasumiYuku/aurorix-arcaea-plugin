use aurorix_render::{CanvasKit, Color, TextStyle};

use crate::cards::pages::b50::card::{jacket_key, over_word};
use crate::cards::pages::b50::B50Input;
use crate::cards::sketch;
use crate::domain::board::{
    BoardKind, BoardRow, CLEAR_EASY, CLEAR_FULL_RECALL, CLEAR_HARD, CLEAR_PURE_MEMORY,
    CLEAR_TRACK_COMPLETE, CLEAR_TRACK_LOST,
};

use super::{
    area, band, link, mono, picture, serif, BEVEL, BORDER, CARD_LINE_BOTTOM, CARD_LINE_SCORE,
    CARD_LINE_TITLE, CARD_LINE_TOP, CARD_SCORE_SIZE, CARD_TITLE_SIZE, CELL_H, CELL_W, COLS,
    CONTENT_W, DIFF_SIZE, EDGE, FAINT, GAP, GRADE_SIZE, GRID_Y0, GREEN, INK, JACKET, JACKET_TEXT_R,
    JACKET_TEXT_X, JACKET_X, JACKET_Y, JUDGE_SIZE, M, PAPER, RANK_SIZE, RATE_SIZE, ROWS, SLOTS,
    STRIPE,
};

pub(crate) fn paint(kit: &CanvasKit<'_>, input: &B50Input) {
    let rows = input.board_rows();
    net(kit);
    for slot in 0..SLOTS {
        let (x, y) = cell(slot);
        match rows.get(slot) {
            Some(row) => card(kit, input.board, x, y, row),
            None => empty(kit, x, y),
        }
    }
}

fn cell(slot: usize) -> (f32, f32) {
    (
        M + (slot % COLS) as f32 * CELL_W,
        GRID_Y0 + (slot / COLS) as f32 * CELL_H,
    )
}

fn net(kit: &CanvasKit<'_>) {
    let right = M + CONTENT_W;
    let bottom = GRID_Y0 + CELL_H * ROWS as f32;
    let width = CELL_W - GAP * 2.0;
    let height = CELL_H - GAP * 2.0;
    for slot in 0..SLOTS {
        let (x, y) = cell(slot);
        let left = x + GAP;
        let top = y + GAP;
        let fill = match (slot / COLS).is_multiple_of(2) {
            true => PAPER,
            false => STRIPE,
        };
        kit.fill_rect(area(left, top, width, height), fill);
        band(kit, left, top, width, BORDER, EDGE);
        band(kit, left, top, BORDER, height, EDGE);
        band(kit, left, top + height - BORDER, width, BORDER, BEVEL);
        band(kit, left + width - BORDER, top, BORDER, height, BEVEL);
    }
    band(kit, M - GAP, GRID_Y0 - GAP, right - M + GAP * 2.0, BORDER, EDGE);
    band(kit, M - GAP, bottom + GAP - BORDER, right - M + GAP * 2.0, BORDER, EDGE);
    band(kit, M - GAP, GRID_Y0 - GAP, BORDER, bottom - GRID_Y0 + GAP * 2.0, EDGE);
    band(
        kit,
        right + GAP - BORDER,
        GRID_Y0 - GAP,
        BORDER,
        bottom - GRID_Y0 + GAP * 2.0,
        EDGE,
    );
}

fn card(kit: &CanvasKit<'_>, board: Option<BoardKind>, x: f32, y: f32, row: &BoardRow) {
    let key = jacket_key(kit, row);
    picture(
        kit,
        key.as_deref(),
        x + JACKET_X,
        y + JACKET_Y,
        JACKET,
    );

    let text_x = x + JACKET_TEXT_X;
    let right = x + CELL_W - JACKET_TEXT_R;
    let room = right - text_x;

    head_line(kit, row, text_x, y + CARD_LINE_TOP);

    link(
        kit,
        CARD_TITLE_SIZE,
        row.title.as_str(),
        text_x,
        y + CARD_LINE_TITLE,
        room,
    );

    let score = sketch::thousands(row.score);
    sketch::text(
        kit,
        &mono(CARD_SCORE_SIZE, INK),
        score.as_str(),
        text_x,
        y + CARD_LINE_SCORE,
        INK,
    );

    judge_line(kit, board, row, text_x, right, y + CARD_LINE_BOTTOM);
}

fn put(
    kit: &CanvasKit<'_>,
    style: &TextStyle,
    ink: Color,
    value: &str,
    x: f32,
    baseline: f32,
) -> f32 {
    sketch::text(kit, style, value, x, baseline, ink);
    x + sketch::text_width(kit, style, value)
}

fn head_line(kit: &CanvasKit<'_>, row: &BoardRow, x: f32, baseline: f32) {
    let rank = format!("#{}", row.rank);
    let mut cursor = put(kit, &mono(RANK_SIZE, INK), INK, rank.as_str(), x, baseline) + 16.0;

    let diff = match row.has_constant && row.constant > 0.0 {
        true => format!("{} {:.1}", row.difficulty.as_str(), row.constant),
        false => row.difficulty.as_str().to_string(),
    };
    cursor = put(kit, &mono(DIFF_SIZE, INK), INK, diff.as_str(), cursor, baseline) + 14.0;

    if row.rating <= 0.0 {
        return;
    }
    cursor = put(kit, &mono(DIFF_SIZE, INK), INK, ">", cursor, baseline) + 14.0;
    let value = format!("{:.4}", row.rating);
    put(kit, &mono(RATE_SIZE, INK), INK, value.as_str(), cursor, baseline);
}

fn judge_line(
    kit: &CanvasKit<'_>,
    board: Option<BoardKind>,
    row: &BoardRow,
    x: f32,
    right: f32,
    baseline: f32,
) {
    let tag = over_word(board, row)
        .map(|label| (label, INK))
        .or_else(|| clear_tag(row));
    if let Some((label, ink)) = tag {
        sketch::text_right(kit, &serif(GRADE_SIZE, ink), label, right, baseline, ink);
    }
    if !row.has_judgement {
        return;
    }
    let style = mono(JUDGE_SIZE, INK);
    let mut cursor = x;
    for segment in judge_segments(row) {
        cursor = put(kit, &style, INK, segment.as_str(), cursor, baseline) + 12.0;
    }
}

fn clear_tag(row: &BoardRow) -> Option<(&'static str, Color)> {
    let label = match row.clear_type? {
        CLEAR_PURE_MEMORY => "PM",
        CLEAR_FULL_RECALL => "FR",
        CLEAR_EASY => "EC",
        CLEAR_HARD => "HC",
        CLEAR_TRACK_COMPLETE => "NC",
        CLEAR_TRACK_LOST => "TL",
        _ => return None,
    };
    let ink = match label {
        "PM" | "FR" => GREEN,
        _ => INK,
    };
    Some((label, ink))
}

fn judge_segments(row: &BoardRow) -> [String; 3] {
    let pure = (row.object_amount - row.far - row.lost).max(0);
    let head = match row.normal_perfect {
        value if value > 0 => format!("P{pure}(-{value})"),
        _ => format!("P{pure}"),
    };
    [head, format!("F{}", row.far), format!("L{}", row.lost)]
}

fn empty(kit: &CanvasKit<'_>, x: f32, y: f32) {
    sketch::text(
        kit,
        &mono(CARD_SCORE_SIZE, FAINT),
        "--",
        x + JACKET_TEXT_X,
        y + CARD_LINE_TITLE,
        FAINT,
    );
}
