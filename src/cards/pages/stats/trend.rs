use super::*;

use chrono::Datelike;

use aurorix_plugin::RenderCard;
use aurorix_render::{CanvasKit, Color, RenderRequest};
use aurorix_render::skia_safe::PathBuilder;
use aurorix_render::skia_safe::Rect;
use aurorix_render::skia_safe::BlendMode;
use crate::cards::{CardKind, player, sketch};

pub const TREND_WIDTH: i32 = 1080;

pub(super) const PROFILE_AXIS_GUTTER: f32 = 104.0 * 0.75 * K;

pub(super) const TREND_CURVE_H: f32 = 700.0 * 0.75 * K;

const TREND_BLOCK_GAP: f32 = 42.0 * 0.75 * K;

const TREND_PLOT_PAD_TOP: f32 = 96.0;

const TREND_PLOT_PAD_BOTTOM: f32 = 34.0;

const TREND_STROKE_W: f32 = 2.0;

const TREND_HALO_W: f32 = 1.0;

const TREND_HALO_DY: f32 = 1.0;

const TREND_NODE_R: f32 = 5.0;

const TREND_NODE_GLOW_R: f32 = 9.5;

const TREND_AXIS_SIZE: f32 = SIZE_XS;

const TREND_AXIS_LABEL_GAP: f32 = 30.0 * 0.75 * K;

const TREND_TIME_SIZE: f32 = SIZE_XS * 0.86;

const TREND_LABEL_NEAR_GAP: f32 = 10.0;

const TREND_LABEL_END_GAP: f32 = 26.0;

const TREND_VALUE_SIZE: f32 = SIZE_XS * 0.92;

const TREND_PEAK_GAP: f32 = 48.0 * 0.75 * K;

const TREND_TICK_CAP: usize = 64;

const TREND_CHIP_H: f32 = 26.0 * 0.75 * K;

const TREND_CHIP_PAD: f32 = 9.0 * 0.75 * K;

const TREND_CHIP_SEAM: f32 = 5.0 * 0.75 * K;

const TREND_CHIP_REACH: f32 = TREND_NODE_GLOW_R + 4.0;

const CURVE_MIN_SPAN: f64 = 0.005;

const CURVE_VIEW_PAD: f64 = 0.09;

const CURVE_TICKS_MIN: usize = 4;

const CURVE_TICKS_MAX: usize = 6;

const CURVE_STEP_LADDER: [f64; 11] = [
    0.002, 0.005, 0.01, 0.02, 0.025, 0.05, 0.1, 0.2, 0.25, 0.5, 1.0,
];

const CURVE_STEP_FLOOR: f64 = 1e-6;

const CURVE_FLAT_EPS: f64 = 1e-9;

const CURVE_FLAT_SPAN: f64 = 0.12;

const CURVE_INK: Color = Color::new(0x3A, 0x33, 0x71, 0xFF);

const CURVE_HALO: Color = Color::new(0xFF, 0xFF, 0xFF, 0x8C);

const TREND_RULE: Color = Color::new(0xDC, 0xDE, 0xE6, 0xFF);

const TREND_RULE_CURRENT: Color = Color::new(0xB9, 0xBD, 0xCB, 0xFF);

const TREND_RULE_FAINT: Color = Color::new(0xE2, 0xE4, 0xEA, 0xFF);

const CURVE_AXIS_INK: Color = Color::new(0x6E, 0x6A, 0x80, 0xFF);
const CURVE_GHOST_INK: Color = Color::new(0x5A, 0x4F, 0x6A, 0xA6);

const TREND_BAND_INK: Color = Color::new(0x4A, 0x3E, 0x96, 0xFF);

const TREND_BAND_PEAK_A: u8 = 0x42;

const TREND_BAND_BASE_A: u8 = 0x00;

const TREND_BOUND_ON: f32 = 14.0;

const TREND_BOUND_OFF: f32 = 8.0;

const TREND_YEAR_SPAN: i64 = 180 * TREND_MINUTE_PER_DAY;

const TREND_SAMPLE_LIMIT: usize = 220;

const TREND_SAMPLE_TARGET: usize = 140;

const TREND_SHAPE_SCALE: f32 = 2.0;

const TREND_SHAPE_PAD: f32 = 8.0;

fn curve_clean(value: f64) -> f64 {
    if value.abs() < 1e-9 {
        return 0.0;
    }
    (value * 1e6).round() / 1e6
}

fn curve_ticks(view_min: f64, view_max: f64, step: f64) -> Vec<f64> {
    let mut out: Vec<f64> = Vec::with_capacity(8);
    let first = (view_min / step - 1e-9).ceil() as i64;
    let last = (view_max / step + 1e-9).floor() as i64;
    let mut index = first;
    while index <= last && out.len() <= 16 {
        out.push(curve_clean(index as f64 * step));
        index += 1;
    }
    out
}

fn curve_step(view_min: f64, view_max: f64) -> f64 {
    for step in CURVE_STEP_LADDER {
        let count = curve_ticks(view_min, view_max, step).len();
        if (CURVE_TICKS_MIN..=CURVE_TICKS_MAX).contains(&count) {
            return step;
        }
    }
    let finest_count = curve_ticks(view_min, view_max, CURVE_STEP_LADDER[0]).len();
    if finest_count < CURVE_TICKS_MIN {
        let mut step = CURVE_STEP_LADDER[0];
        let mut count = finest_count;
        while count < CURVE_TICKS_MIN && step > CURVE_STEP_FLOOR {
            step *= 0.5;
            count = curve_ticks(view_min, view_max, step).len();
        }
        return step;
    }
    let mut step = CURVE_STEP_LADDER[CURVE_STEP_LADDER.len() - 1];
    let mut count = curve_ticks(view_min, view_max, step).len();
    while count > CURVE_TICKS_MAX {
        step *= 2.0;
        count = curve_ticks(view_min, view_max, step).len();
    }
    step
}

pub(super) fn build_curve_scale(points: &[TrendPoint]) -> CurveScale {
    if points.is_empty() {
        return CurveScale::default();
    }
    let mut y_min = points[0].value;
    let mut y_max = y_min;
    for point in points {
        y_min = y_min.min(point.value);
        y_max = y_max.max(point.value);
    }
    if y_max - y_min < CURVE_FLAT_EPS {
        let half = CURVE_FLAT_SPAN * 0.5;
        let view_min = curve_clean(y_min - half);
        let view_max = curve_clean(y_max + half);
        return CurveScale {
            lo: view_min,
            hi: view_max,
            ticks: curve_ticks(view_min, view_max, curve_step(view_min, view_max)),
        };
    }
    let span = (y_max - y_min).max(CURVE_MIN_SPAN);
    let view_min = curve_clean(y_min - span * CURVE_VIEW_PAD);
    let view_max = curve_clean(y_max + span * CURVE_VIEW_PAD);
    let ticks = curve_ticks(view_min, view_max, curve_step(view_min, view_max));
    CurveScale {
        lo: view_min,
        hi: view_max,
        ticks,
    }
}

pub(super) fn trend_plan() -> TrendPlan {
    let top = player_bottom(compact_center_y()) + COMPACT_GRID_GAP + TREND_BLOCK_GAP;
    let plot = area(MARGIN_X, top, LEDGER_W - 2.0 * MARGIN_X, TREND_CURVE_H);
    let last_bottom = plot.bottom() + PANEL_PAD_BOTTOM + PANEL_FOOT_GAP;
    TrendPlan {
        height: last_bottom + PANEL_FOOT_TAIL,
        last_bottom,
        plot,
    }
}

pub fn trend_size(_input: &TrendInput) -> (i32, i32) {
    (TREND_WIDTH, clamp_height(trend_plan().height))
}

pub fn trend_request(input: &TrendInput) -> RenderRequest {
    let (width, height) = trend_size(input);
    request_for(width, height).with_scale(1.5)
}

pub fn trend_card(input: TrendInput) -> RenderCard {
    let request = trend_request(&input);
    let label = format!(
        "{} {}x{}",
        CardKind::Trend.label(),
        request.width,
        request.height
    );
    let cache_key = crate::cards::memo::fingerprint("trend", &input);
    RenderCard::new(request, label, move |kit| paint_trend(kit, &input)).with_cache_key(cache_key)
}

const TREND_AXIS_TEXT_DY: f32 = 24.0 * 0.75 * K;

pub(super) const TREND_LOCAL_OFFSET_MIN: i64 = 480;

const TREND_MINUTE_PER_HOUR: i64 = 60;

pub(super) const TREND_MINUTE_PER_DAY: i64 = 1440;

const TREND_SECONDS_PER_MINUTE: i64 = 60;

const TREND_SECONDS_PER_DAY: i64 = 86_400;

pub(super) const TREND_HOUR_SPAN: i64 = 48 * TREND_MINUTE_PER_HOUR;

pub(super) fn trend_domain(points: &[TrendPoint]) -> Option<TrendDomain> {
    if points.is_empty() || !points.iter().all(|point| point.stamped() && point.minute > 0) {
        return None;
    }
    let mut lo = points[0].minute;
    let mut hi = lo;
    for point in points {
        lo = lo.min(point.minute);
        hi = hi.max(point.minute);
    }
    Some(TrendDomain { lo, hi })
}

pub(super) fn trend_time_xs(points: &[TrendPoint], domain: &TrendDomain, left: f32, right: f32) -> Vec<f32> {
    points
        .iter()
        .map(|point| domain.x_of(point.minute, left, right))
        .collect()
}

pub(super) fn trend_index_xs(points: &[TrendPoint], left: f32, right: f32) -> Vec<f32> {
    let count = points.len();
    if count == 0 {
        return Vec::new();
    }
    if count == 1 {
        return vec![left];
    }
    let width = right - left;
    (0..count)
        .map(|index| left + width * index as f32 / (count as f32 - 1.0))
        .collect()
}

pub(super) fn trend_local_date(minute: i64) -> Option<chrono::NaiveDate> {
    let days = (minute + TREND_LOCAL_OFFSET_MIN).div_euclid(TREND_MINUTE_PER_DAY);
    let seconds = days * TREND_SECONDS_PER_DAY - TREND_LOCAL_OFFSET_MIN * TREND_SECONDS_PER_MINUTE;
    chrono::DateTime::from_timestamp(seconds, 0)
        .map(|at| at.with_timezone(&crate::commands::beijing()).date_naive())
}

fn trend_clock_text(minute: i64) -> String {
    let local = minute + TREND_LOCAL_OFFSET_MIN;
    let hours = local.rem_euclid(TREND_MINUTE_PER_DAY) / TREND_MINUTE_PER_HOUR;
    let minutes = local.rem_euclid(TREND_MINUTE_PER_HOUR);
    format!("{hours:02}:{minutes:02}")
}

fn trend_day_text(date: chrono::NaiveDate) -> String {
    date.format("%m-%d").to_string()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TrendAxisMode {
    Hour,
    Day,
    Month,
}

fn trend_month_index(date: chrono::NaiveDate) -> i32 {
    date.year() * 12 + date.month0() as i32
}

fn trend_month_date(index: i32) -> Option<chrono::NaiveDate> {
    chrono::NaiveDate::from_ymd_opt(index.div_euclid(12), index.rem_euclid(12) as u32 + 1, 1)
}

fn trend_month_minute(date: chrono::NaiveDate) -> i64 {
    date.and_hms_opt(0, 0, 0)
        .map(|at| at.and_utc().timestamp() / TREND_SECONDS_PER_MINUTE)
        .unwrap_or(0)
        - TREND_LOCAL_OFFSET_MIN
}

fn trend_axis_mode(span: i64) -> TrendAxisMode {
    if span > TREND_YEAR_SPAN {
        return TrendAxisMode::Month;
    }
    if span <= TREND_HOUR_SPAN {
        return TrendAxisMode::Hour;
    }
    TrendAxisMode::Day
}

fn trend_axis_text(minute: i64, mode: TrendAxisMode) -> String {
    match mode {
        TrendAxisMode::Month => match trend_local_date(minute) {
            Some(date) => date.format("%y-%m").to_string(),
            None => String::new(),
        },
        TrendAxisMode::Day => match trend_local_date(minute) {
            Some(date) => trend_day_text(date),
            None => String::new(),
        },
        TrendAxisMode::Hour => match trend_local_date(minute) {
            Some(date) => format!("{} {}", trend_day_text(date), trend_clock_text(minute)),
            None => String::new(),
        },
    }
}

fn trend_stamp_text(point: &TrendPoint) -> String {
    if point.minute > 0 {
        return trend_axis_text(point.minute, TrendAxisMode::Hour);
    }
    let date = point.date.trim();
    if date.is_empty() {
        return String::new();
    }
    let day = match date.len() >= 10 {
        true => date[date.len() - 5..].to_string(),
        false => date.to_string(),
    };
    let clock = point.time.trim();
    match clock.len() >= 5 {
        true => format!("{day} {}", &clock[..5]),
        false => day,
    }
}

fn aligned_ticks(lo: i64, hi: i64, period: i64) -> Vec<i64> {
    let period = period.max(1);
    let local_lo = lo + TREND_LOCAL_OFFSET_MIN;
    let mut local = local_lo.div_euclid(period) * period;
    if local < local_lo {
        local += period;
    }
    let local_hi = hi + TREND_LOCAL_OFFSET_MIN;
    let mut out: Vec<i64> = Vec::with_capacity(8);
    while local <= local_hi && out.len() < TREND_TICK_CAP {
        out.push(local - TREND_LOCAL_OFFSET_MIN);
        local += period;
    }
    out
}

fn pick_ticks(lo: i64, hi: i64, period: i64, max_labels: usize) -> Vec<i64> {
    let limit = max_labels.max(2) as i64;
    let span = (hi - lo).max(1);
    let mut unit = (span / (period * limit)).max(1);
    loop {
        let ticks = aligned_ticks(lo, hi, period * unit);
        if ticks.len() <= max_labels.max(2) || unit > 4096 {
            return ticks;
        }
        unit += 1;
    }
}

fn trend_legacy_label(
    points: &[TrendPoint],
    xs: &[f32],
    index: usize,
    measure: &impl Fn(&str, f32) -> f32,
) -> TrendXLabel {
    let point = &points[index];
    let text = match point.label.trim().is_empty() {
        true => format!("#{}", index + 1),
        false => point.label.clone(),
    };
    let half = measure(text.as_str(), 1.0) / 2.0;
    let x = xs[index];
    TrendXLabel {
        text,
        x,
        left: x - half,
        right: x + half,
    }
}

fn stroke_shifted(kit: &CanvasKit<'_>, points: &[(f32, f32)], dy: f32, width: f32, color: Color) {
    let shifted: Vec<(f32, f32)> = points.iter().map(|(x, y)| (*x, y + dy)).collect();
    stroke_path(kit, &shifted, width, color);
}

fn stroke_path(kit: &CanvasKit<'_>, points: &[(f32, f32)], width: f32, color: Color) {
    if points.len() < 2 {
        if let Some(point) = points.first() {
            kit.circle(*point, width / 2.0, color);
        }
        return;
    }
    let mut builder = PathBuilder::new();
    builder.move_to(points[0]);
    for point in &points[1..] {
        builder.line_to(*point);
    }
    let path = builder.detach();
    let mut paint = aurorix_render::skia_safe::Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(color.to_skia());
    paint.set_style(aurorix_render::skia_safe::paint::Style::Stroke);
    paint.set_stroke_width(width.max(0.5));
    paint.set_stroke_join(aurorix_render::skia_safe::paint::Join::Round);
    kit.canvas().draw_path(&path, &paint);
}

fn stroke_ring(kit: &CanvasKit<'_>, center: (f32, f32), radius: f32, thick: f32, color: Color) {
    let mut paint = aurorix_render::skia_safe::Paint::default();
    paint.set_anti_alias(true);
    paint.set_color(color.to_skia());
    paint.set_style(aurorix_render::skia_safe::paint::Style::Stroke);
    paint.set_stroke_width(thick.max(0.5));
    kit.canvas().draw_circle(center, radius.max(0.5), &paint);
}

pub(super) fn trend_label_indices(count: usize) -> Vec<usize> {
    const MAX_LABELS: usize = 8;
    if count == 0 {
        return Vec::new();
    }
    if count <= MAX_LABELS {
        return (0..count).collect();
    }
    (0..MAX_LABELS)
        .map(|slot| slot * (count - 1) / (MAX_LABELS - 1))
        .collect()
}

fn signed_curve(value: f64) -> String {
    if value > 0.0 {
        format!("+{value:.3}")
    } else if value < 0.0 {
        format!("−{:.3}", -value)
    } else {
        String::from("±0.000")
    }
}

fn trend_head_note(input: &TrendInput) -> String {
    let mut parts: Vec<String> = Vec::new();
    if let Some(rank) = input.rank {
        parts.push(match input.rank_total {
            Some(total) => format!("全站 #{} / {}", thousands(rank), thousands(total)),
            None => format!("全站 #{}", thousands(rank)),
        });
    }
    if let Some(span) = &input.span {
        parts.push(span.clone());
    }
    parts.join(" · ")
}

fn dashed_rule(kit: &CanvasKit<'_>, left: f32, right: f32, y: f32, thick: f32, color: Color) {
    let mut x = left;
    while x < right {
        let end = (x + TREND_BOUND_ON).min(right);
        kit.fill_rect(area(x, y, end - x, thick), color);
        x += TREND_BOUND_ON + TREND_BOUND_OFF;
    }
}

fn trend_bound_line(kit: &CanvasKit<'_>, left: f32, right: f32, y: f32, current: bool) {
    if current {
        kit.fill_rect(area(left, y, (right - left).max(0.0), 1.5), TREND_RULE_CURRENT);
        return;
    }
    dashed_rule(kit, left, right, y, 1.0, TREND_RULE);
}

fn lttb_indices(xs: &[f32], points: &[TrendPoint], target: usize) -> Vec<usize> {
    let count = points.len().min(xs.len());
    if count <= target || target < 3 {
        return (0..count).collect();
    }
    let bucket = (count - 2) as f64 / (target - 2) as f64;
    let mut keep: Vec<usize> = Vec::with_capacity(target + 4);
    keep.push(0);
    let mut anchor = 0usize;
    for slot in 0..target - 2 {
        let from = (slot as f64 * bucket).floor() as usize + 1;
        if from >= count - 1 {
            break;
        }
        let to = (((slot + 1) as f64 * bucket).floor() as usize + 1).min(count - 1);
        let next_from = to;
        let next_to = (((slot + 2) as f64 * bucket).floor() as usize + 1).min(count);
        let next_to = next_to.max(next_from + 1).min(count);
        let mut avg_x = 0.0;
        let mut avg_y = 0.0;
        for index in next_from..next_to {
            avg_x += xs[index] as f64;
            avg_y += points[index].value;
        }
        let share = (next_to - next_from).max(1) as f64;
        avg_x /= share;
        avg_y /= share;
        let anchor_x = xs[anchor] as f64;
        let anchor_y = points[anchor].value;
        let mut best = from;
        let mut best_area = -1.0;
        for index in from..to.max(from + 1) {
            if index >= count - 1 {
                break;
            }
            let area = ((anchor_x - avg_x) * (points[index].value - anchor_y)
                - (anchor_x - xs[index] as f64) * (avg_y - anchor_y))
                .abs();
            if area > best_area {
                best_area = area;
                best = index;
            }
        }
        keep.push(best);
        anchor = best;
    }
    keep.push(count - 1);
    let mut lowest = 0usize;
    let mut highest = 0usize;
    for (index, point) in points.iter().take(count).enumerate() {
        if point.value < points[lowest].value {
            lowest = index;
        }
        if point.value > points[highest].value {
            highest = index;
        }
    }
    keep.push(lowest);
    keep.push(highest);
    keep.sort_unstable();
    keep.dedup();
    keep
}

pub(super) fn trend_draw_nodes(nodes: &[(f32, f32)], xs: &[f32], points: &[TrendPoint]) -> Vec<(f32, f32)> {
    if points.len() <= TREND_SAMPLE_LIMIT {
        return nodes.to_vec();
    }
    lttb_indices(xs, points, TREND_SAMPLE_TARGET)
        .into_iter()
        .filter_map(|index| nodes.get(index).copied())
        .collect()
}
fn paint_node(kit: &CanvasKit<'_>, center: (f32, f32), radius: f32, glow: bool) {
    if glow {
        kit.circle(center, radius * 2.4, with_alpha(Color::new(0xFF, 0xFF, 0xFF, 0xFF), 0x30));
    }
    kit.circle(center, radius + 1.6, Color::new(0xFF, 0xFF, 0xFF, 0xF0));
    stroke_ring(kit, center, radius + 0.8, 1.4, CURVE_INK);
    kit.circle(center, radius * 0.42, CURVE_INK);
}

fn band_gradient() -> aurorix_render::Gradient {
    sketch::gradient_stops(&[
        (0.0, with_alpha(TREND_BAND_INK, TREND_BAND_PEAK_A)),
        (1.0, with_alpha(TREND_BAND_INK, TREND_BAND_BASE_A)),
    ])
}

fn paint_band(kit: &CanvasKit<'_>, nodes: &[(f32, f32)], band_rect: Rect, bottom_y: f32) {
    let (Some(&first), Some(&last)) = (nodes.first(), nodes.last()) else {
        return;
    };
    let mut builder = PathBuilder::new();
    builder.move_to((first.0, bottom_y));
    for node in nodes {
        builder.line_to(*node);
    }
    builder.line_to((last.0, bottom_y));
    builder.close();
    let path = builder.detach();
    let Ok(shader) = band_gradient().shader(band_rect) else {
        return;
    };
    kit.layer(band_rect, 1.0, BlendMode::SrcOver, |inner| {
        let mut paint = aurorix_render::skia_safe::Paint::default();
        paint.set_anti_alias(true);
        paint.set_shader(shader);
        inner.canvas().draw_path(&path, &paint);
    });
}

fn paint_single(
    kit: &CanvasKit<'_>,
    nodes: &[(f32, f32)],
    value: &str,
    left: f32,
    right: f32,
    bottom_y: f32,
) {
    let Some(&(_, y)) = nodes.first() else {
        return;
    };
    let cx = left + (right - left).max(0.0) / 2.0;
    dashed_rule(kit, left, right, y, 1.0, TREND_RULE_CURRENT);
    paint_node(kit, (cx, y), TREND_NODE_R * 1.35, true);
    paint_anchor_label(
        kit,
        (cx, y),
        value,
        "",
        true,
        AnchorAlign::Center,
        TREND_LABEL_NEAR_GAP,
        left,
        right,
    );
    let hint = "首个基线点 · 有变化后这里自动画出曲线";
    let hint_style = font_text(TREND_AXIS_SIZE * 0.96, CURVE_GHOST_INK);
    let hint_y = (y + 32.0).min(bottom_y - 12.0);
    let hint_w = sketch::text_width(kit, &hint_style, hint);
    sketch::fill_round(
        kit,
        area(
            cx - hint_w * 0.5 - 8.0,
            hint_y - TREND_AXIS_SIZE * 0.92,
            hint_w + 16.0,
            TREND_AXIS_SIZE * 1.42,
        ),
        3.0,
        Color::new(0xFF, 0xFF, 0xFF, 0xF0),
    );
    sketch::text_center(kit, &hint_style, hint, cx, hint_y, CURVE_GHOST_INK);
}

#[derive(Clone, Copy, PartialEq)]
enum AnchorAlign {
    Center,
    Right,
}

fn paint_anchor_label(
    kit: &CanvasKit<'_>,
    node: (f32, f32),
    value: &str,
    stamp: &str,
    above: bool,
    align: AnchorAlign,
    gap: f32,
    left: f32,
    right: f32,
) {
    let value_style = font_number(TREND_VALUE_SIZE * 1.16, CURVE_INK);
    let stamp_style = font_text(TREND_TIME_SIZE, CURVE_GHOST_INK);
    let vw = sketch::text_width(kit, &value_style, value);
    let sw = match stamp.is_empty() {
        true => 0.0,
        false => sketch::text_width(kit, &stamp_style, stamp),
    };
    let inner = match stamp.is_empty() {
        true => vw,
        false => vw + TREND_CHIP_SEAM * 2.0 + sw,
    };
    let pad = TREND_CHIP_PAD * 1.3;
    let w = inner + pad * 2.0;
    let h = TREND_CHIP_H * 1.4;
    let x = match align {
        AnchorAlign::Center => node.0 - w * 0.5,
        AnchorAlign::Right => node.0 - w + pad * 0.5,
    }
    .clamp(left, (right - w).max(left));
    let reach = gap.max(TREND_CHIP_REACH);
    let top = match above {
        true => node.1 - reach - h,
        false => node.1 + reach,
    };
    paint_node(kit, node, 3.2, false);
    let rect = area(x, top, w, h);
    sketch::fill_round(kit, rect, 4.0, Color::new(0xFF, 0xFF, 0xFF, 0xF2));
    sketch::stroke_round(kit, rect, 4.0, 1.0, TREND_RULE_CURRENT);
    let base = top + h * 0.5 + TREND_VALUE_SIZE * 1.16 * 0.355;
    sketch::text(kit, &value_style, value, x + pad, base, CURVE_INK);
    if !stamp.is_empty() {
        sketch::text(
            kit,
            &stamp_style,
            stamp,
            x + pad + vw + TREND_CHIP_SEAM * 2.0,
            base,
            CURVE_GHOST_INK,
        );
    }
}

fn paint_anchor_labels(
    kit: &CanvasKit<'_>,
    nodes: &[(f32, f32)],
    points: &[TrendPoint],
    left: f32,
    right: f32,
) {
    if nodes.len() != points.len() || points.len() < 2 {
        return;
    }
    let last = points.len() - 1;
    let mut peak = 0usize;
    for (index, point) in points.iter().enumerate() {
        if point.value > points[peak].value {
            peak = index;
        }
    }
    let window = (nodes.len() / 8).clamp(3, 40).min(last);
    if peak != 0
        && peak != last
        && (nodes[peak].0 - nodes[0].0).abs() >= TREND_PEAK_GAP
        && (nodes[last].0 - nodes[peak].0).abs() >= TREND_PEAK_GAP
    {
        paint_anchor_label(
            kit,
            nodes[peak],
            &format!("{:.3}", points[peak].value),
            &trend_stamp_text(&points[peak]),
            true,
            AnchorAlign::Center,
            TREND_LABEL_NEAR_GAP,
            left,
            right,
        );
    }
    let end_above = points[last].value > points[last - window].value;
    paint_anchor_label(
        kit,
        nodes[last],
        &format!("{:.3}", points[last].value),
        &trend_stamp_text(&points[last]),
        end_above,
        AnchorAlign::Right,
        TREND_LABEL_END_GAP,
        left,
        right,
    );
}

fn draw_axis_labels(
    kit: &CanvasKit<'_>,
    labels: &[TrendXLabel],
    measure: &impl Fn(&str, f32) -> f32,
    width: f32,
    baseline: f32,
) {
    let style = font_number(TREND_AXIS_SIZE, CURVE_AXIS_INK);
    for label in labels {
        if label.text.is_empty() {
            continue;
        }
        let half = measure(label.text.as_str(), 1.0) / 2.0;
        let low = half + 2.0;
        let high = (width - half - 2.0).max(low);
        sketch::text_center(
            kit,
            &style,
            label.text.as_str(),
            label.x.clamp(low, high),
            baseline,
            CURVE_AXIS_INK,
        );
    }
}

const OFFICIAL_BG: &str = "background/background1.jpg";

const OFFICIAL_MARK: &str = "logo/headline-mark.png";

const OFFICIAL_MARK_ASPECT: f32 = 3.113;

const OFFICIAL_MARK_W: f32 = 285.0;

const OFFICIAL_INK: Color = Color::new(0x34, 0x33, 0x3E, 0xFF);

const OFFICIAL_SUB: Color = Color::new(0x44, 0x48, 0x56, 0xFF);

const OFFICIAL_HAIR: Color = Color::new(0xDC, 0xDC, 0xDC, 0xFF);

const OFFICIAL_CARD: Color = Color::new(0xFF, 0xFF, 0xFF, 0xFF);

const OFFICIAL_PAGE: Color = Color::new(0xF6, 0xF5, 0xFA, 0xFF);

const OFFICIAL_GROUND_ALPHA: f32 = 1.0;

const OFFICIAL_GROUND_SIGMA: f32 = 4.0;

const OFFICIAL_GROUND_STRETCH: f32 = 2.2;

const BRAND_INK_A: Color = Color::new(0xB0, 0x1A, 0x6B, 0xFF);

const BRAND_INK_B: Color = Color::new(0x84, 0x2C, 0x8B, 0xFF);

const BRAND_INK_C: Color = Color::new(0x52, 0x40, 0xB0, 0xFF);

const KPI_UP: Color = Color::new(0x3D, 0x95, 0x39, 0xFF);

const KPI_DOWN: Color = Color::new(0xA9, 0x6A, 0x92, 0xFF);

const KPI_VALUE_SIZE: f32 = 34.0 * 0.75 * K;

const KPI_CHIP_SIZE: f32 = 13.0 * 0.75 * K;

const KPI_META_SIZE: f32 = 13.0 * 0.75 * K;

const KPI_CHIP_H: f32 = 22.0;

const KPI_RULE: Color = Color::new(0xEE, 0xEE, 0xF2, 0xFF);

const PANEL_PAD_X: f32 = 26.0;

const PANEL_PAD_TOP: f32 = -10.0;

const PANEL_PAD_BOTTOM: f32 = 16.0;

const PANEL_FOOT_GAP: f32 = 20.0;

const PANEL_FOOT_TEXT_DY: f32 = 24.0;

const PANEL_FOOT_TAIL: f32 = 38.0;

const FOOT_RULE_INK: Color = Color::new(0xD8, 0xD5, 0xE0, 0xFF);

const CONTENT_INSET: f32 = PANEL_PAD_X - 22.0;

const PANEL_RADIUS: f32 = 3.0;

const BRAND_STRIP_H: f32 = 3.0;

fn trend_foot(kit: &CanvasKit<'_>, y: f32, x0: f32, x1: f32) {
    kit.fill_rect(area(x0, y, (x1 - x0).max(0.0), 1.0), FOOT_RULE_INK);
    let style = font_text(SIZE_S, CURVE_GHOST_INK);
    let stamp = format!("{FOOT_PREFIX}{}", now_stamp());
    let base = y + PANEL_FOOT_TEXT_DY;
    sketch::text(kit, &style, &stamp, x0, base, CURVE_GHOST_INK);
    sketch::text_right(kit, &style, FOOT_SIGN, x1, base, CURVE_GHOST_INK);
}

fn official_ground(kit: &CanvasKit<'_>, width: f32, height: f32) {
    let full = area(0.0, 0.0, width, height);
    kit.fill_rect(full, OFFICIAL_PAGE);
    let stage = area(0.0, 0.0, width, height * OFFICIAL_GROUND_STRETCH);
    if let Ok(texture) = kit.asset(OFFICIAL_BG) {
        if let Some(image) = texture.image() {
            kit.layer(full, OFFICIAL_GROUND_ALPHA, BlendMode::SrcOver, |inner| {
                inner.cover_blurred(image, stage, OFFICIAL_GROUND_SIGMA);
            });
        }
    }
    let veil = sketch::gradient_stops(&[
        (0.0, Color::new(0xF8, 0xF7, 0xFB, 0x9C)),
        (0.35, Color::new(0xF9, 0xF8, 0xFC, 0xB0)),
        (0.75, Color::new(0xF9, 0xF8, 0xFC, 0xCC)),
        (1.0, Color::new(0xF8, 0xF7, 0xFB, 0xE2)),
    ]);
    let _ = kit.fill_gradient(full, 0.0, &veil);
}

fn title_block(kit: &CanvasKit<'_>) {
    let left = MARGIN_X - PANEL_PAD_X;
    let mark_h = OFFICIAL_MARK_W / OFFICIAL_MARK_ASPECT;
    let top = (compact_center_y() - mark_h * 0.5).max(10.0);
    let _ = kit.draw_asset(OFFICIAL_MARK, area(left, top, OFFICIAL_MARK_W, mark_h), 0.0);
    let title_style = font_number(40.0 * 0.75 * K, OFFICIAL_INK);
    sketch::text(
        kit,
        &title_style,
        "PLAYER TREND",
        left + OFFICIAL_MARK_W * 0.198,
        top + mark_h * 0.615,
        OFFICIAL_INK,
    );
}

fn official_panel(
    kit: &CanvasKit<'_>,
    plot: Rect,
    value: &str,
    delta: Option<f64>,
    meta: &str,
) -> Rect {
    let panel = area(
        plot.left() - PANEL_PAD_X,
        plot.top() - PANEL_PAD_TOP,
        plot.width() + PANEL_PAD_X * 2.0,
        plot.height() + PANEL_PAD_TOP + PANEL_PAD_BOTTOM,
    );
    sketch::fill_round(kit, panel, PANEL_RADIUS, OFFICIAL_CARD);
    sketch::stroke_round(kit, panel, PANEL_RADIUS, 1.0, OFFICIAL_HAIR);
    brand_strip(kit, area(panel.left(), panel.top(), panel.width(), BRAND_STRIP_H));
    let base = panel.top() + 34.0;
    let mut cursor = panel.left() + 22.0;
    if !value.is_empty() {
        let style = font_number(KPI_VALUE_SIZE, OFFICIAL_INK);
        sketch::text(kit, &style, value, cursor, base, OFFICIAL_INK);
        cursor += sketch::text_width(kit, &style, value) + 14.0;
    }
    if let Some(delta) = delta {
        let ink = match delta >= 0.0 {
            true => KPI_UP,
            false => KPI_DOWN,
        };
        let label = format!("7D  {}", signed_curve(delta));
        let style = font_number(KPI_CHIP_SIZE, ink);
        let width = sketch::text_width(kit, &style, label.as_str()) + 20.0;
        let chip = area(
            cursor,
            base - KPI_CHIP_H * 0.5 - KPI_VALUE_SIZE * 0.36,
            width,
            KPI_CHIP_H,
        );
        sketch::fill_round(kit, chip, 3.0, with_alpha(ink, 0x24));
        let chip_base = chip.top() + KPI_CHIP_H * 0.5 + KPI_CHIP_SIZE * 0.36;
        sketch::text(kit, &style, label.as_str(), chip.left() + 10.0, chip_base, ink);
    }
    if !meta.is_empty() {
        sketch::text_right(
            kit,
            &font_text(KPI_META_SIZE, OFFICIAL_SUB),
            meta,
            panel.right() - 22.0,
            base,
            OFFICIAL_SUB,
        );
    }
    kit.fill_rect(
        area(panel.left() + 22.0, panel.top() + 48.0, panel.width() - 44.0, 1.0),
        KPI_RULE,
    );
    panel
}

fn brand_strip(kit: &CanvasKit<'_>, strip: Rect) {
    let inks = [BRAND_INK_A, BRAND_INK_B, BRAND_INK_C];
    let block = strip.width() / inks.len() as f32;
    for (index, ink) in inks.iter().enumerate() {
        let x = strip.left() + block * index as f32;
        let width = match index + 1 == inks.len() {
            true => strip.right() - x,
            false => block,
        };
        kit.fill_rect(area(x, strip.top(), width.max(0.0), strip.height()), *ink);
    }
}

pub fn paint_trend(kit: &CanvasKit<'_>, input: &TrendInput) {
    let plan = trend_plan();
    let width = TREND_WIDTH as f32;
    let height = trend_size(input).1 as f32;
    let right = LEDGER_W - MARGIN_X;
    official_ground(kit, width, height);
    title_block(kit);
    player::paint(
        kit,
        &block_of(&input.badge, right, compact_center_y()).with_rating(input.frame, None),
    );
    let note = match input.points.as_slice() {
        [only] => match trend_head_note(input).is_empty() {
            true => trend_stamp_text(only),
            false => trend_head_note(input),
        },
        [first, ..] => format!("{} · 起点 {:.3}", trend_head_note(input), first.value),
        [] => trend_head_note(input),
    };
    let value = match input.points.last() {
        Some(last) => format!("{:.3}", last.value),
        None => String::new(),
    };
    let delta = match input.points.len() {
        1 => None,
        _ => input.recent7,
    };
    official_panel(kit, plan.plot, value.as_str(), delta, note.as_str());
    if input.points.is_empty() {
        sketch::text(
            kit,
            &font_text(SECTION_SIZE * 0.62, INK_SUB),
            "还没有历史 —— 后端每次扫到 PTT 变化就记一条, 有变化这里就有曲线",
            plan.plot.left(),
            plan.plot.top() + 40.0 * 0.75 * K,
            INK_SUB,
        );
        trend_foot(kit, plan.last_bottom, MARGIN_X, right);
        return;
    }
    let left = plan.plot.left() - CONTENT_INSET;
    let right_edge = plan.plot.right() + CONTENT_INSET - PROFILE_AXIS_GUTTER;
    let top_y = plan.plot.top() + TREND_PLOT_PAD_TOP;
    let bottom_y = plan.plot.bottom() - TREND_PLOT_PAD_BOTTOM;
    let domain = trend_domain(&input.points);
    let scale = build_curve_scale(&input.points);
    let span = (scale.hi - scale.lo).max(1e-6);
    let y_of = |value: f64| -> f32 {
        let ratio = ((value - scale.lo) / span).clamp(0.0, 1.0) as f32;
        bottom_y - ratio * (bottom_y - top_y)
    };
    let single_y = match input.points.len() {
        1 => Some(y_of(input.points[0].value)),
        _ => None,
    };
    let tick_style = font_number(TREND_AXIS_SIZE, CURVE_AXIS_INK);
    for tick in &scale.ticks {
        let y = y_of(*tick);
        if y < top_y - 1.0 || y > bottom_y + 1.0 {
            continue;
        }
        if !single_y.is_some_and(|spot| (spot - y).abs() < 1.5) {
            kit.fill_rect(area(left, y, (right_edge - left).max(0.0), 1.0), TREND_RULE);
        }
        sketch::text(
            kit,
            &tick_style,
            &format!("{tick:.3}"),
            right_edge + TREND_AXIS_LABEL_GAP,
            y + TREND_AXIS_SIZE * 0.36,
            CURVE_AXIS_INK,
        );
    }
    let faint_style = font_number(TREND_AXIS_SIZE * 0.92, CURVE_GHOST_INK);
    let mut half = (scale.lo * 2.0).ceil() / 2.0;
    while half < scale.hi {
        if !scale.ticks.iter().any(|tick| (tick - half).abs() < 1e-9) {
            let y = y_of(half);
            if y >= top_y - 1.0 && y <= bottom_y + 1.0 {
                kit.fill_rect(
                    area(left, y, (right_edge - left).max(0.0), 1.0),
                    TREND_RULE_FAINT,
                );
                sketch::text(
                    kit,
                    &faint_style,
                    &format!("{half:.3}"),
                    right_edge + TREND_AXIS_LABEL_GAP,
                    y + TREND_AXIS_SIZE * 0.33,
                    CURVE_GHOST_INK,
                );
            }
        }
        half += 0.5;
    }
    let frame_bound = input
        .frame
        .and_then(|frame| usize::try_from(frame).ok())
        .and_then(|index| input.bounds.get(index).copied());
    for bound in &input.bounds {
        if *bound <= scale.lo || *bound >= scale.hi {
            continue;
        }
        let y = y_of(*bound);
        if y < top_y - 1.0 || y > bottom_y + 1.0 {
            continue;
        }
        let current = frame_bound.is_some_and(|value| (value - *bound).abs() < 1e-9);
        trend_bound_line(kit, left, right_edge, y, current);
    }
    let points = &input.points;
    let xs = match &domain {
        Some(domain) => trend_time_xs(points, domain, left, right_edge),
        None => trend_index_xs(points, left, right_edge),
    };
    let ys: Vec<f32> = points.iter().map(|point| y_of(point.value)).collect();
    let nodes: Vec<(f32, f32)> = xs.iter().copied().zip(ys.iter().copied()).collect();
    let measure = |text: &str, scale: f32| -> f32 {
        sketch::text_width(kit, &font_number(TREND_AXIS_SIZE * scale, CURVE_AXIS_INK), text)
    };
    let axis_labels = match &domain {
        Some(domain) => trend_time_labels(domain, &measure, left, right_edge),
        None => trend_label_indices(nodes.len())
            .into_iter()
            .map(|index| trend_legacy_label(points, &xs, index, &measure))
            .collect(),
    };
    if points.len() == 1 {
        paint_single(
            kit,
            &nodes,
            &format!("{:.3}", points[0].value),
            left,
            right_edge,
            bottom_y,
        );
        kit.fill_rect(area(left, bottom_y, (right_edge - left).max(0.0), 1.0), TREND_RULE);
        draw_axis_labels(kit, &axis_labels, &measure, width, bottom_y + TREND_AXIS_TEXT_DY);
        trend_foot(kit, plan.last_bottom, MARGIN_X, right);
        return;
    }
    let band_top = nodes
        .iter()
        .map(|(_, y)| *y)
        .fold(f32::MAX, f32::min)
        .min(bottom_y - 1.0);
    let band_rect = area(
        left,
        band_top,
        (right_edge - left).max(0.0),
        (bottom_y - band_top).max(1.0),
    );
    let draw_nodes = trend_draw_nodes(&nodes, &xs, points);
    let shape = area(
        band_rect.left() - TREND_SHAPE_PAD,
        band_rect.top() - TREND_SHAPE_PAD,
        band_rect.width() + TREND_SHAPE_PAD * 2.0,
        band_rect.height() + TREND_SHAPE_PAD * 2.0,
    );
    kit.layer_scaled(shape, TREND_SHAPE_SCALE, |layer| {
        paint_band(layer, &draw_nodes, band_rect, bottom_y);
        stroke_shifted(layer, &draw_nodes, -TREND_HALO_DY, TREND_HALO_W, CURVE_HALO);
        stroke_path(layer, &draw_nodes, TREND_STROKE_W, CURVE_INK);
        if let Some(&(node_x, node_y)) = draw_nodes.last() {
            paint_node(layer, (node_x, node_y), TREND_NODE_R * 0.9, false);
        }
    });
    kit.fill_rect(area(left, bottom_y, (right_edge - left).max(0.0), 1.0), TREND_RULE);
    draw_axis_labels(kit, &axis_labels, &measure, width, bottom_y + TREND_AXIS_TEXT_DY);
    paint_anchor_labels(kit, &nodes, points, left, right_edge);
    trend_foot(kit, plan.last_bottom, MARGIN_X, right);
}

pub(super) fn trend_time_labels(
    domain: &TrendDomain,
    measure: &impl Fn(&str, f32) -> f32,
    left: f32,
    right: f32,
) -> Vec<TrendXLabel> {
    let span = domain.span();
    let mode = trend_axis_mode(span);
    let (sample, period) = match mode {
        TrendAxisMode::Hour => ("11-25 14:32", TREND_MINUTE_PER_HOUR),
        TrendAxisMode::Day => ("11-25", TREND_MINUTE_PER_DAY),
        TrendAxisMode::Month => ("24-02", TREND_MINUTE_PER_DAY),
    };
    let slot = measure(sample, 1.0) + TREND_AXIS_LABEL_GAP * 2.0;
    let max_labels = ((right - left) / slot.max(1.0)).floor().clamp(2.0, 7.0) as usize;
    let ticks = match mode {
        TrendAxisMode::Month => trend_month_ticks(domain, max_labels),
        _ => match span {
            0 => vec![domain.lo],
            _ => pick_ticks(domain.lo, domain.hi, period, max_labels),
        },
    };
    let mut out: Vec<TrendXLabel> = Vec::with_capacity(ticks.len());
    let mut last_right: Option<f32> = None;
    for minute in ticks {
        let text = trend_axis_text(minute, mode);
        if text.is_empty() {
            continue;
        }
        let half = measure(text.as_str(), 1.0) / 2.0;
        let x = domain
            .x_of(minute, left, right)
            .clamp(left + half, (right - half).max(left + half));
        if let Some(prev) = last_right {
            if x - half < prev + TREND_AXIS_LABEL_GAP {
                continue;
            }
        }
        last_right = Some(x + half);
        out.push(TrendXLabel {
            text,
            x,
            left: x - half,
            right: x + half,
        });
    }
    out
}

fn trend_month_ticks(domain: &TrendDomain, max_labels: usize) -> Vec<i64> {
    let (Some(first), Some(last)) = (trend_local_date(domain.lo), trend_local_date(domain.hi))
    else {
        return Vec::new();
    };
    let from = trend_month_index(first);
    let to = trend_month_index(last);
    if to < from {
        return Vec::new();
    }
    let limit = max_labels.max(2) as i32;
    let mut stride = 1i32;
    while (to - from) / stride + 1 > limit && stride < 24 {
        stride += 1;
    }
    let mut out: Vec<i64> = Vec::with_capacity(limit as usize + 1);
    let mut index = from;
    while index <= to {
        if let Some(date) = trend_month_date(index) {
            let minute = trend_month_minute(date);
            if minute >= domain.lo && minute <= domain.hi {
                out.push(minute);
            }
        }
        index += stride;
    }
    out
}
