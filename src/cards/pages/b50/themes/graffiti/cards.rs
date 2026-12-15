use aurorix_render::kit::cover_source_rect;
use aurorix_render::skia_safe::{canvas::SrcRectConstraint, ClipOp, Paint, Point, Rect};
use aurorix_render::CanvasKit;

use crate::cards::pages::b50::card;
use crate::cards::pages::b50::B50Input;
use crate::cards::sketch;
use crate::cards::theme;
use crate::domain::BoardKind;

use super::{
    area, card_tilt, clear_ink, display, frame, tag, turned, CARD_H, CARD_W, COLS, EDGE, GAP,
    GRID_TOP, INK, M, PANEL, PITCH, ROWS, TEXT,
};

const ART: f32 = 92.0;

const ART_X: f32 = 26.0;

const ART_Y: f32 = 29.0;

const INFO_X: f32 = 130.0;

const PAD_RIGHT: f32 = 18.0;

const LINE_HEAD: f32 = 48.0;

const LINE_TITLE: f32 = 92.0;

const LINE_SCORE: f32 = 130.0;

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
        let pivot = Point::new(cell.center_x(), cell.center_y());
        turned(kit, card_tilt(index), pivot, || {
            entry(kit, input.board, row, index + 1, cell);
        });
    }
}

fn entry(
    kit: &CanvasKit<'_>,
    board: Option<BoardKind>,
    row: &crate::domain::BoardRow,
    rank: usize,
    cell: Rect,
) {
    let ink = clear_ink(row.clear_type, row.score);
    tag(kit, cell, ink, ink, PANEL);
    super::drip(kit, cell.right() - 56.0, cell.top() - 4.0, 11.0, 34.0, ink, 0xE0);
    super::drip(kit, cell.right() - 32.0, cell.top() - 4.0, 8.0, 20.0, ink, 0xA8);
    let art = area(cell.left() + ART_X, cell.top() + ART_Y, ART, ART);
    kit.fill_rect(art, INK);
    if let Some(key) = card::jacket_key(kit, row) {
        patch(kit, key.as_str(), art);
    }
    frame(kit, art, ink, EDGE * 0.7);
    let info = cell.left() + INFO_X;
    let right = cell.right() - PAD_RIGHT;
    let stamp = format!("#{rank:02}");
    let stamp_style = display(26.0, TEXT);
    sketch::text(kit, &stamp_style, stamp.as_str(), info, cell.top() + LINE_HEAD, TEXT);
    let stamp_w = sketch::text_width(kit, &stamp_style, stamp.as_str());
    let level = match row.has_constant && row.constant > 0.0 {
        true => format!("{} {:.1}", row.difficulty.as_str(), row.constant),
        false => row.difficulty.as_str().to_string(),
    };
    let level_ink = theme::difficulty_color(row.difficulty);
    sketch::text(
        kit,
        &display(18.0, level_ink),
        level.to_uppercase().as_str(),
        info + stamp_w + 18.0,
        cell.top() + LINE_HEAD,
        level_ink,
    );
    let word = card::over_word(board, row);
    let word_style = super::body(18.0, TEXT);
    let word_w = word.map_or(0.0, |text| sketch::text_width(kit, &word_style, text) + 14.0);
    let title_style = super::body(19.0, TEXT);
    let title = sketch::ellipsize(kit, &title_style, row.title.as_str(), right - info - word_w);
    let anchor = Point::new(info, cell.top() + LINE_TITLE);
    super::skewed(kit, -1.6, anchor, || {
        sketch::text(
            kit,
            &title_style,
            title.as_str(),
            info,
            cell.top() + LINE_TITLE,
            TEXT,
        );
        if let Some(word) = word {
            sketch::text_right(kit, &word_style, word, right, cell.top() + LINE_TITLE, TEXT);
        }
    });
    let score_style = display(15.0, TEXT);
    let score = sketch::thousands(row.score);
    let score = sketch::ellipsize(kit, &score_style, score.as_str(), right - info - 92.0);
    sketch::text(
        kit,
        &score_style,
        score.as_str(),
        info,
        cell.top() + LINE_SCORE,
        TEXT,
    );
    let rating = match row.rating > 0.0 {
        true => format!("{:.3}", row.rating),
        false => String::from("--"),
    };
    sketch::text_right(
        kit,
        &display(15.0, super::YELLOW),
        rating.as_str(),
        right,
        cell.top() + LINE_SCORE,
        super::YELLOW,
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
