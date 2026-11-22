use std::fs;

use aurorix_arcaea_plugin::cards::harness::{self, Harness};
use aurorix_arcaea_plugin::cards::stats::{self, TrendInput, TrendPoint};
use aurorix_arcaea_plugin::cards::widgets::PlayerBadge;
use aurorix_render::RenderFormat;

const LOCAL_OFFSET: i64 = 480;

fn local_minute(year: i32, month: u32, day: u32, hour: i64) -> i64 {
    let date = chrono::NaiveDate::from_ymd_opt(year, month, day)
        .expect("日期")
        .and_hms_opt(0, 0, 0)
        .expect("零点");
    date.and_utc().timestamp() / 60 - LOCAL_OFFSET + hour * 60
}

fn stamp(minute: i64) -> (String, String) {
    let local = minute + LOCAL_OFFSET;
    let days = local.div_euclid(1440);
    let rest = local.rem_euclid(1440);
    let date = chrono::DateTime::from_timestamp(days * 86_400, 0)
        .expect("时刻")
        .date_naive();
    (
        date.format("%Y-%m-%d").to_string(),
        format!("{:02}:{:02}", rest / 60, rest % 60),
    )
}

fn point(index: usize, minute: i64, value: f64) -> TrendPoint {
    let (date, time) = stamp(minute);
    TrendPoint::new(format!("#{index}"), value).with_clock(date, time, minute)
}

fn noise(seed: u32) -> f64 {
    let mut value = seed.wrapping_mul(0x9E37_79B9) ^ 0x7F4A_7C15;
    value ^= value >> 15;
    value = value.wrapping_mul(0x85EB_CA6B);
    value ^= value >> 13;
    (value % 2000) as f64 / 2000.0 - 0.5
}

fn badge() -> PlayerBadge {
    PlayerBadge::new("Afkeru")
        .with_ptt(12.68)
        .with_star(6)
        .with_frame(Some(5))
        .with_subtitle("星野ゆめ")
        .with_avatar("char_icons/阿米娅_amiya_102_icon.png")
        .with_character("characters/阿米娅_amiya_102.png")
}

fn input(points: Vec<TrendPoint>, span: &str) -> TrendInput {
    let peak = points.iter().map(|p| p.value).fold(f64::MIN, f64::max);
    TrendInput::new(badge())
        .with_points(points)
        .with_span(span)
        .with_curve_stats(Some(peak), Some(0.127), Some(-0.041))
        .with_rank(215, 843)
        .with_records(20)
        .with_frame(5)
        .with_note(span)
        .with_title("潜力值趋势")
}

fn shot(harness: &Harness, name: &str, input: &TrendInput) {
    let (width, height) = stats::trend_size(input);
    let request = harness::request_with(width, height, RenderFormat::Png);
    let bytes = harness.render(request, |kit| stats::paint_trend(kit, input));
    let path = format!("/tmp/{name}.png");
    fs::write(path.as_str(), &bytes).expect("预览图必须可写入");
    println!("{name} {width}x{height} {} bytes", bytes.len());
}

#[test]
fn trend_preview() {
    let harness = Harness::new();
    let base = local_minute(2026, 11, 10, 9);

    let single = input(vec![point(0, base, 12.345)], "1 个记录点");
    shot(&harness, "trend_single", &single);

    let twenty: Vec<TrendPoint> = (0..20usize)
        .map(|index| {
            let value = 12.101 + index as f64 * 0.021 + noise(index as u32) * 0.06;
            point(index, base + index as i64 * 720, value)
        })
        .collect();
    shot(&harness, "trend_20", &input(twenty, "9 天 · 20 个记录点"));

    let thirty: Vec<TrendPoint> = (0..30usize)
        .map(|index| {
            let value = 12.0 + noise(90 + index as u32) * 0.4;
            point(index, base + index as i64 * 1440, value)
        })
        .collect();
    shot(&harness, "trend_30_flat", &input(thirty, "30 天 · 30 个记录点"));

    let half_year: Vec<TrendPoint> = (0..300usize)
        .map(|index| {
            let wave = (index as f64 * 0.05).sin() * 0.22;
            let value = 11.42 + index as f64 * 0.0032 + wave + noise(index as u32) * 0.05;
            point(index, base - 120 * 1440 + index as i64 * 720, value.max(10.8))
        })
        .collect();
    shot(&harness, "trend_300", &input(half_year, "120 天 · 300 个记录点"));

    let years: Vec<TrendPoint> = (0..2200usize)
        .map(|index| {
            let wave = (index as f64 * 0.013).sin() * 0.34;
            let drop = match (900..960).contains(&index) {
                true => -0.55,
                false => 0.0,
            };
            let value = 11.05 + index as f64 * 0.00072 + wave + drop + noise(index as u32) * 0.04;
            point(index, base - 1050 * 1440 + index as i64 * 720, value.max(9.4))
        })
        .collect();
    shot(&harness, "trend_2200", &input(years, "1050 天 · 2200 个记录点"));

    shot(&harness, "trend_empty", &TrendInput::new(badge()));

    let legacy: Vec<TrendPoint> = (0..12usize)
        .map(|index| {
            TrendPoint::new(format!("11-{:02}", index + 1), 12.0 + index as f64 * 0.04)
        })
        .collect();
    shot(
        &harness,
        "trend_legacy",
        &TrendInput::new(badge()).with_points(legacy),
    );
}
