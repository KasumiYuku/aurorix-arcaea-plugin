use super::*;

use aurorix_plugin::RenderCard;
use aurorix_render::{CanvasKit, Color, RenderRequest, TextStyle};
use aurorix_render::skia_safe::{ClipOp, Paint, PathBuilder, Rect};
use aurorix_render::skia_safe::paint::Style;
use crate::cards::{CardKind, player, sketch};
use crate::cards::theme;

pub const ME_WIDTH: i32 = 2800;

pub const ME_HEIGHT: i32 = 1820;

const PROF_PAPER: Color = Color::rgb(0xF4, 0xF1, 0xEA);

const PROF_BG: Color = Color::rgb(0xFA, 0xF8, 0xF3);

const PROF_SUB_CARD_ICE: Color = Color::rgb(0xEF, 0xE9, 0xDC);

const PROF_SELF_ROW: Color = Color::rgb(0xF1, 0xEB, 0xDE);

const PROF_TEXT_PRIMARY: Color = Color::rgb(0x22, 0x21, 0x1F);

const PROF_TEXT_SECOND: Color = Color::rgb(0x7A, 0x75, 0x6C);

const PROF_TEXT_MUTED: Color = Color::rgb(0x9C, 0x96, 0x8A);

const PROF_ACCENT: Color = Color::rgb(0x3D, 0x5A, 0x73);

const PROF_ACCENT_DARK: Color = Color::rgb(0x2C, 0x42, 0x54);

const PROF_WINE: Color = Color::rgb(0x6B, 0x4C, 0x5B);

const PROF_PILL: Color = Color::rgb(0xF1, 0xEC, 0xE0);

const PROF_RULE: Color = Color::rgb(0xD4, 0xCF, 0xC4);

const PROF_HAIRLINE: Color = Color::rgb(0xE2, 0xDD, 0xD3);

const PROF_INK_RULE: Color = Color::rgb(0x2C, 0x2A, 0x27);

const PROF_RULE_SOFT: Color = Color::rgb(0xDC, 0xD6, 0xCC);

const PROF_GROOVE: Color = Color::rgb(0xE6, 0xE1, 0xD6);

const PROF_GAIN: Color = Color::rgb(0x3B, 0x6E, 0x5C);

const PROF_BAR_PM: Color = Color::rgb(0x2C, 0x42, 0x54);

const PROF_BAR_FR: Color = Color::rgb(0x3F, 0x7F, 0xA6);

const PROF_BAR_CLEAR: Color = Color::rgb(0x8A, 0x93, 0x99);

const PROF_BAR_PLAYED: Color = Color::rgb(0xC4, 0xBC, 0xAB);

const PROF_DASH_INK: Color = Color::rgb(0xB5, 0xAD, 0x9D);

const PROF_AREA_INK: Color = Color::new(0x3D, 0x5A, 0x73, 0x12);

const PROF_CAPSULE: Color = Color::new(0x3D, 0x5A, 0x73, 0x30);

const PROF_WHITE: Color = Color::rgb(0xFA, 0xF8, 0xF3);

fn font_me(size: f32) -> u32 {
    (size * ME_K).round().max(1.0) as u32
}

fn font_me_display(size: f32) -> u32 {
    font_me(size)
}

fn prof_display(size: f32, color: Color) -> TextStyle {
    TextStyle::new(theme::FONT_NARROW_BOLD, font_me_display(size)).with_color(color)
}

fn prof_text(size: f32, color: Color) -> TextStyle {
    TextStyle::new(theme::FONT_NARROW, font_me(size)).with_color(color)
}

fn prof_number(size: f32, color: Color) -> TextStyle {
    TextStyle::new(theme::FONT_TITLE, font_me(size)).with_color(color)
}

fn prof_mono(size: f32, color: Color) -> TextStyle {
    TextStyle::new(theme::FONT_NUMBER, font_me(size)).with_color(color)
}

fn band(x: f32, y: f32, x1: f32, y1: f32) -> Rect {
    Rect::from_xywh(px(x), px(y), px(x1) - px(x), px(y1) - px(y))
}

fn hair(kit: &CanvasKit<'_>, area: Area, color: Color) {
    let x0 = px(area.x);
    let y0 = px(area.y);
    let x1 = px(area.x1());
    let y1 = px(area.y1());
    if x1 - x0 < 2.0 || y1 - y0 < 2.0 {
        return;
    }
    let t = px(1.0);
    let rects = [
        Rect::from_xywh(x0, y0, x1 - x0, t),
        Rect::from_xywh(x0, y1 - t, x1 - x0, t),
        Rect::from_xywh(x0, y0, t, y1 - y0),
        Rect::from_xywh(x1 - t, y0, t, y1 - y0),
    ];
    kit.fill_rects_batch(&rects, color);
}

fn stroke_curve(
    kit: &CanvasKit<'_>,
    points: &[(f32, f32)],
    width: f32,
    color: Color,
    clip: Rect,
    smooth: bool,
) {
    if points.len() < 2 {
        return;
    }
    let canvas = kit.canvas();
    canvas.save();
    canvas.clip_rect(clip, ClipOp::Intersect, true);
    let mut builder = PathBuilder::new();
    builder.move_to(points[0]);
    if smooth {
        let last = points.len() - 1;
        for index in 0..last {
            let p0 = if index == 0 {
                points[0]
            } else {
                points[index - 1]
            };
            let p1 = points[index];
            let p2 = points[index + 1];
            let p3 = if index + 2 <= last {
                points[index + 2]
            } else {
                points[last]
            };
            let c1 = (p1.0 + (p2.0 - p0.0) / 6.0, p1.1 + (p2.1 - p0.1) / 6.0);
            let c2 = (p2.0 - (p3.0 - p1.0) / 6.0, p2.1 - (p3.1 - p1.1) / 6.0);
            builder.cubic_to(c1, c2, p2);
        }
    } else {
        for point in &points[1..] {
            builder.line_to(*point);
        }
    }
    let path = builder.detach();
    let mut paint = Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(color.to_skia());
    paint.set_style(Style::Stroke);
    paint.set_stroke_width(width);
    paint.set_stroke_join(aurorix_render::skia_safe::paint::Join::Round);
    canvas.draw_path(&path, &paint);
    canvas.restore();
}

fn dash_h(kit: &CanvasKit<'_>, x0: f32, x1: f32, y: f32, style: DashStyle) {
    let mut x = x0;
    while x < x1 {
        let xe = (x + style.dash.len).min(x1);
        let rect = Rect::from_ltrb(px(x), px(y), px(xe), px(y + style.thick));
        if rect.width() > 0.0 {
            sketch::fill_round(kit, rect, style.radius, style.color);
        }
        x += style.dash.len + style.dash.gap;
    }
}

fn dash_v(kit: &CanvasKit<'_>, x: f32, y0: f32, y1: f32, style: DashStyle) {
    let mut y = y0;
    while y < y1 {
        let ye = (y + style.dash.len).min(y1);
        let rect = Rect::from_ltrb(px(x), px(y), px(x + style.thick), px(ye));
        if rect.height() > 0.0 {
            sketch::fill_round(kit, rect, style.radius, style.color);
        }
        y += style.dash.len + style.dash.gap;
    }
}

fn dash_rule_1(kit: &CanvasKit<'_>, x0: f32, x1: f32, y: f32, color: Color) {
    dash_h(
        kit,
        x0,
        x1,
        y,
        DashStyle {
            dash: Dash { len: 3.0, gap: 3.0 },
            thick: 1.0,
            radius: 0.0,
            color,
        },
    );
}

fn thousands(value: i64) -> String {
    let sign = if value < 0 { "-" } else { "" };
    format!("{sign}{}", sketch::thousands(value.abs()))
}

fn ptt3(value: f64) -> String {
    format!("{value:.3}")
}

fn signed_ptt(value: f64) -> String {
    if value > 0.0 {
        format!("+{}", ptt3(value))
    } else {
        ptt3(value)
    }
}

fn round3(value: f64) -> f64 {
    let rounded = (value * 1e3).round() / 1e3;
    if rounded == 0.0 { 0.0 } else { rounded }
}

pub(super) fn signed_gap(value: f64) -> String {
    let rounded = round3(value);
    if rounded > 0.0 {
        format!("+{}", ptt3(rounded))
    } else {
        ptt3(rounded)
    }
}

pub(super) fn gap_text(metric: BoardMetric, value: f64) -> String {
    match metric {
        BoardMetric::Loss => signed_gap(value),
        BoardMetric::Ptt => ptt3(round3(value).abs()),
    }
}

pub(super) fn diff_ink(name: &str) -> Color {
    let key = name.trim().to_ascii_uppercase();
    match key.as_str() {
        "PST" | "PAST" => Color::rgb(0x4A, 0x6B, 0x85),
        "PRS" | "PRESENT" => Color::rgb(0x4A, 0x6E, 0x5C),
        "FTR" | "FUTURE" => Color::rgb(0x5E, 0x4B, 0x66),
        "ETR" | "ETERNAL" => Color::rgb(0x55, 0x60, 0x6B),
        "BYD" | "BEYOND" => Color::rgb(0x7A, 0x3E, 0x3E),
        "INS" => Color::rgb(0x3E, 0x44, 0x68),
        _ => PROF_TEXT_SECOND,
    }
}

fn cst(seconds: i64) -> chrono::DateTime<chrono::Utc> {
    chrono::DateTime::from_timestamp(seconds.saturating_add(8 * 3600), 0).unwrap_or_default()
}

pub(super) fn fmt_datetime(seconds: i64) -> String {
    cst(seconds).format("%m-%d %H:%M").to_string()
}

fn fmt_month(seconds: i64) -> String {
    cst(seconds).format("%Y-%m").to_string()
}

fn fmt_day(seconds: i64) -> String {
    cst(seconds).format("%m-%d").to_string()
}

pub fn size_of(input: &MeInput) -> (i32, i32) {
    (ME_WIDTH, ME_HEIGHT + (bands_growth(input) * ME_K).round() as i32)
}

const BANDS_ROW_H: f32 = 40.0;

const BANDS_BASE_ROWS: usize = 4;

const BANDS_MAX_ROWS: usize = BANDS_BASE_ROWS + 1;

fn bands_rows(input: &MeInput) -> usize {
    input.bands_ref().len().min(BANDS_MAX_ROWS)
}

fn bands_growth(input: &MeInput) -> f32 {
    let rows = bands_rows(input);
    if rows <= BANDS_BASE_ROWS {
        return 0.0;
    }
    (rows - BANDS_BASE_ROWS) as f32 * BANDS_ROW_H
}

pub fn request(input: &MeInput) -> RenderRequest {
    let (width, height) = size_of(input);
    request_for(width, height)
}

pub fn card(input: MeInput) -> RenderCard {
    let request = request(&input);
    let label = format!(
        "{} {}x{}",
        CardKind::Me.label(),
        request.width,
        request.height
    );
    let cache_key = crate::cards::memo::fingerprint("me", &input);
    RenderCard::new(request, label, move |kit| paint(kit, &input)).with_cache_key(cache_key)
}

pub(super) fn curve_knee(values: &[f64]) -> Option<f64> {
    let n = values.len();
    if n < 5 {
        return None;
    }
    let mut lo = values[0];
    let mut hi = values[0];
    for value in values {
        lo = lo.min(*value);
        hi = hi.max(*value);
    }
    let from = n / 5;
    let mut recent_min = values[from];
    for value in &values[from..] {
        recent_min = recent_min.min(*value);
    }
    if recent_min <= lo + 1e-9 {
        return None;
    }
    if hi - lo > 2.5 * (hi - recent_min).max(0.02) {
        return Some(recent_min);
    }
    None
}

fn curve_clean(value: f64) -> f64 {
    if value.abs() < 1e-9 {
        return 0.0;
    }
    (value * 1e6).round() / 1e6
}

fn curve_tick_text(value: f64, _step: f64) -> String {
    format!("{:.3}", curve_clean(value))
}

fn curve_axis_label(first: i64, last: i64, index: i32, count: i32) -> Option<String> {
    if count < 2 || index < 0 || index >= count {
        return None;
    }
    let span = last - first;
    if span <= 0 {
        return Some(fmt_month(first));
    }
    let at = first + (span as f64 * f64::from(index) / f64::from(count - 1)) as i64;
    if index == 0 || index == count - 1 {
        return Some(fmt_month(at));
    }
    Some(fmt_day(at))
}

fn curve_value_at(points: &[MeCurvePoint], first: i64, span: f64, plot: Area, x: f32) -> f64 {
    if points.is_empty() {
        return 0.0;
    }
    let x_of = |at: i64| -> f32 {
        if span <= 0.0 {
            return plot.x + plot.w / 2.0;
        }
        plot.x + plot.w * ((at - first) as f64 / span) as f32
    };
    if x <= x_of(points[0].at) {
        return points[0].ptt;
    }
    for index in 1..points.len() {
        let x1 = x_of(points[index].at);
        if x > x1 {
            continue;
        }
        let x0 = x_of(points[index - 1].at);
        if x1 <= x0 {
            return points[index].ptt;
        }
        let t = f64::from((x - x0) / (x1 - x0));
        return points[index - 1].ptt + (points[index].ptt - points[index - 1].ptt) * t;
    }
    points[points.len() - 1].ptt
}

pub(super) fn scatter_points(scatter: &MeScatter) -> Vec<ScatterPoint> {
    let mut out: Vec<ScatterPoint> = scatter
        .bins
        .iter()
        .map(|bin| ScatterPoint {
            constant: bin.constant,
            low: bin.low,
            best: bin.high,
            avg: bin.avg,
            count: bin.count,
        })
        .collect();
    out.sort_by(|a, b| a.constant.total_cmp(&b.constant));
    out
}

pub(super) fn scatter_filled(points: &[ScatterPoint]) -> Vec<ScatterPoint> {
    points
        .iter()
        .filter(|point| point.has_data())
        .map(|point| ScatterPoint {
            constant: point.constant,
            low: point.low.min(point.best),
            best: point.best,
            avg: point.avg,
            count: point.count,
        })
        .collect()
}

fn scatter_clean(value: f64) -> f64 {
    if value.abs() < 1e-6 {
        return 0.0;
    }
    (value * 1000.0).round() / 1000.0
}

pub(super) fn scatter_domain(points: &[ScatterPoint], ability: Option<f64>) -> (f64, f64) {
    if points.is_empty() {
        return (0.0, 1.0);
    }
    let mut end = points[points.len() - 1].constant;
    let mut start = points[0].constant;
    if let Some(ability) = ability {
        for point in points {
            if point.constant >= ability - 3.2 - 1e-9 {
                start = point.constant;
                break;
            }
        }
    }
    start = (start * 2.0).floor() / 2.0;
    if end - start > 4.5 {
        start = ((end - 4.5) * 2.0).floor() / 2.0;
    }
    if start > end {
        start = end;
    }
    end = end.max(start);
    (start, end)
}

pub(super) fn scatter_in_range(points: &[ScatterPoint], start: f64) -> Vec<ScatterPoint> {
    points
        .iter()
        .filter(|point| point.constant >= start - 1e-9)
        .map(|point| ScatterPoint {
            constant: point.constant,
            low: point.low,
            best: point.best,
            avg: point.avg,
            count: point.count,
        })
        .collect()
}

pub(super) const SCATTER_SPAN_MIN: f64 = 4.0;

const SCATTER_CAP_W: f32 = 6.0;

const SCATTER_CAP_MIN_H: f32 = 8.0;

const SCATTER_FLOOR_PCT: f64 = 0.1;

const SCATTER_EPS: f64 = 0.02;

fn scatter_snap_lo(value: f64) -> f64 {
    ((value - SCATTER_EPS) * 2.0).floor() / 2.0
}

fn scatter_snap_hi(value: f64) -> f64 {
    ((value + SCATTER_EPS) * 2.0).ceil() / 2.0
}

pub(super) fn scatter_window(points: &[ScatterPoint]) -> (f64, f64) {
    if points.is_empty() {
        return (0.0, 1.0);
    }
    let mut lows: Vec<f64> = points.iter().map(|point| point.low).collect();
    lows.sort_by(|a, b| a.total_cmp(b));
    let mut floor = (lows.len() as f64 * SCATTER_FLOOR_PCT).floor() as usize;
    if lows.len() >= 3 {
        floor = floor.max(1).min(lows.len() - 1);
    }
    let base = lows.get(floor).copied().unwrap_or(lows[0]);
    let top = points
        .iter()
        .map(|point| point.best)
        .fold(f64::MIN, f64::max);
    let mut lo = scatter_snap_lo(base);
    let mut hi = scatter_snap_hi(top);
    if hi - lo < SCATTER_SPAN_MIN {
        let mid = (lo + hi) / 2.0;
        lo = scatter_snap_lo(mid - SCATTER_SPAN_MIN / 2.0);
        hi = scatter_snap_hi(mid + SCATTER_SPAN_MIN / 2.0);
    }
    if hi <= lo {
        hi = lo + SCATTER_SPAN_MIN;
    }
    (lo, hi)
}

fn scatter_step(lo: f64, hi: f64) -> f64 {
    let ladder = [0.02, 0.05, 0.1, 0.25, 0.5, 1.0, 2.0];
    for candidate in ladder {
        let n =
            ((hi - (lo / candidate - 1e-9).ceil() * candidate) / candidate + 1e-9).floor() + 1.0;
        if (4.0..=7.0).contains(&n) {
            return candidate;
        }
    }
    ladder[ladder.len() - 1]
}

fn scatter_ticks(lo: f64, hi: f64) -> Vec<f64> {
    if hi <= lo {
        return Vec::new();
    }
    let step = scatter_step(lo, hi);
    let start = (lo / step - 1e-9).ceil() * step;
    let mut out = Vec::new();
    let mut index = 0.0;
    loop {
        let value = scatter_clean(start + index * step);
        if value > hi + 1e-9 {
            break;
        }
        out.push(value);
        index += 1.0;
    }
    out
}

fn scatter_ptt_ticks(lo: f64, hi: f64) -> Vec<f64> {
    if hi <= lo {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut value = lo.ceil();
    while value <= hi + 1e-9 {
        out.push(scatter_clean(value));
        value += 1.0;
    }
    if out.len() < 2 {
        return scatter_ticks(lo, hi);
    }
    out
}

fn scatter_domain_ticks(start: f64, end: f64) -> Vec<f64> {
    if end < start {
        return Vec::new();
    }
    let step = 0.5;
    let first = (start / step - 1e-9).ceil() * step;
    let mut out = Vec::new();
    let mut value = first;
    while value <= end + 1e-9 {
        out.push(scatter_clean(value));
        value += step;
    }
    out
}

fn band_totals(bands: &[&MeBand]) -> (i32, i32) {
    let mut played = 0;
    let mut total = 0;
    for band in bands {
        played += band.played.max(0);
        total += band.total.max(0);
    }
    (played, total)
}

fn head_parts(input: &MeInput) -> (String, String) {
    let (played, total) = band_totals(&input.bands_ref());
    let head = if total > 0 {
        format!("记录 {played} / {total}")
    } else if played > 0 {
        format!("记录 {played}")
    } else {
        String::new()
    };
    let tail = match curve_last(input) {
        Some(last) => format!("  ·  更新于 {}", fmt_datetime(last)),
        None => String::new(),
    };
    (head, tail)
}

fn curve_first(input: &MeInput) -> Option<i64> {
    let curve = input.curve.as_ref()?;
    curve
        .first
        .or_else(|| curve.points.first().map(|point| point.at))
}

fn curve_last(input: &MeInput) -> Option<i64> {
    let curve = input.curve.as_ref()?;
    curve
        .last
        .or_else(|| curve.points.last().map(|point| point.at))
}

fn curve_pill_segments(input: &MeInput) -> Vec<String> {
    let curve = match input.curve_ref() {
        Some(curve) => curve,
        None => return Vec::new(),
    };
    let mut parts: Vec<String> = Vec::new();
    if let Some(value) = curve.recent7 {
        parts.push(format!("7天 {}", signed_ptt(value)));
    }
    if let Some(value) = curve.recent30 {
        parts.push(format!("30天 {}", signed_ptt(value)));
    }
    let peek = if curve.peak > 0.0 {
        format!("峰值 {}", ptt3(curve.peak))
    } else {
        String::new()
    };
    let head = parts.join("  ·  ");
    match (head.is_empty(), peek.is_empty()) {
        (true, true) => Vec::new(),
        (true, false) => vec![peek],
        (false, true) => vec![head],
        (false, false) => vec![head, String::from("  ·  "), peek],
    }
}

pub(super) fn bands_note(input: &MeInput) -> String {
    let bands = input.bands_ref();
    if bands.is_empty() {
        return String::new();
    }
    let (played_ls, total_ls) = band_main_loss(&bands);
    format!(
        "PM中小P总量 {}  ·  主难已玩总LS {:.3}  ·  主难全曲总LS {:.3}",
        sketch::thousands(input.pm_small_p.max(0)),
        played_ls,
        total_ls
    )
}

pub(super) fn band_main_loss(bands: &[&MeBand]) -> (f64, f64) {
    let mut played = 0.0;
    let mut total = 0.0;
    for band in bands {
        if !band.counts_loss() {
            continue;
        }
        played += band.loss_played.max(0.0);
        total += band.loss_total.max(0.0);
    }
    (played, total)
}

pub(super) fn band_loss_text(band: &MeBand) -> String {
    if !band.counts_loss() {
        return String::from("NONE / NONE");
    }
    if band.played.max(0) == 0 {
        return format!("NONE / {:.3}", band.loss_total.max(0.0));
    }
    format!(
        "{:.3} / {:.3}",
        band.loss_played.max(0.0),
        band.loss_total.max(0.0)
    )
}

fn changes_note(input: &MeInput) -> String {
    let changes = input.changes_ref();
    if changes.is_empty() {
        return String::new();
    }
    let mut parts: Vec<String> = Vec::new();
    if let Some(curve) = input.curve.as_ref() {
        if let Some(records) = curve.records30 {
            parts.push(format!("近 30 天新增 {records} 张"));
        }
    }
    parts.push(format!("显示最新 {} 条", changes.len().min(6)));
    parts.join("  ·  ")
}

pub(super) fn gap_to_prev(board: &MeBoard) -> Option<f64> {
    board.gap.or_else(|| gap_from_rows(board))
}

fn gap_from_rows(board: &MeBoard) -> Option<f64> {
    let rows = &board.rows;
    let me_index = rows.iter().position(|row| row.me)?;
    let mine = &rows[me_index];
    let value = |row: &MeBoardRow| match board.metric {
        BoardMetric::Loss => row.loss,
        BoardMetric::Ptt => row.ptt,
    };
    let mine_value = value(mine)?;
    if mine.rank <= 1 {
        return None;
    }
    let mut prev: Option<usize> = None;
    for (index, row) in rows.iter().enumerate() {
        if index == me_index || row.me || row.rank <= 0 || row.rank >= mine.rank {
            continue;
        }
        match prev {
            Some(candidate) if row.rank <= rows[candidate].rank => {}
            _ => prev = Some(index),
        }
    }
    let prev = prev?;
    Some(mine_value - value(&rows[prev])?)
}

pub(super) fn board_note(board: &MeBoard) -> String {
    if board.empty() {
        return String::new();
    }
    let mut parts = vec![format!("共 {} 人上榜", board.total)];
    if let Some(delta) = gap_to_prev(board) {
        parts.push(match board.metric {
            BoardMetric::Loss => {
                let sign = if delta < 0.0 { "-" } else { "+" };
                format!("距上一位 {sign}{:.3}", delta.abs())
            }
            BoardMetric::Ptt => format!("距上一位 PTT {:.3}", round3(delta).abs()),
        });
    }
    parts.join("  ·  ")
}

pub(super) fn board_title(metric: BoardMetric) -> &'static str {
    match metric {
        BoardMetric::Loss => "全站排行",
        BoardMetric::Ptt => "全站 PTT 排行",
    }
}

pub(super) fn gap_label(metric: BoardMetric) -> &'static str {
    match metric {
        BoardMetric::Loss => "GAP",
        BoardMetric::Ptt => "PTT GAP",
    }
}

pub(super) const BOARD_FIT: usize = 15;

pub(super) const BOARD_SPLIT: usize = 12;

pub(super) fn board_list_layout(board: &MeBoard) -> bool {
    for row in &board.rows {
        if row.me && row.rank > 0 {
            return row.rank <= BOARD_FIT as i32;
        }
    }
    true
}

fn pad_board_cells(out: &[MeBoardRow], rows: &[MeBoardRow], target: usize) -> Vec<MeBoardRow> {
    let mut out: Vec<MeBoardRow> = out.to_vec();
    for row in rows {
        if out.len() >= target {
            break;
        }
        if row.rank <= 0 {
            continue;
        }
        if let Some(last) = out.last() {
            if row.rank <= last.rank {
                continue;
            }
        }
        out.push(row.clone());
    }
    out
}

pub(super) fn board_cells(board: &MeBoard) -> Vec<MeBoardRow> {
    const TOP: usize = BOARD_SPLIT;
    const LIST: usize = BOARD_FIT;
    const CELLS: usize = BOARD_SPLIT + 2;
    if board.rows.is_empty() {
        return Vec::new();
    }
    let mut rows: Vec<MeBoardRow> = Vec::new();
    for row in &board.rows {
        if let Some(last) = rows.last() {
            if row.rank > 0 && last.rank == row.rank && last.name == row.name {
                if row.me && !last.me {
                    let index = rows.len() - 1;
                    rows[index] = row.clone();
                }
                continue;
            }
        }
        rows.push(row.clone());
    }
    let mut head: Vec<MeBoardRow> = Vec::new();
    let mut me_at: Option<usize> = None;
    for (index, row) in rows.iter().enumerate() {
        if row.me && me_at.is_none() {
            me_at = Some(index);
        }
        if head.len() < LIST && row.rank > 0 && row.rank <= LIST as i32 {
            head.push(row.clone());
        }
    }
    if board_list_layout(board) {
        return pad_board_cells(&head, &rows, LIST);
    }
    if head.len() > TOP {
        head.truncate(TOP);
    }
    let me_index = match me_at {
        Some(index) => index,
        None => return pad_board_cells(&head, &rows, CELLS),
    };
    let mine = rows[me_index].clone();
    let mut above: Option<usize> = None;
    let mut below: Option<usize> = None;
    for (index, row) in rows.iter().enumerate() {
        if row.me || row.rank <= 0 || row.rank <= TOP as i32 {
            continue;
        }
        if row.rank < mine.rank {
            match above {
                Some(candidate) if row.rank <= rows[candidate].rank => {}
                _ => above = Some(index),
            }
            continue;
        }
        match below {
            Some(candidate) if row.rank >= rows[candidate].rank => {}
            _ => below = Some(index),
        }
    }
    let mut out = head;
    match (above, below) {
        (Some(index), _) => {
            out.push(rows[index].clone());
            out.push(mine);
        }
        (None, Some(index)) => {
            out.push(mine);
            out.push(rows[index].clone());
        }
        (None, None) => out.push(mine),
    }
    pad_board_cells(&out, &rows, CELLS)
}

const BANDS_COL_X: [f32; 6] = [232.0, 280.0, 328.0, 376.0, 424.0, 472.0];

const BANDS_COL_LABEL: [&str; 6] = ["记录", "通关", "PM", "FR", "EX+", "EX"];

const BANDS_LOSS_X: f32 = 512.0;

fn bands_row_at(index: usize) -> Area {
    Area::new(56.0, 414.0 + index as f32 * BANDS_ROW_H, 598.0, 32.0)
}

fn profile_backdrop(kit: &CanvasKit<'_>, input: &MeInput) {
    kit.fill_rect(
        Rect::from_xywh(
            0.0,
            0.0,
            ME_WIDTH as f32,
            ME_HEIGHT as f32 + bands_growth(input),
        ),
        PROF_PAPER,
    );
}

fn profile_top_bar(kit: &CanvasKit<'_>) {
    let x0 = px(40.0);
    let x1 = px(1360.0);
    let y = px(105.0);
    let thick = px(2.0);
    kit.fill_rect(Rect::from_xywh(x0, y, x1 - x0, thick), PROF_INK_RULE);
    let hair_y = y + thick + px(3.0);
    kit.fill_rect(Rect::from_xywh(x0, hair_y, x1 - x0, px(1.0)), PROF_RULE);
}

fn profile_header(kit: &CanvasKit<'_>, input: &MeInput) {
    sketch::text(
        kit,
        &prof_display(32.0, PROF_TEXT_PRIMARY),
        "PLAYER PROFILE",
        px(60.0),
        px(66.0),
        PROF_TEXT_PRIMARY,
    );
    let (head, tail) = head_parts(input);
    let mut x = px(60.0);
    let baseline = px(94.0);
    if !head.is_empty() {
        let style = prof_display(13.0, PROF_ACCENT);
        let width = sketch::text(kit, &style, &head, x, baseline, PROF_ACCENT);
        x += width;
    }
    if tail.is_empty() {
        return;
    }
    if head.is_empty() {
        x = px(60.0);
    }
    sketch::text(
        kit,
        &prof_text(13.0, PROF_TEXT_SECOND),
        &tail,
        x,
        baseline,
        PROF_TEXT_SECOND,
    );
}

fn profile_card(kit: &CanvasKit<'_>, card: Area) {
    kit.rrect_fill(card.rect_d(), 0.0, PROF_BG);
    kit.fill_rect(band(card.x, card.y, card.x1(), card.y + 2.0), PROF_INK_RULE);
}

fn profile_card_head(kit: &CanvasKit<'_>, card: Area, number: i32, title: &str) {
    let num_text = format!("{number:02}");
    let num_style = prof_number(11.0, PROF_TEXT_MUTED);
    let num_x = card.x + 20.0;
    let num_base = card.y + 32.0;
    let num_width = sketch::text(
        kit,
        &num_style,
        &num_text,
        px(num_x),
        px(num_base),
        PROF_TEXT_MUTED,
    );
    let slash_style = prof_text(11.0, PROF_TEXT_MUTED);
    let slash_x = num_x + num_width / ME_K + 6.0;
    let slash_width = sketch::text(
        kit,
        &slash_style,
        "/",
        px(slash_x),
        px(num_base),
        PROF_TEXT_MUTED,
    );
    let title_x = slash_x + slash_width / ME_K + 6.0;
    sketch::text(
        kit,
        &prof_display(16.0, PROF_TEXT_PRIMARY),
        title,
        px(title_x),
        px(card.y + 32.0),
        PROF_TEXT_PRIMARY,
    );
    let rule_y = px(card.y + 42.0);
    kit.fill_rect(
        Rect::from_xywh(px(card.x), rule_y, px(card.x1()) - px(card.x), px(1.0)),
        PROF_RULE_SOFT,
    );
}

fn profile_card_note(kit: &CanvasKit<'_>, card: Area, baseline: f32, note: &str, color: Color) {
    if note.is_empty() {
        return;
    }
    sketch::text_right(
        kit,
        &prof_display(11.0, color),
        note,
        px(card.x1() - 20.0),
        px(baseline),
        color,
    );
}

fn profile_empty_note(kit: &CanvasKit<'_>, text: &str, x: f32, baseline: f32) {
    if text.is_empty() {
        return;
    }
    sketch::text(
        kit,
        &prof_text(11.0, PROF_TEXT_MUTED),
        text,
        px(x),
        px(baseline),
        PROF_TEXT_MUTED,
    );
}

fn profile_curve_pill(kit: &CanvasKit<'_>, input: &MeInput) {
    let segments = curve_pill_segments(input);
    if segments.is_empty() {
        return;
    }
    let style = prof_display(11.0, PROF_ACCENT_DARK);
    let mut total = 0.0;
    for segment in &segments {
        total += sketch::text_width(kit, &style, segment) / ME_K;
    }
    let x1 = 650.0;
    let x0 = x1 - (total + 2.0 * 14.0);
    kit.rrect_fill(band(x0, 122.0, x1, 146.0), 0.0, PROF_PILL);
    let mut x = x0 + 14.0;
    let baseline = px(122.0 + 12.0 + 11.0 * 0.36);
    for segment in &segments {
        let width = sketch::text(kit, &style, segment, px(x), baseline, PROF_ACCENT_DARK);
        x += width / ME_K;
    }
}

fn profile_curve_card(kit: &CanvasKit<'_>, input: &MeInput) {
    let card = Area::new(40.0, 114.0, 630.0, 216.0);
    profile_card(kit, card);
    profile_card_head(kit, card, 1, "成长曲线");
    profile_curve_pill(kit, input);

    let plot = Area::new(60.0, 170.0, 550.0, 125.0);
    let curve = match input.curve_ref() {
        Some(curve) => curve,
        None => {
            profile_empty_note(
                kit,
                "还没有历史 —— 日结每天记一次, 几天后这里就有曲线了",
                plot.x,
                plot.y + plot.h / 2.0,
            );
            return;
        }
    };
    let first = curve_first(input).unwrap_or(curve.points[0].at);
    let last = curve_last(input).unwrap_or(curve.points[curve.points.len() - 1].at);
    let span = (last - first) as f64;
    let values: Vec<f64> = curve.points.iter().map(|point| point.ptt).collect();
    let scale = CurveScale::build(&values);
    let y_of = |value: f64| -> f32 { scale.y(value, plot.y, plot.y1()) };

    let mut points: Vec<(f32, f32)> = Vec::new();
    let mut column = plot.x as i32;
    while column <= plot.x1() as i32 {
        let value = curve_value_at(&curve.points, first, span, plot, column as f32);
        points.push((px(column as f32), px(y_of(value))));
        column += 1;
    }

    let mut dots: Vec<(f32, f32)> = curve
        .points
        .iter()
        .map(|point| {
            let x = if span <= 0.0 {
                plot.x + plot.w / 2.0
            } else {
                plot.x + plot.w * ((point.at - first) as f64 / span) as f32
            };
            (x, y_of(point.ptt))
        })
        .collect();
    dots.sort_by(|left, right| left.0.total_cmp(&right.0));
    let line_points: Vec<(f32, f32)> = dots.iter().map(|(x, y)| (px(*x), px(*y))).collect();

    let bottom = px(plot.y1());
    for (x, y) in &points {
        let top = y.round();
        if bottom <= top {
            continue;
        }
        kit.fill_rect(
            Rect::from_xywh(x.round(), top, px(1.0), bottom - top),
            PROF_AREA_INK,
        );
    }

    let segments = 4;
    let grid_step = if scale.hi > scale.lo {
        (scale.hi - scale.lo) / f64::from(segments)
    } else {
        0.0
    };
    let tick_style = prof_number(10.0, PROF_TEXT_MUTED);
    for index in 0..=segments {
        let y = plot.y + (plot.y1() - plot.y) * index as f32 / segments as f32;
        let value = scale.value_at(y, plot.y, plot.y1());
        kit.fill_rect(
            Rect::from_xywh(
                px(plot.x) + px(12.0),
                px(y),
                px(plot.x1()) - px(12.0) - (px(plot.x) + px(12.0)),
                px(1.0),
            ),
            PROF_HAIRLINE,
        );
        sketch::text_right(
            kit,
            &tick_style,
            &curve_tick_text(value, grid_step),
            px(650.0),
            px(y + 10.0 * 0.36),
            PROF_TEXT_MUTED,
        );
    }

    let date_style = prof_number(10.0, PROF_TEXT_MUTED);
    for index in 0..5 {
        let label = match curve_axis_label(first, last, index, 5) {
            Some(label) => label,
            None => continue,
        };
        let x = plot.x + plot.w * index as f32 / 4.0;
        let baseline = px(312.0);
        match index {
            0 => {
                sketch::text(
                    kit,
                    &date_style,
                    &label,
                    px(plot.x),
                    baseline,
                    PROF_TEXT_MUTED,
                );
            }
            4 => {
                sketch::text_right(
                    kit,
                    &date_style,
                    &label,
                    px(plot.x1()),
                    baseline,
                    PROF_TEXT_MUTED,
                );
            }
            _ => {
                sketch::text_center(kit, &date_style, &label, px(x), baseline, PROF_TEXT_MUTED);
            }
        }
    }

    let clip = Rect::from_xywh(
        px(plot.x) - px(2.0),
        px(plot.y) - px(2.0),
        px(plot.x1()) + px(2.0) - (px(plot.x) - px(2.0)),
        px(plot.y1()) + px(2.0) - (px(plot.y) - px(2.0)),
    );
    stroke_curve(kit, line_points.as_slice(), 2.0 * ME_K, PROF_ACCENT, clip, false);
    let mut peak_position: Option<(f32, f32)> = None;
    if curve.peak > 0.0 {
        if let Some(peak_at) = curve.peak_at {
            let x = if span <= 0.0 {
                plot.x + plot.w / 2.0
            } else {
                plot.x + plot.w * ((peak_at - first) as f64 / span) as f32
            };
            peak_position = Some((x, y_of(curve.peak)));
        }
    }
    let last_point = curve.points[curve.points.len() - 1];
    let lx = if span <= 0.0 {
        plot.x + plot.w / 2.0
    } else {
        plot.x + plot.w * ((last_point.at - first) as f64 / span) as f32
    };
    let ly = y_of(last_point.ptt);
    let overlaps = match peak_position {
        Some((peak_x, peak_y)) => (lx - peak_x).abs() < 0.6 && (ly - peak_y).abs() < 0.6,
        None => false,
    };
    if !overlaps {
        sketch::fill_round(
            kit,
            band(lx - 3.0, ly - 3.0, lx + 3.0, ly + 3.0),
            3.0 * ME_K,
            PROF_ACCENT,
        );
    }
    if let Some((peak_x, peak_y)) = peak_position {
        sketch::diamond(kit, px(peak_x), px(peak_y), 5.0 * ME_K, PROF_ACCENT);
    }
}

fn bands_legend(kit: &CanvasKit<'_>, baseline: f32) {
    let items = [
        ("PM", PROF_BAR_PM),
        ("FR", PROF_BAR_FR),
        ("通关", PROF_BAR_CLEAR),
        ("未通", PROF_BAR_PLAYED),
    ];
    let mut x = 56.0;
    let style = prof_text(11.0, PROF_TEXT_SECOND);
    let center_y = baseline - 11.0 * 0.36;
    for (label, ink) in items {
        let side = 7.0;
        kit.fill_rect(
            band(x, center_y - side / 2.0, x + side, center_y + side / 2.0),
            ink,
        );
        x += side + 5.0;
        let width = sketch::text(kit, &style, label, px(x), px(baseline), PROF_TEXT_SECOND);
        x += width / ME_K + 14.0;
    }
}

fn bands_table(kit: &CanvasKit<'_>, rows: usize) {
    let first = bands_row_at(0);
    let x0 = px(first.x);
    let x1 = px(first.x1());
    let mut ys = vec![px(408.0)];
    for index in 0..rows {
        ys.push(px(bands_row_at(index).y1()));
    }
    for y in ys {
        kit.fill_rect(Rect::from_xywh(x0, y, x1 - x0, px(1.0)), PROF_HAIRLINE);
    }
}

fn bands_played(kit: &CanvasKit<'_>, center_x: f32, baseline: f32, band_data: &MeBand) {
    let played = band_data.played.max(0).to_string();
    let head_style = prof_number(12.0, PROF_TEXT_PRIMARY);
    let tail = if band_data.total > 0 {
        format!("/{}", band_data.total)
    } else {
        String::new()
    };
    let tail_style = prof_number(10.0, PROF_TEXT_MUTED);
    let head_width = sketch::text_width(kit, &head_style, &played) / ME_K;
    let tail_width = if tail.is_empty() {
        0.0
    } else {
        sketch::text_width(kit, &tail_style, &tail) / ME_K
    };
    let x = center_x - (head_width + tail_width) / 2.0;
    sketch::text(
        kit,
        &head_style,
        &played,
        px(x),
        px(baseline),
        PROF_TEXT_PRIMARY,
    );
    if tail.is_empty() {
        return;
    }
    sketch::text(
        kit,
        &tail_style,
        &tail,
        px(x + head_width),
        px(baseline),
        PROF_TEXT_MUTED,
    );
}

fn band_bar(kit: &CanvasKit<'_>, bar: Area, band_data: &MeBand) {
    kit.fill_rect(bar.rect_d(), PROF_GROOVE);
    let total = band_data.total.max(0);
    if total <= 0 {
        return;
    }
    let pm = band_data.pm.max(0).min(total);
    let fc = band_data.full_combo.max(pm).min(total);
    let cleared = band_data.cleared.max(fc).min(total);
    let played = band_data.played.max(cleared).min(total);
    let segments = [
        (pm, PROF_BAR_PM),
        (fc - pm, PROF_BAR_FR),
        (cleared - fc, PROF_BAR_CLEAR),
        (played - cleared, PROF_BAR_PLAYED),
    ];
    let mut x = bar.x;
    for (weight, ink) in segments {
        if weight <= 0 {
            continue;
        }
        let width = bar.w * weight as f32 / total as f32;
        let rect = band(x, bar.y, x + width, bar.y1());
        if rect.width() > 0.0 {
            kit.fill_rect(rect, ink);
        }
        x += width;
    }
}

fn band_row(kit: &CanvasKit<'_>, row: Area, band_data: &MeBand) {
    let chip = Area::new(64.0, row.y + 7.0, 38.0, 18.0);
    kit.fill_rect(chip.rect_d(), diff_ink(&band_data.name));
    sketch::text_center(
        kit,
        &prof_display(10.0, PROF_WHITE),
        &band_data.name,
        px(chip.x + chip.w / 2.0),
        px(chip.y + chip.h / 2.0 + 10.0 * 0.36),
        PROF_WHITE,
    );
    band_bar(kit, Area::new(120.0, row.y + 12.0, 86.0, 8.0), band_data);

    let baseline = row.y + 21.0;
    bands_played(kit, BANDS_COL_X[0], baseline, band_data);
    let values: [i32; 5] = [
        band_data.cleared.max(0),
        band_data.pm.max(0),
        band_data.full_combo.max(0),
        band_data.ex_plus.max(0),
        band_data.ex.max(0),
    ];
    for (index, value) in values.iter().enumerate() {
        sketch::text_center(
            kit,
            &prof_text(12.0, PROF_TEXT_SECOND),
            &value.to_string(),
            px(BANDS_COL_X[index + 1]),
            px(baseline),
            PROF_TEXT_SECOND,
        );
    }
    let ink = if band_data.counts_loss() {
        PROF_TEXT_PRIMARY
    } else {
        PROF_TEXT_MUTED
    };
    sketch::text(
        kit,
        &prof_number(10.0, ink),
        &band_loss_text(band_data),
        px(BANDS_LOSS_X),
        px(baseline),
        ink,
    );
}

fn profile_bands_card(kit: &CanvasKit<'_>, input: &MeInput) {
    let rows = bands_rows(input);
    let card = Area::new(40.0, 346.0, 630.0, 236.0 + bands_growth(input));
    profile_card(kit, card);
    profile_card_head(kit, card, 2, "完成度");
    profile_card_note(kit, card, 377.0, &bands_note(input), PROF_TEXT_SECOND);
    bands_legend(kit, 402.0);
    for (index, label) in BANDS_COL_LABEL.iter().enumerate() {
        sketch::text_center(
            kit,
            &prof_display(11.0, PROF_TEXT_MUTED),
            label,
            px(BANDS_COL_X[index]),
            px(402.0),
            PROF_TEXT_MUTED,
        );
    }
    sketch::text(
        kit,
        &prof_display(11.0, PROF_TEXT_MUTED),
        "已游玩失分 / 总失分数",
        px(BANDS_LOSS_X),
        px(402.0),
        PROF_TEXT_MUTED,
    );
    let bands = input.bands_ref();
    if bands.is_empty() {
        profile_empty_note(
            kit,
            "还没有成绩 —— 打过一局的难度档会出现在这里",
            56.0,
            432.0,
        );
        return;
    }
    for (index, band_data) in bands.into_iter().take(rows).enumerate() {
        band_row(kit, bands_row_at(index), band_data);
    }
    bands_table(kit, rows);
}

fn change_cell_at(index: usize, growth: f32) -> Area {
    let column = (index % 2) as f32;
    let row = (index / 2) as f32;
    Area::new(60.0 + column * 300.0, 646.0 + growth + row * 68.0, 290.0, 60.0)
}

pub(super) fn change_note(change: &MeChange) -> String {
    let mut note = String::from("NEW RECORD");
    if let Some(old) = change.old_score {
        note = format!("from {}", sketch::thousands(old));
    }
    if let Some(at) = change.at {
        note.push_str("  ·  ");
        note.push_str(&fmt_datetime(at));
    }
    note
}

fn profile_change_cell(kit: &CanvasKit<'_>, cell: Area, change: &MeChange) {
    hair(kit, cell, PROF_RULE);

    let thumb = Area::new(cell.x + 4.0, cell.y + 4.0, 52.0, 52.0);
    match change.jacket.as_deref().filter(|key| !key.is_empty()) {
        Some(key) => {
            if kit.draw_asset_cover(key, thumb.rect_d(), 0.0).is_err() {
                kit.fill_rect(thumb.rect_d(), PROF_SUB_CARD_ICE);
            }
        }
        None => {
            kit.fill_rect(thumb.rect_d(), PROF_SUB_CARD_ICE);
        }
    }
    hair(kit, thumb, PROF_RULE);

    if !change.diff.is_empty() {
        let bar_x = px(cell.x) + px(1.0);
        kit.fill_rect(
            Rect::from_xywh(
                bar_x,
                px(cell.y) + px(1.0),
                px(3.0),
                px(cell.y1()) - px(1.0) - (px(cell.y) + px(1.0)),
            ),
            diff_ink(&change.diff),
        );
    }

    let info_x = cell.x + 64.0;
    if !change.title.is_empty() {
        let style = prof_display(13.0, PROF_TEXT_PRIMARY);
        let text = sketch::ellipsize(kit, &style, &change.title, px(137.0));
        sketch::text(
            kit,
            &style,
            &text,
            px(info_x),
            px(cell.y + 20.0),
            PROF_TEXT_PRIMARY,
        );
    }

    let line2 = cell.y + 37.0;
    let mut x = info_x;
    if !change.diff.is_empty() {
        let style = prof_display(11.0, diff_ink(&change.diff));
        let width = sketch::text(
            kit,
            &style,
            &change.diff,
            px(x),
            px(line2),
            diff_ink(&change.diff),
        );
        x += width / ME_K;
    }
    sketch::text(
        kit,
        &prof_number(12.0, PROF_TEXT_PRIMARY),
        &format!("  {}", sketch::thousands(change.new_score)),
        px(x),
        px(line2),
        PROF_TEXT_PRIMARY,
    );

    let note = change_note(change);
    let note_style = prof_number(10.0, PROF_TEXT_SECOND);
    let note_text = sketch::ellipsize(kit, &note_style, &note, px(cell.w - 72.0));
    sketch::text(
        kit,
        &note_style,
        &note_text,
        px(info_x),
        px(cell.y + 51.0),
        PROF_TEXT_SECOND,
    );

    let right = cell.x1() - 8.0;
    match change.old_score {
        None => {
            let stamp = Area::new(right - 46.0, cell.y + (60.0 - 18.0) / 2.0, 46.0, 18.0);
            hair(kit, stamp, PROF_WINE);
            sketch::text_center(
                kit,
                &prof_display(12.0, PROF_WINE),
                "NEW",
                px(stamp.x + stamp.w / 2.0),
                px(stamp.y + stamp.h / 2.0 + 12.0 * 0.36),
                PROF_WINE,
            );
        }
        Some(old) => {
            let delta = change.new_score - old;
            sketch::text_right(
                kit,
                &prof_number(12.0, PROF_GAIN),
                &thousands(delta),
                px(right),
                px(cell.y + 36.0),
                PROF_GAIN,
            );
        }
    }
}

fn profile_changes_card(kit: &CanvasKit<'_>, input: &MeInput) {
    let growth = bands_growth(input);
    let card = Area::new(40.0, 598.0 + growth, 630.0, 262.0);
    profile_card(kit, card);
    profile_card_head(kit, card, 3, "最近变化");
    profile_card_note(
        kit,
        card,
        card.y + 32.0,
        &changes_note(input),
        PROF_TEXT_SECOND,
    );
    let changes = input.changes_ref();
    if changes.is_empty() {
        profile_empty_note(
            kit,
            "还没有记录到变化 —— 再打一局、分数或评级比上次高, 这里就会长出一格",
            60.0,
            708.0 + growth,
        );
        return;
    }
    for (index, change) in changes.iter().take(6).enumerate() {
        profile_change_cell(kit, change_cell_at(index, growth), change);
    }
}

fn scatter_legend_label(kit: &CanvasKit<'_>, x_right: f32, baseline: f32, text: &str) -> f32 {
    let style = prof_display(11.0, PROF_TEXT_SECOND);
    let width = sketch::text_width(kit, &style, text) / ME_K;
    sketch::text_right(
        kit,
        &style,
        text,
        px(x_right),
        px(baseline),
        PROF_TEXT_SECOND,
    );
    x_right - width
}

fn profile_scatter_legend(kit: &CanvasKit<'_>, card: Area) {
    let baseline = card.y + 32.0;
    let mid = baseline - 11.0 * 0.36;
    let mut x = card.x1() - 20.0;

    x = scatter_legend_label(kit, x, baseline, "成绩区间");
    x -= 6.0;
    kit.rrect_fill(
        band(x - SCATTER_CAP_W, baseline - 13.0, x, baseline - 1.0),
        px(SCATTER_CAP_W / 2.0),
        PROF_CAPSULE,
    );
    x -= SCATTER_CAP_W + 4.0 + 14.0;

    x = scatter_legend_label(kit, x, baseline, "定数最高");
    x -= 5.0;
    sketch::diamond(kit, px(x - 3.5), px(mid), 4.0 * ME_K, PROF_ACCENT_DARK);

    let style = prof_display(11.0, PROF_TEXT_SECOND);
    let axis = "横轴 定数 / 纵轴 单曲 PTT";
    sketch::text_right(
        kit,
        &style,
        axis,
        px(x - 16.0),
        px(baseline),
        PROF_TEXT_MUTED,
    );
}

fn scatter_tag_width(kit: &CanvasKit<'_>, text: &str) -> f32 {
    let style = prof_display(10.0, PROF_ACCENT_DARK);
    sketch::text_width(kit, &style, text) / ME_K + 10.0
}

pub(super) fn scatter_tag_clear(anchors: &[(f32, f32)], x: f32, y: f32, width: f32) -> bool {
    !anchors.iter().any(|(anchor_x, anchor_y)| {
        *anchor_y >= y - 4.0
            && *anchor_y <= y + 22.0
            && *anchor_x >= x - 5.0
            && *anchor_x <= x + width + 5.0
    })
}

fn scatter_tag(kit: &CanvasKit<'_>, x: f32, y: f32, text: &str) {
    let style = prof_display(10.0, PROF_ACCENT_DARK);
    let width = sketch::text_width(kit, &style, text) / ME_K;
    kit.rrect_fill(band(x, y, x + width + 10.0, y + 18.0), 0.0, PROF_PILL);
    sketch::text(
        kit,
        &style,
        text,
        px(x + 5.0),
        px(y + 18.0 - 5.0),
        PROF_ACCENT_DARK,
    );
}

fn scatter_tag_right(kit: &CanvasKit<'_>, x_right: f32, y: f32, text: &str) {
    let style = prof_display(10.0, PROF_ACCENT_DARK);
    let width = sketch::text_width(kit, &style, text) / ME_K + 10.0;
    scatter_tag(kit, x_right - width, y, text);
}

fn profile_scatter_card(kit: &CanvasKit<'_>, input: &MeInput) {
    let card = Area::new(686.0, 114.0, 674.0, 300.0);
    profile_card(kit, card);
    profile_card_head(kit, card, 4, "单曲 PTT 分布");
    profile_scatter_legend(kit, card);

    let plot = Area::new(716.0, 175.0, 584.0, 200.0);
    let scatter = match input.scatter_ref() {
        Some(scatter) => scatter,
        None => {
            profile_empty_note(
                kit,
                "还没有算得出单曲 PTT 的成绩",
                plot.x,
                plot.y + plot.h / 2.0,
            );
            return;
        }
    };
    let all = scatter_points(scatter);
    let has_ability = scatter.ability.is_some();
    let (start, end) = scatter_domain(&all, scatter.ability);
    let points = scatter_in_range(&all, start);
    if points.is_empty() {
        profile_empty_note(
            kit,
            "还没有算得出单曲 PTT 的成绩",
            plot.x,
            plot.y + plot.h / 2.0,
        );
        return;
    }
    let data_left = plot.x + 6.0;
    let data_right = plot.x1() - 6.0;
    let filled = scatter_filled(&points);
    let basis: &[ScatterPoint] = if filled.is_empty() { &points } else { &filled };
    let (lo, hi) = scatter_window(basis);
    let x_of = |constant: f64| -> f32 {
        if end <= start {
            return (data_left + data_right) / 2.0;
        }
        data_left + (data_right - data_left) * ((constant - start) / (end - start)) as f32
    };
    let y_of = |value: f64| -> f32 {
        if hi <= lo {
            return plot.y1();
        }
        let mapped = plot.y1() - (plot.y1() - plot.y) * ((value - lo) / (hi - lo)) as f32;
        mapped.max(plot.y).min(plot.y1())
    };

    let tick_style = prof_number(10.0, PROF_TEXT_MUTED);
    for value in scatter_ptt_ticks(lo, hi) {
        let y = y_of(value);
        dash_rule_1(kit, plot.x + 12.0, plot.x1() - 12.0, y, PROF_HAIRLINE);
        sketch::text_right(
            kit,
            &tick_style,
            &ptt3(value),
            px(1335.0),
            px(y + 10.0 * 0.36),
            PROF_TEXT_MUTED,
        );
    }
    for constant in scatter_domain_ticks(start, end) {
        sketch::text_center(
            kit,
            &tick_style,
            &format!("{constant:.1}"),
            px(x_of(constant)),
            px(392.0),
            PROF_TEXT_MUTED,
        );
    }

    let mut anchors: Vec<(f32, f32)> = Vec::new();
    for point in basis {
        let x = x_of(point.constant);
        let mean = y_of(point.avg);
        let top = y_of(point.best)
            .min(plot.y1() - SCATTER_CAP_MIN_H)
            .max(plot.y);
        let bottom = y_of(point.low)
            .max(top + SCATTER_CAP_MIN_H)
            .min(plot.y1());
        anchors.push((x, top));
        anchors.push((x, mean));
        kit.rrect_fill(
            band(
                x - SCATTER_CAP_W / 2.0,
                top,
                x + SCATTER_CAP_W / 2.0,
                bottom,
            ),
            px(SCATTER_CAP_W / 2.0),
            PROF_CAPSULE,
        );
        sketch::diamond(kit, px(x), px(top), 4.0 * ME_K, PROF_ACCENT_DARK);
    }

    if let Some(avg) = scatter.avg_ptt {
        if avg > lo && avg < hi {
            let y = y_of(avg);
            dash_h(
                kit,
                plot.x,
                plot.x1(),
                y,
                DashStyle {
                    dash: Dash { len: 6.0, gap: 4.0 },
                    thick: 1.5,
                    radius: 1.5 / 2.0 * ME_K,
                    color: PROF_DASH_INK,
                },
            );
            let text = format!("均值 {}", ptt3(avg));
            let width = scatter_tag_width(kit, &text);
            let right = plot.x1() - 2.0;
            let left = plot.x + 2.0;
            let tag_y = (y - 18.0 - 4.0).max(plot.y + 1.0);
            if scatter_tag_clear(&anchors, right - width, tag_y, width)
                || !scatter_tag_clear(&anchors, left, tag_y, width)
            {
                scatter_tag_right(kit, right, tag_y, &text);
            } else {
                scatter_tag(kit, left, tag_y, &text);
            }
        }
    }
    if has_ability {
        if let Some(ability) = scatter.ability {
            if ability > start && ability < end {
                let x = x_of(ability);
                dash_v(
                    kit,
                    x,
                    plot.y,
                    432.0,
                    DashStyle {
                        dash: Dash { len: 6.0, gap: 4.0 },
                        thick: 1.5,
                        radius: 1.5 / 2.0 * ME_K,
                        color: PROF_DASH_INK,
                    },
                );
                let text = format!("能力定数 {}", ptt3(ability));
                let width = scatter_tag_width(kit, &text);
                let mut tag_x = x + 6.0;
                if tag_x + width > plot.x1() - 2.0 {
                    tag_x = (x - 6.0 - width).max(plot.x + 2.0);
                }
                scatter_tag(kit, tag_x, plot.y + 2.0, &text);
            }
        }
    }
}

const BOARD_GRID_TOP: f32 = 480.0;

const BOARD_NAME_SHIFT: f32 = 17.0;

const BOARD_ROW_H: f32 = 68.0;

const BOARD_GRID_ROWS: usize = 4;

fn board_row_h(growth: f32) -> f32 {
    BOARD_ROW_H + growth / BOARD_GRID_ROWS as f32
}

fn board_grid_bottom(growth: f32) -> f32 {
    BOARD_GRID_TOP + BOARD_GRID_ROWS as f32 * board_row_h(growth)
}

fn board_cell_at(index: usize, growth: f32) -> Area {
    const COLS: usize = 3;
    let grid = BOARD_GRID_ROWS * COLS;
    if index >= grid {
        let shift = (index - grid).min(1) as f32;
        let y = board_grid_bottom(growth) + 12.0;
        return Area::new(706.0 + shift * 211.0, y, 211.0, BOARD_ROW_H);
    }
    let column = (index % COLS) as f32;
    let row = (index / COLS) as f32;
    let h = board_row_h(growth);
    Area::new(706.0 + column * 211.0, BOARD_GRID_TOP + row * h, 211.0, h)
}

fn board_list_cell_at(index: usize, growth: f32) -> Area {
    let column = (index % 3) as f32;
    let row = (index / 3) as f32;
    let h = board_row_h(growth);
    Area::new(706.0 + column * 211.0, BOARD_GRID_TOP + row * h, 211.0, h)
}

fn board_grid(kit: &CanvasKit<'_>, rows: usize, growth: f32) {
    let x0 = px(706.0);
    let x1 = px(706.0 + 211.0 * 3.0);
    let h = board_row_h(growth);
    for row in 1..=rows {
        let y = px(BOARD_GRID_TOP + row as f32 * h);
        kit.fill_rect(
            Rect::from_xywh(x0, y - px(1.0), x1 - x0, px(1.0)),
            PROF_HAIRLINE,
        );
    }
}

fn board_rule(kit: &CanvasKit<'_>, growth: f32) {
    let y = px(board_grid_bottom(growth) + 6.0);
    let soft = Color::new(0x2C, 0x2A, 0x27, 0xB4);
    let mut x: f32 = 706.0;
    while x < 1339.0 {
        let xe = (x + 7.0).min(1339.0);
        let width = px(xe) - px(x);
        kit.fill_rect(Rect::from_xywh(px(x), y, width, px(1.0)), PROF_INK_RULE);
        kit.fill_rect(
            Rect::from_xywh(px(x), y + px(1.0), width, (px(1.0) / 2.0).max(1.0)),
            soft,
        );
        x += 12.0;
    }
}

fn draw_avatar_plain(kit: &CanvasKit<'_>, cx: f32, cy: f32, radius: f32, spec: AvatarSpec<'_>) {
    let mut badge = crate::cards::widgets::PlayerBadge::new("");
    badge.avatar = spec.avatar.map(str::to_string);
    badge.ptt = spec.ptt.filter(|value| *value > 0.0);
    badge.frame = spec.frame;
    badge.global_rank = spec.global_rank;
    let _ = spec.accent;
    crate::cards::player::paint_badge_avatar(kit, &badge, spec.frame, spec.with_digits, cx, cy, radius);
}

fn board_cell(kit: &CanvasKit<'_>, cell: Area, entry: &MeBoardRow, foot: bool) {
    let center_y = cell.y + cell.h / 2.0;
    let baseline = center_y + 5.0;
    if entry.me && entry.rank > 0 {
        let bottom = px(cell.y1()) - px(1.0);
        kit.fill_rect(
            Rect::from_xywh(
                px(cell.x),
                px(cell.y),
                px(cell.x1()) - px(cell.x),
                bottom - px(cell.y),
            ),
            PROF_SELF_ROW,
        );
        kit.fill_rect(
            Rect::from_xywh(px(cell.x), px(cell.y), px(3.0), bottom - px(cell.y)),
            PROF_WINE,
        );
    }
    if foot {
        hair(kit, cell, PROF_RULE);
    }
    let rank_ink = if entry.rank > 0 && entry.rank <= 3 {
        PROF_ACCENT
    } else {
        PROF_TEXT_SECOND
    };
    let rank = if entry.rank > 0 {
        format!("#{}", entry.rank)
    } else {
        String::from("—")
    };
    let rank_size = if entry.rank >= 100 { 11.0 } else { 13.0 };
    sketch::text_right(
        kit,
        &prof_mono(rank_size, rank_ink),
        &rank,
        px(cell.x + 42.0),
        px(baseline),
        rank_ink,
    );
    draw_avatar_plain(
        kit,
        px(cell.x + 66.0),
        px(center_y),
        px(18.0),
        AvatarSpec {
            avatar: entry.avatar.as_deref(),
            ptt: entry.ptt,
            frame: entry.rating_frame,
            accent: entry.rating_accent,
            global_rank: entry.global_rank,
            with_digits: true,
        },
    );
    let style = prof_display(13.0, PROF_TEXT_PRIMARY);
    let name = if entry.name.is_empty() {
        String::from("—")
    } else {
        entry.name.clone()
    };
    let wing = match entry.global_rank {
        Some(rank) if rank > 0 => BOARD_NAME_SHIFT,
        _ => 0.0,
    };
    let text = sketch::ellipsize(kit, &style, &name, px(106.0 - wing));
    sketch::text(
        kit,
        &style,
        &text,
        px(cell.x + 96.0 + wing),
        px(center_y + 5.0),
        PROF_TEXT_PRIMARY,
    );
}

fn board_gap(kit: &CanvasKit<'_>, board: &MeBoard, growth: f32) {
    let cell = Area::new(1128.0, board_grid_bottom(growth) + 12.0, 211.0, BOARD_ROW_H);
    hair(kit, cell, PROF_RULE);
    let x = cell.x + 14.0;

    let label_style = prof_text(9.0, PROF_TEXT_MUTED);
    let label = gap_label(board.metric);
    let gap_label_width = sketch::text_width(kit, &label_style, label) / ME_K;
    sketch::text(
        kit,
        &label_style,
        label,
        px(x),
        px(cell.y + 28.0),
        PROF_TEXT_MUTED,
    );
    let gap_value = match gap_to_prev(board) {
        Some(delta) => gap_text(board.metric, delta),
        None => String::from("—"),
    };
    sketch::text(
        kit,
        &prof_mono(13.0, PROF_WINE),
        &gap_value,
        px(x + gap_label_width + 8.0),
        px(cell.y + 28.0),
        PROF_WINE,
    );

    let rank_text = board
        .rows
        .iter()
        .find(|row| row.me && row.rank > 0)
        .map(|row| format!("#{}", row.rank))
        .unwrap_or_else(|| String::from("—"));
    let rank_label_width = sketch::text_width(kit, &label_style, "CURRENT RANK") / ME_K;
    sketch::text(
        kit,
        &label_style,
        "CURRENT RANK",
        px(x),
        px(cell.y + 50.0),
        PROF_TEXT_MUTED,
    );
    sketch::text(
        kit,
        &prof_mono(12.0, PROF_TEXT_PRIMARY),
        &rank_text,
        px(x + rank_label_width + 8.0),
        px(cell.y + 50.0),
        PROF_TEXT_PRIMARY,
    );
}

fn profile_board_card(kit: &CanvasKit<'_>, input: &MeInput) {
    let growth = bands_growth(input);
    let card = Area::new(686.0, 430.0, 674.0, 430.0 + growth);
    profile_card(kit, card);
    let metric = input
        .board_ref()
        .map_or_else(|| BoardMetric::of(input.region), |board| board.metric);
    profile_card_head(kit, card, 5, board_title(metric));
    let board = match input.board_ref() {
        Some(board) => board,
        None => {
            profile_card_note(kit, card, card.y + 32.0, "", PROF_TEXT_SECOND);
            profile_empty_note(kit, "榜单还没有数据", 706.0, 542.0);
            return;
        }
    };
    profile_card_note(
        kit,
        card,
        card.y + 32.0,
        &board_note(board),
        PROF_TEXT_SECOND,
    );
    let cells = board_cells(board);
    if cells.is_empty() {
        profile_empty_note(kit, "榜单还没有数据", 706.0, 542.0);
        return;
    }
    if board_list_layout(board) {
        let mut rows = cells.len().div_ceil(3);
        rows = rows.clamp(1, 5);
        board_grid(kit, rows, growth);
        for (index, entry) in cells.iter().take(BOARD_FIT).enumerate() {
            board_cell(kit, board_list_cell_at(index, growth), entry, false);
        }
        return;
    }
    board_grid(kit, 4, growth);
    if cells.len() > BOARD_SPLIT {
        board_rule(kit, growth);
    }
    for (index, entry) in cells.iter().take(BOARD_SPLIT + 2).enumerate() {
        board_cell(
            kit,
            board_cell_at(index, growth),
            entry,
            index >= BOARD_SPLIT,
        );
    }
    if cells.len() > BOARD_SPLIT {
        board_gap(kit, board, growth);
    }
}

fn profile_footer(kit: &CanvasKit<'_>, input: &MeInput) {
    sketch::text(
        kit,
        &prof_display(11.0, PROF_TEXT_SECOND),
        "GENERATED BY OKAMIKKO",
        px(40.0),
        px(886.0 + bands_growth(input)),
        PROF_TEXT_SECOND,
    );
}

fn profile_player(kit: &CanvasKit<'_>, input: &MeInput) {
    let block = player::Block::new(&input.badge, 1360.0 * ME_K, 66.99 * ME_K)
        .with_left(72.0 * ME_K)
        .with_scale(ME_K)
        .without_shadow()
        .with_rating(input.rating_frame, input.rating_accent);
    player::paint(kit, &block);
}

fn profile_top_cards_rule(kit: &CanvasKit<'_>) {
    kit.fill_rect(band(40.0, 114.0, 1360.0, 116.0), PROF_INK_RULE);
}

pub fn paint(kit: &CanvasKit<'_>, input: &MeInput) {
    profile_backdrop(kit, input);
    profile_top_bar(kit);
    profile_top_cards_rule(kit);
    profile_header(kit, input);
    profile_curve_card(kit, input);
    profile_bands_card(kit, input);
    profile_changes_card(kit, input);
    profile_scatter_card(kit, input);
    profile_board_card(kit, input);
    profile_footer(kit, input);
    profile_player(kit, input);
}
