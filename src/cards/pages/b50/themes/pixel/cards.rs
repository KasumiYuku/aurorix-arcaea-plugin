use aurorix_render::skia_safe::Rect;
use aurorix_render::CanvasKit;

use crate::cards::pages::b50::card;
use crate::cards::pages::b50::B50Input;
use crate::cards::sketch;
use crate::cards::theme;
use crate::domain::{BoardKind, BoardRow};

use super::{
    area, badge, bevel, clear_tag, mono, patch, slot, tag_ink, CARD, CARD_GAP, CARD_H, CARD_W, COLS,
    FAINT, INK, INK_WHITE, M, MUTED, PITCH, ROWS, ROWS_TOP, TEXT, U, shade,
};

const THUMB: f32 = 100.0;

const THUMB_X: f32 = 10.0;

const THUMB_Y: f32 = 19.0;

const INFO_X: f32 = 124.0;

const INFO_RIGHT: f32 = 14.0;

const LINE_META: f32 = 34.0;

const LINE_TITLE: f32 = 58.0;

const LINE_SCORE: f32 = 92.0;

const LINE_JUDGE: f32 = 114.0;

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
    bevel(kit, cell, CARD);
    let level_ink = card::chip_colors(row.difficulty).1;
    let label_ink = theme::difficulty_color(row.difficulty);
    kit.fill_rect(
        area(
            cell.left() + INK,
            cell.top() + INK,
            U,
            cell.height() - INK * 2.0,
        ),
        level_ink,
    );
    let thumb = area(
        cell.left() + THUMB_X,
        cell.top() + THUMB_Y,
        THUMB,
        THUMB,
    );
    slot(kit, thumb);
    let inner = area(
        thumb.left() + 6.0,
        thumb.top() + 6.0,
        thumb.width() - 12.0,
        thumb.height() - 12.0,
    );
    if let Some(key) = card::jacket_key(kit, row) {
        patch(kit, key.as_str(), inner);
    }
    let info = cell.left() + INFO_X;
    let right = cell.right() - INFO_RIGHT;
    let meta_style = mono(18.0, FAINT);
    let index = format!("#{rank:02}");
    sketch::text(kit, &meta_style, index.as_str(), info, cell.top() + LINE_META, FAINT);
    let mut cursor = info + sketch::text_width(kit, &meta_style, index.as_str()) + 12.0;
    let constant = match row.has_constant && row.constant > 0.0 {
        true => format!("{} {:.1}", row.difficulty.as_str(), row.constant),
        false => row.difficulty.as_str().to_string(),
    };
    let constant_style = mono(18.0, label_ink);
    sketch::text(
        kit,
        &constant_style,
        constant.as_str(),
        cursor,
        cell.top() + LINE_META,
        label_ink,
    );
    cursor += sketch::text_width(kit, &constant_style, constant.as_str()) + 12.0;
    let rating = match row.rating > 0.0 {
        true => format!("> {:.4}", row.rating),
        false => String::from("> --"),
    };
    sketch::text(
        kit,
        &mono(20.0, MUTED),
        rating.as_str(),
        cursor,
        cell.top() + LINE_META,
        MUTED,
    );
    let title_style = mono(24.0, TEXT);
    let title = sketch::ellipsize(kit, &title_style, row.title.as_str(), right - info);
    sketch::text(
        kit,
        &title_style,
        title.as_str(),
        info,
        cell.top() + LINE_TITLE,
        TEXT,
    );
    let score = sketch::thousands(row.score);
    sketch::text(
        kit,
        &mono(32.0, TEXT),
        score.as_str(),
        info,
        cell.top() + LINE_SCORE,
        TEXT,
    );
    let judge_style = mono(18.0, MUTED);
    let judge = sketch::ellipsize(kit, &judge_style, judge_text(row).as_str(), right - info - 96.0);
    sketch::text(
        kit,
        &judge_style,
        judge.as_str(),
        info,
        cell.top() + LINE_JUDGE,
        MUTED,
    );
    let ink = tag_ink(row.clear_type);
    let tag = card::over_word(board, row).unwrap_or_else(|| clear_tag(row.clear_type));
    let tag_style = mono(18.0, INK_WHITE);
    let tag_width = sketch::text_width(kit, &tag_style, tag) + 16.0;
    badge(
        kit,
        &tag_style,
        tag,
        right - tag_width,
        cell.top() + LINE_JUDGE,
        shade(ink),
        INK_WHITE,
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
