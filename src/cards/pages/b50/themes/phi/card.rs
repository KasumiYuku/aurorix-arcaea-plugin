use std::sync::OnceLock;

use aurorix_render::skia_safe::{canvas::SrcRectConstraint, Image, Paint, Rect};
use aurorix_render::{CanvasKit, GradientStop};

use crate::cards::core::bake;
use crate::cards::memo::Memo;
use crate::cards::pages::b50::{card, B50Input};
use crate::cards::{sketch, theme};
use crate::domain::{BoardKind, BoardRow, CLEAR_FULL_RECALL, CLEAR_PURE_MEMORY};
use crate::model::Grade;

use super::{
    area, band, body, card_rect, clip_shape, display, fill_shape, focus_source, glow,
    gradient_fill, image_fill, shadow, shape, stroke_shape, width_of, with_alpha, Glow, Side,
    CARD_BAND_MIX, CARD_EDGE_W, CARD_FOCUS_Y, CARD_GRADE_H, CARD_GRADE_MID, CARD_GRADE_SLOT,
    CARD_GRADE_MARGIN, CARD_H, CARD_PAD, CARD_RANK_BASELINE, CARD_RANK_SIZE,
    CARD_RIGHT_PAD, CARD_SEP,
    CARD_SHADOW_OFFSET, CARD_SUB_DROP, CARD_TITLE_DROP, CARD_TITLE_GAP, CARD_TOP_SCRIM_H, COLS,
    COVER_FALLBACK, GLOW_CORE, GLOW_FULL_INK, GLOW_NONE, GLOW_REACH, GLOW_THEORY_INK,
    GRADE_SHADOW_BLUR, GRADE_SHADOW_DY, GRADE_SHADOW_INK,
    LABEL_INK, ROWS, SCORE_INK, SHADE_INK, SIZE_SCORE, SIZE_SUB, SIZE_TITLE,
    SLOT_FILL, TEXT_SHADOW_INK, TITLE_INK, TOP_SCRIM_CLEAR, TOP_SCRIM_INK, BAND_BOTTOM_INK,
    EDGE_INK_BASE,
};

const JUDGE_GAP: f32 = 12.0;

static COVER_MEMO: OnceLock<Memo<Image>> = OnceLock::new();

static DECO_MEMO: OnceLock<Memo<Image>> = OnceLock::new();

static TOP_MEMO: OnceLock<Memo<Image>> = OnceLock::new();

static GRADE_MEMO: OnceLock<Memo<Image>> = OnceLock::new();

pub(crate) fn paint(kit: &CanvasKit<'_>, input: &B50Input) {
    let rows = input.board_rows();
    for (index, row) in rows.iter().take(COLS * ROWS).enumerate() {
        entry(kit, input.board, row, index + 1, card_rect(index));
    }
    for index in rows.len()..COLS * ROWS {
        slot(kit, card_rect(index));
    }
}

fn entry(kit: &CanvasKit<'_>, board: Option<BoardKind>, row: &BoardRow, rank: usize, cell: Rect) {
    let hue = theme::difficulty_color(row.difficulty);
    let stroke = glow_of(row);
    deco(kit, cell, stroke);
    let pasted = match card::jacket_key(kit, row) {
        Some(key) => cover(kit, key.as_str(), cell),
        None => false,
    };
    if !pasted {
        fill_shape(kit, shape(cell, 0.0), COVER_FALLBACK);
    }
    top(kit, cell, hue);
    let label = format!("#{rank}");
    shadow_line(
        kit,
        &display(CARD_RANK_SIZE, SCORE_INK),
        label.as_str(),
        cell.left() + CARD_PAD,
        cell.top() + CARD_RANK_BASELINE,
        Side::Left,
    );
    grade_sprite(kit, cell, grade_asset(row).as_str());
    if let Some(word) = card::over_word(board, row) {
        shadow_line(
            kit,
            &body(SIZE_SUB, SCORE_INK),
            word,
            cell.right() - CARD_RIGHT_PAD - CARD_GRADE_SLOT - CARD_GRADE_MARGIN - 12.0,
            cell.top() + CARD_GRADE_MID + SIZE_SUB * 0.35,
            Side::Right,
        );
    }
    let score = row.score.to_string();
    let score_style = display(SIZE_SCORE, SCORE_INK);
    let score_width = width_of(kit, &score_style, score.as_str());
    let baseline = cell.top() + CARD_H - CARD_TITLE_DROP;
    let title_x = cell.left() + CARD_PAD;
    let score_right = cell.right() - CARD_RIGHT_PAD;
    let title_max = (score_right - score_width - CARD_TITLE_GAP - title_x).max(0.0);
    let title_style = display(SIZE_TITLE, TITLE_INK);
    let title = sketch::ellipsize(kit, &title_style, row.title.as_str(), title_max);
    sketch::text(
        kit,
        &title_style,
        title.as_str(),
        title_x,
        baseline,
        TITLE_INK,
    );
    sketch::text_right(
        kit,
        &score_style,
        score.as_str(),
        score_right,
        baseline,
        SCORE_INK,
    );
    let sub_baseline = cell.top() + CARD_H - CARD_SUB_DROP;
    let sub_style = body(SIZE_SUB, LABEL_INK);
    let sub = match row.has_constant && row.constant > 0.0 {
        true => format!("{} {:.1}{}", row.difficulty.as_str(), row.constant, CARD_SEP),
        false => format!("{}{}", row.difficulty.as_str(), CARD_SEP),
    };
    sketch::text(kit, &sub_style, sub.as_str(), title_x, sub_baseline, LABEL_INK);
    let shift = match row.rating > 0.0 {
        true => {
            let width = width_of(kit, &sub_style, sub.as_str()).round();
            sketch::text(
                kit,
                &body(SIZE_SUB, SCORE_INK),
                format!("{:.3}", row.rating).as_str(),
                title_x + width,
                sub_baseline,
                SCORE_INK,
            );
            width
                + width_of(
                    kit,
                    &body(SIZE_SUB, SCORE_INK),
                    format!("{:.3}", row.rating).as_str(),
                )
        }
        false => width_of(kit, &sub_style, sub.as_str()),
    };
    judge_line(kit, cell, row, sub_baseline, title_x + shift);
}

fn paint_deco(kit: &CanvasKit<'_>, cell: Rect, stroke: Glow) {
    shadow(kit, cell);
    glow(kit, cell, stroke);
}

fn deco(kit: &CanvasKit<'_>, cell: Rect, stroke: Glow) {
    let margin = super::glow_margin(stroke.reach, stroke.core);
    let width = cell.width() + margin * 2.0;
    let height = cell.height() + margin * 2.0;
    let tag = format!(
        "phi-deco|{:02x}{:02x}{:02x}{:02x}|{:.2}|{:.2}",
        stroke.ink.r, stroke.ink.g, stroke.ink.b, stroke.ink.a, stroke.reach, stroke.core
    );
    let tile = bake::sheet(
        kit,
        &DECO_MEMO,
        tag.as_str(),
        width,
        height,
        |inner| {
            paint_deco(
                inner,
                area(margin, margin, cell.width(), cell.height()),
                stroke,
            );
        },
    );
    let dest = area(cell.left() - margin, cell.top() - margin, width, height);
    match tile {
        Some(image) => {
            bake::paste(kit, &image, dest);
        }
        None => paint_deco(kit, cell, stroke),
    }
}

fn paint_top(kit: &CanvasKit<'_>, cell: Rect, hue: aurorix_render::Color) {
    let figure = shape(cell, 0.0);
    fill_shape(kit, figure, SHADE_INK);
    let scrim = Rect::from_ltrb(
        cell.left(),
        cell.top(),
        cell.right(),
        cell.top() + cell.height() * CARD_TOP_SCRIM_H,
    );
    clip_shape(kit, figure, || {
        gradient_fill(
            kit,
            scrim,
            vec![
                GradientStop::new(0.0, TOP_SCRIM_INK),
                GradientStop::new(1.0, TOP_SCRIM_CLEAR),
            ],
        );
    });
    band(kit, cell, figure, band_ink(hue));
    stroke_shape(
        kit,
        shape(cell, CARD_EDGE_W / 2.0),
        CARD_EDGE_W,
        with_alpha(hue, 0xFF),
    );
}

fn top(kit: &CanvasKit<'_>, cell: Rect, hue: aurorix_render::Color) {
    let tag = format!(
        "phi-top|{:02x}{:02x}{:02x}{:02x}",
        hue.r, hue.g, hue.b, hue.a
    );
    let tile = bake::sheet(
        kit,
        &TOP_MEMO,
        tag.as_str(),
        cell.width(),
        cell.height(),
        |inner| {
            paint_top(inner, area(0.0, 0.0, cell.width(), cell.height()), hue);
        },
    );
    match tile {
        Some(image) => {
            bake::paste(kit, &image, cell);
        }
        None => paint_top(kit, cell, hue),
    }
}

fn judge_line(kit: &CanvasKit<'_>, cell: Rect, row: &BoardRow, baseline: f32, left_edge: f32) {
    if !row.has_judgement {
        return;
    }
    let pure = (row.object_amount - row.far - row.lost).max(0);
    let head = match row.normal_perfect > 0 {
        true => format!("{pure}(-{})", row.normal_perfect),
        false => pure.to_string(),
    };
    let segments = [
        (String::from("P"), head),
        (String::from("F"), row.far.to_string()),
        (String::from("L"), row.lost.to_string()),
    ];
    let right = cell.right() - CARD_RIGHT_PAD;
    for size in [SIZE_SUB, SIZE_SUB - 1.5, SIZE_SUB - 3.0] {
        let label_style = body(size, LABEL_INK);
        let value_style = body(size, SCORE_INK);
        let mut width = 0.0;
        for (index, (label, value)) in segments.iter().enumerate() {
            if index > 0 {
                width += JUDGE_GAP;
            }
            width += width_of(kit, &label_style, label.as_str());
            width += width_of(kit, &value_style, value.as_str());
        }
        if right - width < left_edge + JUDGE_GAP {
            continue;
        }
        let mut x = right - width;
        for (index, (label, value)) in segments.iter().enumerate() {
            if index > 0 {
                x += JUDGE_GAP;
            }
            sketch::text(kit, &label_style, label.as_str(), x, baseline, LABEL_INK);
            x += width_of(kit, &label_style, label.as_str());
            sketch::text(kit, &value_style, value.as_str(), x, baseline, SCORE_INK);
            x += width_of(kit, &value_style, value.as_str());
        }
        return;
    }
}

fn slot(kit: &CanvasKit<'_>, cell: Rect) {
    shadow(kit, cell);
    fill_shape(kit, shape(cell, 0.0), SLOT_FILL);
    stroke_shape(kit, shape(cell, CARD_EDGE_W / 2.0), CARD_EDGE_W, EDGE_INK_BASE);
}

fn band_ink(hue: aurorix_render::Color) -> aurorix_render::Color {
    let mix = CARD_BAND_MIX;
    let blend = |base: u8, accent: u8| -> u8 {
        (f64::from(base) * f64::from(1.0 - mix) + f64::from(accent) * f64::from(mix) + 0.5) as u8
    };
    aurorix_render::Color::new(
        blend(BAND_BOTTOM_INK.r, hue.r),
        blend(BAND_BOTTOM_INK.g, hue.g),
        blend(BAND_BOTTOM_INK.b, hue.b),
        BAND_BOTTOM_INK.a,
    )
}

const CLEAR_PURE_MEMORY_ALT: i32 = 6;

#[derive(Clone, Copy)]
enum Tint {
    Plain,
    Full,
    Theory,
}

impl Tint {
    fn of(row: &BoardRow) -> Self {
        if theory(row) {
            return Self::Theory;
        }
        match full(row) {
            true => Self::Full,
            false => Self::Plain,
        }
    }

    fn tag(self) -> &'static str {
        match self {
            Self::Plain => "plain",
            Self::Full => "fc",
            Self::Theory => "pm",
        }
    }

    fn stroke(self) -> Glow {
        match self {
            Self::Theory => Glow {
                ink: GLOW_THEORY_INK,
                reach: GLOW_REACH,
                core: GLOW_CORE,
            },
            Self::Full => Glow {
                ink: GLOW_FULL_INK,
                reach: GLOW_REACH,
                core: GLOW_CORE,
            },
            Self::Plain => GLOW_NONE,
        }
    }
}

fn theory(row: &BoardRow) -> bool {
    match row.clear_type {
        Some(clear) => matches!(clear, CLEAR_PURE_MEMORY | CLEAR_PURE_MEMORY_ALT),
        None => row.has_judgement && row.far == 0 && row.lost == 0,
    }
}

fn full(row: &BoardRow) -> bool {
    match row.clear_type {
        Some(clear) => matches!(clear, CLEAR_PURE_MEMORY | CLEAR_PURE_MEMORY_ALT | CLEAR_FULL_RECALL),
        None => row.has_judgement && row.lost == 0,
    }
}

fn glow_of(row: &BoardRow) -> Glow {
    Tint::of(row).stroke()
}

fn shape_tag(score: i64) -> &'static str {
    match Grade::from_score(score) {
        Grade::Pm | Grade::Fr | Grade::ExPlus => "phi",
        Grade::Ex => "v",
        Grade::Aa => "s",
        Grade::A => "a",
        Grade::B => "b",
        Grade::C | Grade::D => "f",
    }
}

fn grade_asset(row: &BoardRow) -> String {
    format!(
        "grade_{}_{}",
        shape_tag(row.score),
        Tint::of(row).tag()
    )
}

fn shadow_line(
    kit: &CanvasKit<'_>,
    style: &aurorix_render::TextStyle,
    value: &str,
    x: f32,
    baseline: f32,
    side: Side,
) {
    if value.is_empty() {
        return;
    }
    let offset = CARD_SHADOW_OFFSET;
    let mut shadow = style.clone();
    shadow.color = TEXT_SHADOW_INK;
    for (dx, dy) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        super::line(
            kit,
            &shadow,
            value,
            x + dx * offset,
            baseline + dy * offset,
            side,
            TEXT_SHADOW_INK,
        );
    }
    super::line(kit, style, value, x, baseline, side, SCORE_INK);
}

fn paint_grade(kit: &CanvasKit<'_>, slot: Rect, name: &str) {
    let key = format!("themes/phi/ui/{name}.png");
    let Ok(texture) = kit.asset(key.as_str()) else {
        return;
    };
    let Some(image) = texture.image() else {
        return;
    };
    let fitted = aurorix_render::contain_destination_rect(image, slot);
    let dest = area(
        slot.right() - fitted.width(),
        slot.center_y() - fitted.height() / 2.0,
        fitted.width(),
        fitted.height(),
    );
    let bounds = Rect::from_ltrb(
        dest.left() - 6.0,
        dest.top() - 6.0,
        dest.right() + 6.0,
        dest.bottom() + 6.0,
    );
    kit.drop_shadow_in(
        bounds,
        GRADE_SHADOW_INK,
        0.0,
        GRADE_SHADOW_DY,
        blur_sigma(GRADE_SHADOW_BLUR),
        |kit| image_fill(kit, image, dest),
    );
}

fn grade_sprite(kit: &CanvasKit<'_>, cell: Rect, name: &str) {
    let margin = CARD_GRADE_MARGIN.ceil();
    let width = CARD_GRADE_SLOT + margin * 2.0;
    let height = CARD_GRADE_H + margin * 2.0;
    let tag = format!("phi-grade|{name}");
    let tile = bake::sheet(
        kit,
        &GRADE_MEMO,
        tag.as_str(),
        width,
        height,
        |inner| {
            paint_grade(
                inner,
                area(margin, margin, CARD_GRADE_SLOT, CARD_GRADE_H),
                name,
            );
        },
    );
    let left = cell.right() - CARD_RIGHT_PAD - CARD_GRADE_SLOT - margin;
    let top = cell.top() + CARD_GRADE_MID - CARD_GRADE_H / 2.0 - margin;
    match tile {
        Some(image) => {
            bake::paste(kit, &image, area(left, top, width, height));
        }
        None => paint_grade(
            kit,
            area(
                left + margin,
                top + margin,
                CARD_GRADE_SLOT,
                CARD_GRADE_H,
            ),
            name,
        ),
    }
}

fn blur_sigma(radius: f32) -> f32 {
    let window = radius * 2.0 + 1.0;
    (((window * window - 1.0) / 12.0).max(0.0)).sqrt()
}

fn cover(kit: &CanvasKit<'_>, key: &str, cell: Rect) -> bool {
    let tag = format!("phi-cover|{key}");
    let tile = bake::sheet(
        kit,
        &COVER_MEMO,
        tag.as_str(),
        cell.width(),
        cell.height(),
        |inner| {
            let local = area(0.0, 0.0, cell.width(), cell.height());
            clip_shape(inner, shape(local, CARD_EDGE_W), || {
                paint_cover(inner, key, local)
            });
        },
    );
    match tile {
        Some(image) => {
            bake::paste(kit, &image, cell);
            true
        }
        None => false,
    }
}

fn paint_cover(kit: &CanvasKit<'_>, key: &str, rect: Rect) -> bool {
    let Ok(texture) = kit.asset(key) else {
        return false;
    };
    let Some(image) = texture.image() else {
        return false;
    };
    let source = focus_source(image, rect, CARD_FOCUS_Y);
    let sampling = aurorix_render::sampling_for((source.width(), source.height()), rect);
    kit.canvas().draw_image_rect_with_sampling_options(
        image,
        Some((&source, SrcRectConstraint::Fast)),
        rect,
        sampling,
        &Paint::default(),
    );
    true
}
