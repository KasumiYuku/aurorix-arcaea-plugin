use aurorix_render::skia_safe::Rect;
use aurorix_render::{CanvasKit, Color};

use aurorix_render::kit::cover_source_rect;

use crate::cards::pages::b50::card;
use crate::cards::pages::b50::B50Input;
use crate::cards::sketch;
use crate::cards::theme;
use crate::domain::BoardKind;
use aurorix_render::skia_safe::{canvas::SrcRectConstraint, ClipOp, Paint, RRect};

use super::{
    area, body, clear_tag, display, edge_round, fill_round, glow, label, panel, tag_ink, BLUE,
    CARD_H, CARD_W, COLS, DIM, GAP, GRID_TOP, INK, M, MIST, MUTED, PITCH, RADIUS_SMALL, ROWS,
};

const ART: f32 = 92.0;

const ART_X: f32 = 18.0;

const ART_Y: f32 = 30.0;

const INFO_X: f32 = 128.0;

const LINE_LABEL: f32 = 40.0;

const LINE_TITLE: f32 = 84.0;

const LINE_SCORE: f32 = 134.0;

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
    panel(kit, cell, RADIUS_SMALL, false);
    let art = area(
        cell.left() + ART_X,
        cell.top() + ART_Y,
        ART,
        ART,
    );
    glow(
        kit,
        art,
        16.0,
        Color::new(BLUE.r, BLUE.g, BLUE.b, 0x52),
        11.0,
    );
    fill_round(kit, art, 16.0, INK);
    if let Some(key) = card::jacket_key(kit, row) {
        patch(kit, key.as_str(), art, 16.0);
    }
    edge_round(
        kit,
        art,
        16.0,
        Color::new(0xE0, 0xE8, 0xFF, 0xCC),
        Color::new(0xE0, 0xE8, 0xFF, 0x40),
        4.0,
    );
    let info = cell.left() + INFO_X;
    let right = cell.right() - 20.0;
    let head = format!("#{rank:02}");
    label(kit, head.as_str(), info, cell.top() + LINE_LABEL, DIM);
    let head_w = sketch::text_width(kit, &body(12.0, DIM), head.as_str()) + 44.0;
    let constant = match row.has_constant && row.constant > 0.0 {
        true => format!("{} {:.1}", row.difficulty.as_str(), row.constant),
        false => row.difficulty.as_str().to_string(),
    };
    label(
        kit,
        constant.as_str(),
        info + head_w,
        cell.top() + LINE_LABEL,
        theme::difficulty_color(row.difficulty),
    );
    sketch::text_right(
        kit,
        &body(12.0, tag_ink(row.clear_type)),
        card::over_word(board, row).unwrap_or_else(|| clear_tag(row.clear_type)),
        right,
        cell.top() + LINE_LABEL,
        tag_ink(row.clear_type),
    );
    let title_style = body(15.0, MUTED);
    let title = sketch::ellipsize(kit, &title_style, row.title.as_str(), right - info);
    sketch::text(
        kit,
        &title_style,
        title.as_str(),
        info,
        cell.top() + LINE_TITLE,
        MUTED,
    );
    let score = sketch::thousands(row.score);
    let score_style = display(19.0, MIST);
    let score = sketch::ellipsize(kit, &score_style, score.as_str(), right - info - 86.0);
    sketch::text(
        kit,
        &score_style,
        score.as_str(),
        info,
        cell.top() + LINE_SCORE,
        MIST,
    );
    let rating = match row.rating > 0.0 {
        true => format!("{:.3}", row.rating),
        false => String::from("--"),
    };
    sketch::text_right(
        kit,
        &body(13.0, MUTED),
        rating.as_str(),
        right,
        cell.top() + LINE_SCORE,
        MUTED,
    );
}

fn patch(kit: &CanvasKit<'_>, key: &str, rect: Rect, radius: f32) {
    let Ok(texture) = kit.asset(key) else {
        return;
    };
    let Some(image) = texture.image() else {
        return;
    };
    let source = cover_source_rect(image, rect);
    let canvas = kit.canvas();
    canvas.save();
    canvas.clip_rrect(RRect::new_rect_xy(rect, radius, radius), ClipOp::Intersect, true);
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
