use aurorix_render::skia_safe::Rect;
use aurorix_render::CanvasKit;

use crate::cards::pages::b50::card;
use crate::cards::pages::b50::B50Input;
use crate::cards::sketch;
use crate::cards::theme;
use crate::domain::{BoardKind, BoardRow};

use super::{
    area, clear_tag, frame, mono, patch, tag_ink, text, CARD, CARD_GAP, CARD_H, CARD_W, COLS, CYAN,
    DIM, LINE, M, MID, PANEL, PITCH, RED, ROWS, ROWS_TOP, WHITE,
};

const ART: f32 = 112.0;

const BAR: f32 = 4.0;

const PAD: f32 = 16.0;

const HPAD: f32 = 18.0;

const LINE_META: f32 = 32.0;

const LINE_TITLE: f32 = 64.0;

const LINE_SCORE: f32 = 102.0;

const LINE_JUDGE: f32 = 128.0;

pub(crate) fn paint(kit: &CanvasKit<'_>, input: &B50Input) {
    let rows = input.board_rows();
    for (index, row) in rows.iter().take(COLS * ROWS).enumerate() {
        let column = index % COLS;
        let line = index / COLS;
        let cell = area(
            M + column as f32 * (CARD_W + CARD_GAP),
            ROWS_TOP + line as f32 * PITCH,
            CARD_W,
            CARD_H,
        );
        entry(kit, input.board, row, index + 1, cell);
    }
}

fn entry(kit: &CanvasKit<'_>, board: Option<BoardKind>, row: &BoardRow, rank: usize, cell: Rect) {
    kit.fill_rect(cell, CARD);
    frame(kit, cell, LINE);
    let level_ink = theme::difficulty_color(row.difficulty);
    kit.fill_rect(area(cell.left(), cell.top(), BAR, cell.height()), level_ink);
    let left = cell.left() + BAR + HPAD;
    let right = cell.right() - PAD;
    let thumb = area(left, cell.top() + PAD, ART, ART);
    match card::jacket_key(kit, row) {
        Some(key) => patch(kit, &key, thumb),
        None => {
            kit.fill_rect(thumb, PANEL);
        }
    }
    frame(kit, thumb, LINE);
    kit.fill_rect(
        area(thumb.left() - 3.0, thumb.top() + 10.0, 2.0, ART - 20.0),
        RED,
    );
    kit.fill_rect(
        area(thumb.right() + 1.0, thumb.top() + 10.0, 2.0, ART - 20.0),
        CYAN,
    );
    let info = thumb.right() + 16.0;
    let index_style = mono(15.0, DIM);
    let index = format!("#{rank:02}");
    sketch::text(
        kit,
        &index_style,
        index.as_str(),
        info,
        cell.top() + LINE_META,
        DIM,
    );
    let index_w = sketch::text_width(kit, &index_style, index.as_str()) + 12.0;
    let constant_ink = level_ink;
    let constant = match row.has_constant && row.constant > 0.0 {
        true => format!("{} {:.1}", row.difficulty.as_str(), row.constant),
        false => row.difficulty.as_str().to_string(),
    };
    let constant_style = mono(15.0, constant_ink);
    sketch::text(
        kit,
        &constant_style,
        constant.as_str(),
        info + index_w,
        cell.top() + LINE_META,
        constant_ink,
    );
    let rating_x = info + index_w + sketch::text_width(kit, &constant_style, constant.as_str());
    let rating = match row.rating > 0.0 {
        true => format!(" > {:.4}", row.rating),
        false => String::from(" > --"),
    };
    sketch::text(
        kit,
        &mono(15.0, MID),
        rating.as_str(),
        rating_x,
        cell.top() + LINE_META,
        MID,
    );
    let title_style = mono(19.0, WHITE);
    let upper = row.title.to_uppercase();
    let title = sketch::ellipsize(kit, &title_style, &upper, right - info);
    sketch::text(
        kit,
        &title_style,
        title.as_str(),
        info,
        cell.top() + LINE_TITLE,
        WHITE,
    );
    let score = sketch::thousands(row.score);
    sketch::text(
        kit,
        &mono(30.0, WHITE),
        score.as_str(),
        info,
        cell.top() + LINE_SCORE,
        WHITE,
    );
    let judge_style = text(13.0, MID);
    let judge = sketch::ellipsize(kit, &judge_style, &judge_text(row), right - info - 70.0);
    sketch::text(
        kit,
        &judge_style,
        judge.as_str(),
        info,
        cell.top() + LINE_JUDGE,
        MID,
    );
    let tag = card::over_word(board, row).unwrap_or_else(|| clear_tag(row.clear_type));
    sketch::text_right(
        kit,
        &mono(13.0, tag_ink(row.clear_type)),
        tag,
        right,
        cell.top() + LINE_JUDGE,
        tag_ink(row.clear_type),
    );
}

fn judge_text(row: &BoardRow) -> String {
    if !row.has_judgement {
        return String::from("P-- F-- L--");
    }
    let pure = (row.object_amount - row.far - row.lost).max(0);
    let head = match row.normal_perfect > 0 {
        true => format!("P{}(-{})", sketch::thousands(pure), row.normal_perfect),
        false => format!("P{}", sketch::thousands(pure)),
    };
    format!(
        "{} F{} L{}",
        head,
        sketch::thousands(row.far),
        sketch::thousands(row.lost)
    )
}
