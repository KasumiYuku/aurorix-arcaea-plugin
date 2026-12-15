use aurorix_render::kit::cover_source_rect;
use aurorix_render::skia_safe::{canvas::SrcRectConstraint, ClipOp, Paint, Rect};
use aurorix_render::CanvasKit;

use crate::cards::pages::b50::card;
use crate::cards::pages::b50::B50Input;
use crate::cards::sketch;
use crate::cards::theme;
use crate::domain::BoardKind;

use super::{
    area, body, display, frame, sheet, CARD_H, CARD_W, COLS, GAP, GRID_TOP, INK, M, PAPER,
    PITCH, RED, ROWS, RULE,
};

const ART: f32 = 88.0;

const ART_X: f32 = 20.0;

const ART_Y: f32 = 45.0;

const INFO_X: f32 = 128.0;

const PAD_RIGHT: f32 = 22.0;

const LINE_HEAD: f32 = 68.0;

const LINE_TITLE: f32 = 118.0;

const LINE_SCORE: f32 = 172.0;

pub(crate) fn paint(kit: &CanvasKit<'_>, input: &B50Input) {
    let rows = input.board_rows();
    for (index, row) in rows.iter().take(COLS * ROWS).enumerate() {
        let column = index % COLS;
        let line = index / COLS;
        let cell = area(
            M + column as f32 * (CARD_W + GAP),
            GRID_TOP + line as f32 * PITCH,
            CARD_W,
            CARD_H,
        );
        entry(kit, input.board, row, index + 1, cell);
    }
}

fn entry(
    kit: &CanvasKit<'_>,
    board: Option<BoardKind>,
    row: &crate::domain::BoardRow,
    rank: usize,
    cell: Rect,
) {
    sheet(kit, cell, PAPER);
    let art = area(cell.left() + ART_X, cell.top() + ART_Y, ART, ART);
    kit.fill_rect(art, INK);
    if let Some(key) = card::jacket_key(kit, row) {
        patch(kit, key.as_str(), art);
    }
    frame(kit, art, INK, RULE);
    let info = cell.left() + INFO_X;
    let right = cell.right() - PAD_RIGHT;
    let stamp = format!("#{rank:02}");
    let stamp_style = display(28.0, INK);
    sketch::text(kit, &stamp_style, stamp.as_str(), info, cell.top() + LINE_HEAD, INK);
    let stamp_w = sketch::text_width(kit, &stamp_style, stamp.as_str());
    let level = match row.has_constant && row.constant > 0.0 {
        true => format!("{} {:.1}", row.difficulty.as_str(), row.constant),
        false => row.difficulty.as_str().to_string(),
    };
    sketch::text(
        kit,
        &display(20.0, theme::difficulty_color(row.difficulty)),
        level.to_uppercase().as_str(),
        info + stamp_w + 24.0,
        cell.top() + LINE_HEAD,
        theme::difficulty_color(row.difficulty),
    );
    let word = card::over_word(board, row);
    let word_style = body(18.0, INK);
    let word_w = word.map_or(0.0, |text| sketch::text_width(kit, &word_style, text) + 14.0);
    let title_style = body(21.0, INK);
    let title = sketch::ellipsize(kit, &title_style, row.title.as_str(), right - info - word_w);
    sketch::text(
        kit,
        &title_style,
        title.as_str(),
        info,
        cell.top() + LINE_TITLE,
        INK,
    );
    if let Some(word) = word {
        sketch::text_right(kit, &word_style, word, right, cell.top() + LINE_TITLE, INK);
    }
    let score = sketch::thousands(row.score);
    let score_style = display(16.0, INK);
    let score = sketch::ellipsize(kit, &score_style, score.as_str(), right - info - 112.0);
    sketch::text(
        kit,
        &score_style,
        score.as_str(),
        info,
        cell.top() + LINE_SCORE,
        INK,
    );
    let rating = match row.rating > 0.0 {
        true => format!("{:.3}", row.rating),
        false => String::from("--"),
    };
    sketch::text_right(
        kit,
        &display(16.0, RED),
        rating.as_str(),
        right,
        cell.top() + LINE_SCORE,
        RED,
    );
}

fn patch(kit: &CanvasKit<'_>, key: &str, rect: Rect) {
    let Ok(texture) = kit.asset(key) else {
        return;
    };
    let Some(image) = texture.image() else {
        return;
    };
    let source = cover_source_rect(image, rect);
    let canvas = kit.canvas();
    canvas.save();
    canvas.clip_rect(rect, ClipOp::Intersect, true);
    canvas.draw_image_rect_with_sampling_options(
        image,
        Some((&source, SrcRectConstraint::Fast)),
        rect,
        aurorix_render::skia_safe::SamplingOptions::from(
            aurorix_render::skia_safe::FilterMode::Linear,
        ),
        &Paint::default(),
    );
    canvas.restore();
}
