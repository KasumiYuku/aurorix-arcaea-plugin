use super::*;

use aurorix_render::{CanvasKit, Color, TextStyle};
use aurorix_render::skia_safe::{
    image_filters, surfaces, BlendMode, ClipOp, Image, Paint, PathBuilder, Rect, TileMode,
};
use aurorix_render::skia_safe::paint::Style;
use crate::cards::memo::Memo;
use crate::cards::sketch::{BladeCorners, self};
use std::sync::OnceLock;
use crate::cards::theme::{B50Theme, self};
use crate::domain::{band_of, BoardKind, BoardRow, OverBand, OVER_SPAN_MIN, SPAN_EPS};
use crate::model::Difficulty;

fn has_lower(text: &str) -> bool {
    text.chars().any(|ch| ch.is_ascii_lowercase())
}

pub(super) fn grid_cw() -> f32 {
    let t = skin();
    sx(t.grid.cw)
}

fn card_corners_of(t: &B50Theme) -> BladeCorners {
    BladeCorners::new(
        sf(t.card.corners[0]),
        sf(t.card.corners[1]),
        sf(t.card.corners[2]),
        sf(t.card.corners[3]),
    )
}

fn chamfer_path(area: Rect, cuts: [f32; 4]) -> aurorix_render::skia_safe::Path {
    let cut = |index: usize| -> f32 { (cuts[index] * RS).round().max(0.0) };
    let (tl, tr, br, bl) = (cut(0), cut(1), cut(2), cut(3));
    let mut builder = PathBuilder::new();
    builder.move_to((area.left() + tl, area.top()));
    builder.line_to((area.right() - tr, area.top()));
    builder.line_to((area.right(), area.top() + tr));
    builder.line_to((area.right(), area.bottom() - br));
    builder.line_to((area.right() - br, area.bottom()));
    builder.line_to((area.left() + bl, area.bottom()));
    builder.line_to((area.left(), area.bottom() - bl));
    builder.line_to((area.left(), area.top() + tl));
    builder.close();
    builder.detach()
}

fn path_for(t: &B50Theme, area: Rect, corners: BladeCorners) -> aurorix_render::skia_safe::Path {
    match t.card.frame {
        theme::FrameKind::Rounded => sketch::blade_path(area, corners),
        theme::FrameKind::Chamfered => chamfer_path(area, t.card.corners),
    }
}

fn card_path(t: &B50Theme, area: Rect) -> aurorix_render::skia_safe::Path {
    path_for(t, area, card_corners_of(t))
}

fn fill_card(kit: &CanvasKit<'_>, t: &B50Theme, area: Rect, stops: &[(f32, Color)]) {
    let gradient = sketch::gradient_stops(stops);
    if let Some(paint) = shader_paint(&gradient, area, Style::Fill, 0.0) {
        kit.canvas().draw_path(&card_path(t, area), &paint);
    }
}

fn stroke_card(kit: &CanvasKit<'_>, t: &B50Theme, area: Rect, thick: f32, ink: Color) {
    let mut paint = solid(ink);
    paint.set_style(Style::Stroke);
    paint.set_stroke_width(thick.max(0.0));
    kit.canvas().draw_path(&card_path(t, area), &paint);
}

fn b50_shadow_sigma_paths(
    kit: &CanvasKit<'_>,
    paths: &[&aurorix_render::skia_safe::Path],
    ink: Color,
    dx: f32,
    dy: f32,
    sigma: f32,
) {
    let mut paint = solid(ink);
    if let Some(filter) = aurorix_render::skia_safe::MaskFilter::blur(
        aurorix_render::skia_safe::BlurStyle::Normal,
        sigma.max(0.1),
        false,
    ) {
        paint.set_mask_filter(filter);
    }
    let canvas = kit.canvas();
    canvas.save();
    canvas.translate((dx, dy));
    for path in paths {
        canvas.draw_path(path, &paint);
    }
    canvas.restore();
}

fn pure_of(row: &BoardRow) -> i64 {
    (row.object_amount - row.far - row.lost).max(0)
}

fn is_over_span(row: &BoardRow) -> bool {
    row.span + SPAN_EPS >= OVER_SPAN_MIN
}

pub(super) fn row_band(row: &BoardRow) -> Option<OverBand> {
    let band = row.band.or_else(|| {
        let known = row.span != 0.0 || row.pressure != 0.0 || row.has_judgement;
        if known {
            band_of(row.span, row.score)
        } else {
            None
        }
    })?;
    if band == OverBand::Normal && !is_over_span(row) {
        return None;
    }
    Some(band)
}

pub(super) fn over_word(board: Option<BoardKind>, row: &BoardRow) -> Option<&'static str> {
    if board != Some(BoardKind::Ol50) {
        return None;
    }
    row_band(row).map(OverBand::word)
}

pub(super) fn jacket_variant(row: &BoardRow) -> String {
    match row.difficulty {
        Difficulty::Beyond => format!("{}_byd", row.song_id),
        Difficulty::Eternal => format!("{}_etr", row.song_id),
        _ => row.song_id.clone(),
    }
}

const DIFFICULTY_SUFFIXES: [&str; 6] = ["_pst", "_prs", "_ftr", "_byd", "_etr", "_ins"];

fn has_difficulty_suffix(song_id: &str) -> bool {
    DIFFICULTY_SUFFIXES
        .iter()
        .any(|suffix| song_id.ends_with(suffix))
}

pub(crate) fn jacket_key(kit: &CanvasKit<'_>, row: &BoardRow) -> Option<String> {
    jacket_key_of(kit, &row.song_id, row.difficulty)
}

fn jacket_key_of(kit: &CanvasKit<'_>, song_id: &str, difficulty: Difficulty) -> Option<String> {
    if song_id.is_empty() {
        return None;
    }
    let variant = if has_difficulty_suffix(song_id) {
        song_id.to_string()
    } else {
        match difficulty {
            Difficulty::Beyond => format!("{song_id}_byd"),
            Difficulty::Eternal => format!("{song_id}_etr"),
            _ => song_id.to_string(),
        }
    };
    let mut keys: Vec<String> = Vec::with_capacity(4);
    for name in [variant.as_str(), song_id] {
        keys.push(format!("jacket_thumbs/{name}.jpg"));
        keys.push(format!("jackets/{name}.jpg"));
    }
    keys.into_iter()
        .find(|candidate| kit.asset(candidate).is_ok())
}

pub(crate) fn chip_colors(difficulty: Difficulty) -> (Color, Color) {
    let chip = skin().colors.diff_chip.of(difficulty);
    (chip.bg.0, chip.fg.0)
}

fn chip_label(board: Option<BoardKind>, row: &BoardRow) -> String {
    let head = match row.has_constant && row.constant > 0.0 {
        true => format!("{} {:.1}", row.difficulty.as_str(), row.constant),
        false => row.difficulty.as_str().to_string(),
    };
    if board == Some(BoardKind::Ol50) {
        return head;
    }
    match clear_label(row.clear_type) {
        Some(clear) => format!("{head} | {clear}"),
        None => head,
    }
}

fn clear_label(clear_type: Option<i32>) -> Option<&'static str> {
    match clear_type? {
        0 => Some("TL"),
        1 => Some("NC"),
        2 => Some("FR"),
        3 => Some("PM"),
        4 => Some("EC"),
        5 => Some("HC"),
        _ => None,
    }
}

fn aside_text(board: Option<BoardKind>, row: &BoardRow) -> Option<String> {
    if board != Some(BoardKind::Ol50) {
        return None;
    }
    if let Some(band) = row_band(row) {
        return Some(band.word().to_string());
    }
    if !is_over_span(row) || !row.has_judgement {
        return None;
    }
    Some(format!("糊 {:.2}", row.mess))
}

fn tail_text(board: Option<BoardKind>, row: &BoardRow) -> Option<String> {
    if board != Some(BoardKind::Ol50) {
        return None;
    }
    if !row.has_judgement {
        return Some("— · — · —".to_string());
    }
    Some(format!("P{} · F{} · L{}", pure_of(row), row.far, row.lost))
}

fn corner_text(board: Option<BoardKind>, row: &BoardRow) -> Option<String> {
    if board != Some(BoardKind::Ol50) {
        return None;
    }
    if !row.has_over_level {
        return None;
    }
    if row.span < 0.05 {
        return None;
    }
    let tenths = (row.span * 10.0).round();
    let signed = if tenths == 0.0 {
        "0.0".to_string()
    } else if tenths < 0.0 {
        format!("-{:.1}", tenths.abs() / 10.0)
    } else {
        format!("+{:.1}", tenths / 10.0)
    };
    Some(format!("越级{signed}"))
}

fn stat_text(unknown: bool, value: i64) -> String {
    if unknown {
        "—".to_string()
    } else {
        value.to_string()
    }
}

pub(super) fn card_cell(index: usize) -> Option<(f32, f32)> {
    let t = skin();
    let columns = t.grid.columns.max(1);
    let column = index % columns;
    let line = index / columns;
    if line >= t.grid.rows_top + t.grid.rows_best {
        return None;
    }
    let top = if line < t.grid.rows_top {
        top10_y0()
    } else {
        best10_y0()
    };
    let row_in_block = if line < t.grid.rows_top {
        line
    } else {
        line - t.grid.rows_top
    };
    let y = top + row_in_block as f32 * row_dh();
    if y + card_h() > canvas_h(&t) {
        return None;
    }
    Some((grid_x0() + column as f32 * grid_dw(), y))
}

type JacketTile = Image;

static JACKET_MEMO: OnceLock<Memo<JacketTile>> = OnceLock::new();

fn jacket_tile(
    kit: &CanvasKit<'_>,
    key: &str,
    win: Rect,
    radius: f32,
    fallback: Color,
) -> Option<Image> {
    let width = win.width().round() as i32;
    let height = win.height().round() as i32;
    if width <= 0 || height <= 0 {
        return None;
    }
    let memo_key = crate::cards::memo::key_of("tile4", (key, width, height, radius.to_bits()));
    crate::cards::memo::cached(&JACKET_MEMO, memo_key, || {
        let mut surface =
            aurorix_render::skia_safe::surfaces::raster_n32_premul((width, height))?;
        {
            let canvas = surface.canvas();
            canvas.clear(aurorix_render::skia_safe::Color::TRANSPARENT);
            let inner = CanvasKit::with_chain(canvas, kit.context(), theme::chain());
            sketch::paste_cover_round(
                &inner,
                key,
                rect(0.0, 0.0, width as f32, height as f32),
                radius,
                fallback,
            );
        }
        let bytes = width as usize * height as usize * 4;
        Some((surface.image_snapshot(), bytes))
    })
}

pub(super) fn draw_cards(kit: &CanvasKit<'_>, input: &B50Input, rows: &[&BoardRow]) {
    let t = skin();
    let mut placed: Vec<(usize, f32, f32)> = Vec::new();
    for index in 0..rows.len() {
        if let Some((x, y)) = card_cell(index) {
            placed.push((index, x, y));
        }
    }
    let glass = match t.card.backdrop_blur_sigma > 0.0 {
        true => super::header::wall_sheet(kit, input, rows).and_then(|sheet| sheet.glass),
        false => None,
    };
    if let Some(glass) = glass.as_ref() {
        match super::bake::card_shadow_base(kit) {
            Some(base) => {
                for (_, x, y) in &placed {
                    kit.image_rect_with_sampling(
                        &base,
                        super::bake::base_rect(&t, *x, *y),
                        aurorix_render::kit::sampling_nearest(),
                    );
                }
            }
            None => {
                for (_, x, y) in &placed {
                    paint_card_shadow(kit, &t, super::bake::base_rect(&t, *x, *y));
                }
            }
        }
        let tint = super::bake::card_glass_tint(kit);
        for (index, x, y) in placed {
            let row = rows[index];
            let rank = if row.rank > 0 { row.rank } else { index + 1 };
            paint_glass_card(kit, &t, glass, tint.as_ref(), row, x, y);
            draw_card(kit, input, row, rank, x, y);
        }
        return;
    }
    match super::bake::card_base(kit) {
        Some(base) => {
            for (_, x, y) in &placed {
                kit.image_rect_with_sampling(
                    &base,
                    super::bake::base_rect(&t, *x, *y),
                    aurorix_render::kit::sampling_nearest(),
                );
            }
        }
        None => {
            for (_, x, y) in &placed {
                super::bake::paint_card_base(kit, &t, super::bake::base_rect(&t, *x, *y));
            }
        }
    }
    for (index, x, y) in placed {
        let row = rows[index];
        let rank = if row.rank > 0 { row.rank } else { index + 1 };
        draw_card(kit, input, row, rank, x, y);
    }
}

pub(super) fn paint_card_shadow(kit: &CanvasKit<'_>, t: &B50Theme, area: Rect) {
    let path = card_path(t, area);
    let far = &t.card.shadow;
    let near = &t.card.shadow_near;
    b50_shadow_sigma_paths(
        kit,
        &[&path],
        far.color.0,
        sf(far.dx),
        sf(far.dy),
        sf(far.sigma),
    );
    b50_shadow_sigma_paths(
        kit,
        &[&path],
        near.color.0,
        sf(near.dx),
        sf(near.dy),
        sf(near.sigma),
    );
}

pub(super) fn card_outline(t: &B50Theme, area: Rect) -> aurorix_render::skia_safe::Path {
    card_path(t, area)
}

pub(super) fn paint_glass_glaze(kit: &CanvasKit<'_>, t: &B50Theme, area: Rect) {
    fill_card(
        kit,
        t,
        area,
        &[
            (0.0, t.colors.card_top.0),
            (1.0, t.colors.card_bottom.0),
        ],
    );
}

/// 单向受光玻璃棱: 从卡顶的冷银微光渐变到 glow_fade_ratio 处完全透明, 下半侧零白边.
fn paint_card_rim_soft(kit: &CanvasKit<'_>, t: &B50Theme, area: Rect) {
    let glow = t.colors.card_glow.0;
    if glow.a == 0 {
        return;
    }
    let inset = t.card.inner_inset;
    let inner_area = rect(
        area.left() + inset,
        area.top() + inset,
        area.width() - inset * 2.0,
        area.height() - inset * 2.0,
    );
    let fade = t.card.glow_fade_ratio.clamp(0.02, 1.0);
    let clear = Color::new(glow.r, glow.g, glow.b, 0);
    let gradient = sketch::gradient_stops(&[(0.0, glow), (fade, clear), (1.0, clear)]);
    let Some(paint) = shader_paint(&gradient, inner_area, Style::Stroke, sf(t.card.inner_width))
    else {
        return;
    };
    let base = card_corners_of(t);
    let ris = t.card.inner_radius_inset;
    let corners = BladeCorners::new(
        (base.tl - ris).max(0.0),
        (base.tr - ris).max(0.0),
        (base.br - ris).max(0.0),
        (base.bl - ris).max(0.0),
    );
    kit.canvas()
        .draw_path(&path_for(t, inner_area, corners), &paint);
}

static SPILL_MEMO: OnceLock<Memo<Image>> = OnceLock::new();

/// 曲绘环境光贴图: 放大模糊 + 向左渐隐; 按曲绘与尺寸去重, 50 张卡不会重复做 blur.
fn jacket_spill(kit: &CanvasKit<'_>, key: &str, spill: Rect) -> Option<Image> {
    let width = spill.width().round() as i32;
    let height = spill.height().round() as i32;
    if width <= 0 || height <= 0 {
        return None;
    }
    let memo_key = crate::cards::memo::key_of("spill1", (key, width, height));
    crate::cards::memo::cached(&SPILL_MEMO, memo_key, || {
        let texture = kit.asset(key).ok()?;
        let source = texture.image()?.clone();
        let mut surface = surfaces::raster_n32_premul((width, height))?;
        {
            let canvas = surface.canvas();
            canvas.clear(aurorix_render::skia_safe::Color::TRANSPARENT);
            let inner = CanvasKit::with_chain(canvas, kit.context(), theme::chain());
            let area = rect(0.0, 0.0, width as f32, height as f32);
            let mut paint = Paint::default();
            paint.set_anti_alias(true);
            if let Some(filter) = image_filters::blur((26.0, 26.0), TileMode::Clamp, None, None) {
                paint.set_image_filter(filter);
            }
            inner.canvas().draw_image_rect_with_sampling_options(
                &source,
                None,
                area,
                aurorix_render::sampling_linear(),
                &paint,
            );
            super::header::b50_mask_band(&inner, area, false, 0, 255);
        }
        Some((surface.image_snapshot(), (width * height * 4) as usize))
    })
}

/// 曲绘环境光: 预烘的模糊曲绘以 Screen 极轻染在玻璃右半侧.
fn paint_jacket_spill(
    kit: &CanvasKit<'_>,
    t: &B50Theme,
    area: Rect,
    win: Rect,
    row: &BoardRow,
) {
    let alpha = t.card.jacket_ambient_alpha;
    if alpha <= 0.0 {
        return;
    }
    let Some(key) = jacket_key(kit, row) else {
        return;
    };
    let grow = win.width() * 0.4;
    let spill = rect(
        win.left() - grow,
        win.top() - grow,
        win.width() + grow * 2.0,
        win.height() + grow * 2.0,
    );
    let Some(tile) = jacket_spill(kit, &key, spill) else {
        return;
    };
    kit.layer(area, alpha.clamp(0.0, 1.0), BlendMode::Screen, |outer| {
        outer.image_rect_with_sampling(&tile, spill, aurorix_render::sampling_linear());
    });
}

/// 真折射烟熏黑曜石毛玻璃: 折射底图 → 玻璃釉 → 曲绘环境光 → 顶部受光棱.
fn paint_glass_card(
    kit: &CanvasKit<'_>,
    t: &B50Theme,
    glass: &Image,
    tint: Option<&Image>,
    row: &BoardRow,
    x: f32,
    y: f32,
) {
    let area = rect(x, y, grid_cw(), card_h());
    let scale = super::bake::GLASS_SCALE;
    let src = Rect::from_xywh(
        x * scale,
        y * scale,
        area.width() * scale,
        area.height() * scale,
    );
    let canvas = kit.canvas();
    canvas.save();
    canvas.clip_path(&card_path(t, area), ClipOp::Intersect, true);
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    canvas.draw_image_rect_with_sampling_options(
        glass,
        Some((&src, aurorix_render::skia_safe::canvas::SrcRectConstraint::Fast)),
        area,
        aurorix_render::sampling_linear(),
        &paint,
    );
    canvas.restore();
    if let Some(tint) = tint {
        kit.image_rect_with_sampling(
            tint,
            area,
            aurorix_render::kit::sampling_nearest(),
        );
    }
    let art = sx(t.card.jacket_size);
    let art_y = y + (card_h() - art) / 2.0;
    let win = rect(
        x + grid_cw() - sx(t.card.pad) - art,
        art_y,
        art,
        art,
    );
    sketch::clip_blade(kit, area, card_corners_of(t), || {
        paint_jacket_spill(kit, t, area, win, row);
    });
    paint_card_rim_soft(kit, t, area);
}

fn paint_card_frame(kit: &CanvasKit<'_>, t: &B50Theme, area: Rect) {
    fill_card(
        kit,
        t,
        area,
        &[
            (0.0, t.colors.card_top.0),
            (1.0, t.colors.card_bottom.0),
        ],
    );
    stroke_card(kit, t, area, sf(t.card.stroke_width), t.card.stroke.0);
    let inset = t.card.inner_inset;
    let inner_area = rect(
        area.left() + inset,
        area.top() + inset,
        area.width() - inset * 2.0,
        area.height() - inset * 2.0,
    );
    let radius_inset = t.card.inner_radius_inset;
    let gradient = sketch::vertical_gradient(
        t.colors.card_glow.0,
        Color::new(0xFF, 0xFF, 0xFF, 0x00),
    );
    if let Some(paint) = shader_paint(&gradient, inner_area, Style::Stroke, sf(t.card.inner_width)) {
        let base = card_corners_of(t);
        let inner_corners = BladeCorners::new(
            (base.tl - radius_inset).max(0.0),
            (base.tr - radius_inset).max(0.0),
            (base.br - radius_inset).max(0.0),
            (base.bl - radius_inset).max(0.0),
        );
        kit.canvas()
            .draw_path(&path_for(t, inner_area, inner_corners), &paint);
    }
}

pub(super) fn paint_card_base(kit: &CanvasKit<'_>, t: &B50Theme, area: Rect) {
    paint_card_shadow(kit, t, area);
    paint_card_frame(kit, t, area);
}

fn draw_card(kit: &CanvasKit<'_>, input: &B50Input, row: &BoardRow, rank: usize, x: f32, y: f32) {
    let t = skin();
    let width = grid_cw();
    let height = card_h();

    let art = sx(t.card.jacket_size);
    let art_y = y + (height - art) / 2.0;
    let win = rect(x + width - sx(t.card.pad) - art, art_y, art, art);
    let rad = art * t.card.jacket_radius;
    match jacket_key(kit, row) {
        Some(key) => {
            sketch::fill_round(
                kit,
                rect(
                    win.left() - sx(2.0),
                    win.top() - sx(2.0),
                    win.width() + sx(4.0),
                    win.height() + sx(4.0),
                ),
                rad + 2.0,
                t.colors.art_tray.0,
            );
            sketch::fill_round(
                kit,
                rect(win.left(), win.top() + sx(1.0), win.width(), win.height()),
                rad,
                t.colors.art_tray_in.0,
            );
            match jacket_tile(kit, &key, win, rad, t.colors.art_empty.0) {
                Some(image) => {
                    kit.image_rect_with_sampling(
                        &image,
                        win,
                        aurorix_render::kit::sampling_nearest(),
                    );
                }
                None => {
                    sketch::paste_cover_round(kit, &key, win, rad, t.colors.art_empty.0);
                }
            }
            sketch::stroke_round(
                kit,
                rect(
                    win.left() - 1.0,
                    win.top() - 1.0,
                    win.width() + 2.0,
                    win.height() + 2.0,
                ),
                rad + 1.0,
                sf(1.0),
                t.colors.art_rim.0,
            );
            sketch::stroke_round(kit, win, rad, sf(1.0), t.colors.art_inner_rim.0);
            sketch::fill_round(
                kit,
                rect(
                    win.left() + sx(3.0),
                    win.top() + sx(2.0),
                    win.width() - sx(6.0),
                    sx(t.card.art_glint_width).max(1.0),
                ),
                1.0,
                t.colors.art_glint.0,
            );
        }
        None => {
            sketch::fill_round(kit, win, rad, t.colors.art_empty.0);
            sketch::stroke_round(kit, win, rad, sf(1.4), t.colors.art_empty_rim.0);
        }
    }

    let tx = x + sx(t.card.text_x);
    let text_r = win.left() - sx(t.card.text_r);
    let avail = text_r - tx;

    let hash_style = style(theme::FONT_LATIN, t.card.rank_hash_size, t.colors.ink_faint.0);
    let rank_style = style(theme::FONT_TITLE, t.card.rank_size, t.colors.ink_sub.0);
    let rank_text = format!("{rank:02}");
    let hash_w = sketch::text_width(kit, &hash_style, "#");
    sketch::text(
        kit,
        &hash_style,
        "#",
        tx,
        y + sx(t.card.rank_y + 1.0),
        t.colors.ink_faint.0,
    );
    let rank_x = tx + hash_w + sx(1.0);
    sketch::text(
        kit,
        &rank_style,
        &rank_text,
        rank_x,
        y + sx(t.card.rank_y + 1.0),
        t.colors.ink_sub.0,
    );
    let rank_end = rank_x + sketch::text_width(kit, &rank_style, &rank_text);

    let label = chip_label(input.board, row);
    let chip_spaced = sf(0.9);
    let chip_style = style(theme::FONT_TITLE, t.card.chip_size, t.colors.ink_white.0);
    let (bg, fg) = chip_colors(row.difficulty);
    let chip_w = sketch::text_spaced_width(kit, &chip_style, &label, chip_spaced) + sx(t.card.chip_pad);
    let chip_x1 = text_r;
    let chip_x0 = chip_x1 - chip_w;
    let chip_area = rect(
        chip_x0,
        y + sx(t.card.chip_top),
        chip_w,
        sx(t.card.chip_bottom - t.card.chip_top),
    );
    let chip_radius = sf(t.card.chip_radius);
    sketch::fill_round(kit, chip_area, chip_radius, bg);
    if t.card.chip_rim > 0.0 {
        let rim = Color::new(
            fg.r,
            fg.g,
            fg.b,
            (f32::from(255_u8) * t.card.chip_rim.clamp(0.0, 1.0)).round() as u8,
        );
        sketch::stroke_round(
            kit,
            rect(
                chip_area.left() + 1.0,
                chip_area.top() + 1.0,
                chip_area.width() - 2.0,
                chip_area.height() - 2.0,
            ),
            (chip_radius - 1.0).max(0.0),
            1.0,
            rim,
        );
    }
    let chip_center = y + sx((t.card.chip_top + t.card.chip_bottom) / 2.0);
    let chip_base = chip_center + sketch::ink_center(kit, &chip_style, &label);
    sketch::text_spaced(
        kit,
        &chip_style,
        &label,
        chip_x0 + sx(7.0) + sx(1.0),
        chip_base,
        fg,
        chip_spaced,
    );

    if let Some(aside) = aside_text(input.board, row) {
        let mid = (rank_end + chip_x0) / 2.0;
        for size in [t.card.aside_size, t.card.aside_size - 1.0] {
            let face = style(theme::FONT_TEXT, size, t.colors.ink_faint.0);
            let aside_w = sketch::text_width(kit, &face, &aside);
            if mid - aside_w / 2.0 > rank_end + sx(4.0) && mid + aside_w / 2.0 < chip_x0 - sx(4.0) {
                sketch::text(
                    kit,
                    &face,
                    &aside,
                    mid - aside_w / 2.0,
                    y + sx(t.card.rank_y),
                    t.colors.ink_faint.0,
                );
                break;
            }
        }
    }

    if avail > 0.0 {
        let mut size = t.card.title_size;
        if !has_lower(&row.title) {
            size -= 0.9;
        }
        let title_style = style(theme::FONT_NARROW_BOLD, size, t.colors.ink_title.0);
        let text = sketch::ellipsize(kit, &title_style, &row.title, avail);
        sketch::text(
            kit,
            &title_style,
            &text,
            tx,
            y + sx(t.card.title_y),
            t.colors.ink_title.0,
        );
    }

    if avail > 0.0 {
        let score_text = sketch::thousands(row.score);
        let score_style = fit_score_style(kit, &score_text, avail);
        draw_score_text(
            kit,
            &score_style,
            tx,
            y + sx(t.card.score_y),
            &score_text,
            score_ink(row),
            t.colors.ink_faint.0,
        );
    }

    let tail = tail_text(input.board, row);
    let corner = corner_text(input.board, row);
    let meta_style = style(theme::FONT_TITLE, t.card.ptt_size, t.colors.ink_accent.0);
    let ptt_text = if row.rating > 0.0 {
        format!("{:.3}", row.rating)
    } else {
        String::from("--")
    };
    match tail {
        Some(tail) => {
            let ptt_left = text_r;
            let corner_style = corner.as_ref().map(|text| corner_face(kit, text, avail));
            let tail_r = match (&corner_style, &corner) {
                (Some(face), Some(text)) => text_r - sketch::text_width(kit, face, text) - sx(10.0),
                _ => ptt_left,
            };
            draw_tail(kit, y, tx, tail_r, &tail);
            if let (Some(face), Some(text)) = (corner_style, corner) {
                let width = sketch::text_width(kit, &face, &text);
                sketch::text(
                    kit,
                    &face,
                    &text,
                    text_r - width,
                    y + sx(t.card.judge_y),
                    t.colors.ink_accent.0,
                );
            }
        }
        None => {
            let mut ptt_left = text_r;
            if avail > 0.0 {
                ptt_left = text_r - sketch::text_width(kit, &meta_style, &ptt_text) - sx(10.0);
            }
            draw_judge_row(kit, row, tx, ptt_left, y);
            if avail > 0.0 {
                let width = sketch::text_width(kit, &meta_style, &ptt_text);
                sketch::text(
                    kit,
                    &meta_style,
                    &ptt_text,
                    text_r - width,
                    y + sx(t.card.judge_y),
                    t.colors.ink_accent.0,
                );
            }
        }
    }

    if t.card.tick_width > 0.0 {
        let nx = x + sx(t.card.tick_x);
        sketch::fill_round(
            kit,
            rect(
                nx,
                y + sx(t.card.tick_y0),
                sx(t.card.tick_width).max(1.0),
                sx(t.card.tick_y1) - sx(t.card.tick_y0),
            ),
            sf(t.card.tick_radius),
            tick_ink(input.board, row),
        );
    }
}

fn fit_score_style(kit: &CanvasKit<'_>, text: &str, avail: f32) -> TextStyle {
    let t = skin();
    let mut size = t.card.score_size;
    while size >= t.card.score_min {
        let face = style(theme::FONT_TITLE, size, t.colors.score_ink.unknown.0);
        if sketch::text_width(kit, &face, text) <= avail {
            return face;
        }
        size -= 1.0;
    }
    style(theme::FONT_TITLE, t.card.score_min, t.colors.score_ink.unknown.0)
}

fn draw_score_text(
    kit: &CanvasKit<'_>,
    face: &TextStyle,
    x: f32,
    baseline: f32,
    text: &str,
    main: Color,
    quiet: Color,
) {
    sketch::text(kit, face, text, x, baseline, main);
    let mut cx = x;
    for ch in text.chars() {
        let piece = ch.to_string();
        if ch == '\'' {
            sketch::text(kit, face, &piece, cx, baseline, quiet);
        }
        cx += sketch::text_width(kit, face, &piece);
    }
}

fn corner_face(kit: &CanvasKit<'_>, text: &str, avail: f32) -> TextStyle {
    let t = skin();
    let budget = avail / 2.0;
    let mut chosen = style(theme::FONT_NARROW, t.card.corner_size - 1.5, t.colors.ink_accent.0);
    for size in [t.card.corner_size, t.card.corner_size - 1.0, t.card.corner_size - 1.5] {
        let face = style(theme::FONT_TEXT, size, t.colors.ink_accent.0);
        chosen = face.clone();
        if sketch::text_width(kit, &face, text) <= budget {
            return face;
        }
    }
    chosen
}

fn draw_tail(kit: &CanvasKit<'_>, y: f32, x0: f32, x1: f32, text: &str) {
    let t = skin();
    let avail = x1 - x0;
    if avail <= 0.0 || text.is_empty() {
        return;
    }
    let mut chosen = None;
    for size in [t.card.tail_size, t.card.tail_size - 1.0, t.card.tail_size - 1.5] {
        let face = style(theme::FONT_TEXT, size, t.colors.ink_sub.0);
        let fitted = sketch::text_width(kit, &face, text) <= avail;
        chosen = Some(face);
        if fitted {
            break;
        }
    }
    if let Some(face) = chosen {
        sketch::text(kit, &face, text, x0, y + sx(t.card.judge_y), t.colors.ink_sub.0);
    }
}

fn judge_face(size: f32, ink: Color) -> TextStyle {
    style(theme::FONT_NARROW, size, ink)
}

fn judge_segments(row: &BoardRow) -> [(String, String, Color); 3] {
    let t = skin();
    [
        (
            String::from("P"),
            match (!row.has_judgement, row.normal_perfect) {
                (true, _) => stat_text(!row.has_judgement, pure_of(row)),
                (false, normal) if normal > 0 => {
                    format!("{}(-{normal})", stat_text(false, pure_of(row)))
                }
                (false, _) => stat_text(false, pure_of(row)),
            },
            t.colors.judge_p.0,
        ),
        (
            String::from("F"),
            stat_text(!row.has_judgement, row.far),
            t.colors.judge_f.0,
        ),
        (
            String::from("L"),
            stat_text(!row.has_judgement, row.lost),
            t.colors.judge_l.0,
        ),
    ]
}

fn judge_row_space(kit: &CanvasKit<'_>, segs: &[(String, String, Color); 3], size: f32) -> f32 {
    let t = skin();
    let face = judge_face(size, t.colors.ink_sub.0);
    let gap = sx(t.card.chip_radius * 0.375);
    let mut width = 0.0;
    for (index, (label, number, _)) in segs.iter().enumerate() {
        if index > 0 {
            width += gap;
        }
        width += sketch::text_width(kit, &face, label);
        width += sketch::text_width(kit, &face, number);
    }
    width
}

fn judge_size(kit: &CanvasKit<'_>, segs: &[(String, String, Color); 3], avail: f32) -> f32 {
    let t = skin();
    for size in [
        t.card.judge_size,
        t.card.judge_size - 0.5,
        t.card.judge_size - 1.0,
        t.card.judge_size - 1.5,
    ] {
        if judge_row_space(kit, segs, size) <= avail {
            return size;
        }
    }
    8.5
}

fn draw_judge_row(kit: &CanvasKit<'_>, row: &BoardRow, tx: f32, tail_r: f32, y: f32) {
    let t = skin();
    let segs = judge_segments(row);
    let size = judge_size(kit, &segs, tail_r - tx);
    let face = judge_face(size, t.colors.ink_sub.0);
    let gap = sx(t.card.chip_radius * 0.375);
    let baseline = y + sx(t.card.judge_y);
    let mut cur = tx;
    for (index, (label, number, ink)) in segs.iter().enumerate() {
        if index > 0 {
            cur += gap;
        }
        let (main, note) = match number.find('(') {
            Some(at) => (&number[..at], &number[at..]),
            None => (number.as_str(), ""),
        };
        let label_w = sketch::text_width(kit, &face, label);
        let main_w = sketch::text_width(kit, &face, main);
        let note_w = sketch::text_width(kit, &face, note);
        sketch::text(kit, &face, label, cur, baseline, *ink);
        cur += label_w;
        sketch::text(kit, &face, main, cur, baseline, t.colors.judge_num.0);
        cur += main_w;
        if !note.is_empty() {
            sketch::text(kit, &face, note, cur, baseline, t.colors.judge_note.0);
            cur += note_w;
        }
    }
}
