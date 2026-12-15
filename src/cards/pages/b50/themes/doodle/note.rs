use aurorix_render::CanvasKit;

use crate::cards::pages::b50::card;
use crate::cards::pages::b50::B50Input;
use crate::cards::sketch;
use crate::cards::theme;

use crate::domain::BoardRow;

use super::deco;
use super::{body_style, clear_deep, clear_ink, clear_tag, display_style};
use super::{
    CARD_GAP_X, CARD_W, COLS, CREAM, DASH_W, INK, INK_SOFT, MARGIN, OLIVE, PAPER_EDGE, REST_GAP,
    REST_H, REST_ROWS, REST_Y, TOP_GAP, TOP_H, TOP_ROWS, TOP_Y, YELLOW,
};

pub(crate) fn paint_all(kit: &CanvasKit<'_>, input: &B50Input) {
    let rows = input.board_rows();
    for (index, row) in rows.iter().enumerate() {
        let Some((y, height)) = slot(index / COLS) else {
            break;
        };
        let x = MARGIN + (index % COLS) as f32 * (CARD_W + CARD_GAP_X);
        face(kit, input, row, index + 1, x, y, height);
    }
}

fn slot(line: usize) -> Option<(f32, f32)> {
    if line < TOP_ROWS {
        return Some((TOP_Y + line as f32 * (TOP_H + TOP_GAP), TOP_H));
    }
    let rest = line - TOP_ROWS;
    if rest >= REST_ROWS {
        return None;
    }
    Some((REST_Y + rest as f32 * (REST_H + REST_GAP), REST_H))
}

fn face(
    kit: &CanvasKit<'_>,
    input: &B50Input,
    row: &BoardRow,
    rank: usize,
    x: f32,
    y: f32,
    height: f32,
) {
    let skin = input.theme.b50();
    kit.fill_rect(deco::area(x + 7.0, y + 8.0, CARD_W, height), YELLOW);
    kit.fill_rect(deco::area(x, y, CARD_W, height), CREAM);
    deco::dashed_rect(kit, deco::area(x, y, CARD_W, height), DASH_W, INK);

    let left = x + 16.0;
    let art = 148.0;
    let art_x = x + CARD_W - 16.0 - art;
    let art_y = y + 28.0;
    let art_edge = art_x - 14.0;

    meta_line(kit, row, rank, left, y + 46.0, art_edge - left);

    let title_style = display_style(31.0, INK);
    let title = sketch::ellipsize(kit, &title_style, &row.title, art_x - 18.0 - left);
    sketch::text(kit, &title_style, &title, left, y + 96.0, INK);

    sketch::text(
        kit,
        &display_style(42.0, INK),
        &sketch::thousands(row.score),
        left,
        y + 150.0,
        INK,
    );

    let tag = card::over_word(input.board, row).unwrap_or_else(|| clear_tag(row.clear_type));
    let chip_width = sketch::text_width(kit, &display_style(20.0, INK), tag) + 30.0;
    judge_row(kit, row, left, y + 186.0, art_edge - chip_width - 16.0);
    clear_chip(
        kit,
        skin,
        tag,
        row.clear_type,
        art_edge - chip_width,
        y + 186.0,
        chip_width,
    );

    let frame = deco::area(art_x, art_y, art, art);
    match card::jacket_key(kit, row) {
        Some(key) => sketch::paste_cover_round(kit, &key, frame, 4.0, PAPER_EDGE),
        None => sketch::fill_round(kit, frame, 4.0, PAPER_EDGE),
    }
    deco::dashed_rect(kit, frame, 2.5, INK);
}

fn meta_line(kit: &CanvasKit<'_>, row: &BoardRow, rank: usize, x: f32, baseline: f32, avail: f32) {
    let rank_text = format!("#{rank}");
    let level_text = row.difficulty.as_str().to_string();
    let constant = match row.has_constant && row.constant > 0.0 {
        true => format!("{:.1}", row.constant),
        false => String::new(),
    };
    let rating = match row.rating > 0.0 {
        true => format!("{:.5}", row.rating),
        false => String::from("—"),
    };
    let arrow = 22.0_f32;
    let mut size = 23.0_f32;
    let mut width = measure(kit, &rank_text, &level_text, &constant, &rating, size, arrow);
    while width > avail && size > 15.0 {
        size -= 1.0;
        width = measure(kit, &rank_text, &level_text, &constant, &rating, size, arrow);
    }
    let mut cursor = x;
    cursor += sketch::text(kit, &body_style(size, INK_SOFT), &rank_text, cursor, baseline, INK_SOFT);
    cursor += 12.0;
    let level_ink = theme::difficulty_color(row.difficulty);
    cursor += sketch::text(kit, &display_style(size, level_ink), &level_text, cursor, baseline, level_ink);
    if !constant.is_empty() {
        cursor += 8.0;
        cursor += sketch::text(kit, &body_style(size, INK), &constant, cursor, baseline, INK);
    }
    cursor += 12.0;
    deco::arrow(kit, cursor, baseline - 8.0, arrow * 0.36, INK_SOFT);
    cursor += arrow;
    sketch::text(kit, &body_style(size, OLIVE), &rating, cursor, baseline, OLIVE);
}

fn measure(
    kit: &CanvasKit<'_>,
    rank: &str,
    level: &str,
    constant: &str,
    rating: &str,
    size: f32,
    arrow: f32,
) -> f32 {
    let body = body_style(size, INK);
    let level_style = display_style(size, INK);
    let mut width = sketch::text_width(kit, &body, rank) + 12.0;
    width += sketch::text_width(kit, &level_style, level);
    if !constant.is_empty() {
        width += 8.0 + sketch::text_width(kit, &body, constant);
    }
    width += 12.0 + arrow + sketch::text_width(kit, &body, rating);
    width
}

fn judge_row(
    kit: &CanvasKit<'_>,
    row: &BoardRow,
    x: f32,
    baseline: f32,
    limit: f32,
) {
    let segs = judge_segments(row);
    let mut size = 21.0_f32;
    let mut width = judge_width(kit, &segs, size);
    while x + width > limit && size > 14.0 {
        size -= 1.0;
        width = judge_width(kit, &segs, size);
    }
    let face = body_style(size, INK);
    let label = body_style(size, INK_SOFT);
    let mut cursor = x;
    for (index, (tag, value)) in segs.iter().enumerate() {
        if index > 0 {
            cursor += 12.0;
        }
        cursor += sketch::text(kit, &label, tag, cursor, baseline, INK_SOFT) + 4.0;
        cursor += sketch::text(kit, &face, value, cursor, baseline, INK);
    }
}

fn judge_width(kit: &CanvasKit<'_>, segs: &[(String, String)], size: f32) -> f32 {
    let face = body_style(size, INK);
    let mut width = 0.0;
    for (index, (tag, value)) in segs.iter().enumerate() {
        if index > 0 {
            width += 12.0;
        }
        width += sketch::text_width(kit, &face, tag) + 4.0;
        width += sketch::text_width(kit, &face, value);
    }
    width
}

fn judge_segments(row: &BoardRow) -> [(String, String); 3] {
    let pure = (row.object_amount - row.far - row.lost).max(0);
    let pure_text = match row.has_judgement {
        false => String::from("—"),
        true => match row.normal_perfect > 0 {
            true => format!("{}(-{})", sketch::thousands(pure), row.normal_perfect),
            false => sketch::thousands(pure),
        },
    };
    let far = match row.has_judgement {
        true => sketch::thousands(row.far),
        false => String::from("—"),
    };
    let lost = match row.has_judgement {
        true => sketch::thousands(row.lost),
        false => String::from("—"),
    };
    [
        (String::from("P"), pure_text),
        (String::from("F"), far),
        (String::from("L"), lost),
    ]
}

fn clear_chip(
    kit: &CanvasKit<'_>,
    skin: &crate::cards::theme::B50Theme,
    tag: &str,
    clear: Option<i32>,
    x: f32,
    baseline: f32,
    width: f32,
) {
    let tint = clear_ink(skin, clear);
    let deep = clear_deep(skin, clear);
    let style = display_style(20.0, deep);
    let box_ = deco::area(x, baseline - 24.0, width, 32.0);
    kit.fill_rect(box_, CREAM);
    deco::dashed_rect(kit, box_, 2.5, tint);
    sketch::text_center(kit, &style, tag, box_.center_x(), baseline, deep);
}
