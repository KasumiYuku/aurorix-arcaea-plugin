mod common;

use std::sync::Arc;
use std::time::Instant;

use aurorix_arcaea_plugin::cards::harness;
use aurorix_plugin::RenderCard;
use aurorix_render::codec::{encode_rgba, EncodeOptions};
use aurorix_render::{CanvasKit, RenderFormat, RenderRequest};

const ROUNDS: usize = 3;

fn ms(start: Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1000.0
}

fn median(values: &[f64]) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(|left, right| left.partial_cmp(right).expect("耗时必须是数字"));
    sorted[sorted.len() / 2]
}

fn draw(
    harness: &harness::Harness,
    request: RenderRequest,
    card: &RenderCard,
) -> (Vec<u8>, f64) {
    let painter = Arc::clone(&card.painter);
    let started = Instant::now();
    let bytes = harness
        .context()
        .draw(request, |canvas, context| {
            let kit = CanvasKit::new(canvas, context);
            painter(&kit);
        })
        .expect("渲染失败");
    (bytes.to_vec(), ms(started))
}

fn pixels_of(harness: &harness::Harness, card: &RenderCard) -> harness::Pixels {
    let (png, _) = draw(
        harness,
        card.request
            .with_format(RenderFormat::Png)
            .with_quality(100),
        card,
    );
    harness::decode(&png).expect("PNG 必须可解码")
}

fn encode_of(pixels: &harness::Pixels, format: RenderFormat, quality: u8) -> (usize, f64) {
    let started = Instant::now();
    let bytes = encode_rgba(
        format,
        &pixels.data,
        pixels.width as i32,
        pixels.height as i32,
        (pixels.width * 4) as usize,
        &EncodeOptions::new(quality),
    )
    .expect("编码必须成功");
    (bytes.len(), ms(started))
}

#[test]
#[ignore]
fn pages_bench() {
    let harness = harness::Harness::new();
    let started = Instant::now();
    let warm = aurorix_arcaea_plugin::warmup(harness.assets(), harness.context());
    println!(
        "预热 {:.0}ms 字体 {} 模板 {} 贴图 {} 缺失 {}",
        ms(started),
        warm.fonts,
        warm.templates,
        warm.textures,
        warm.missing
    );
    let cards = common::scenarios();
    println!("场景 {} 张, 每张 {} 轮", cards.len(), ROUNDS);
    println!(
        "{:<20} {:>11} {:>8} {:>7} {:>7} {:>7} {:>7} {:>7} {:>7} {:>8}",
        "卡片", "分辨率", "格式", "绘制1", "绘制2", "绘制3", "绘制", "编码", "总计", "体积KB"
    );
    let mut slowest: Vec<(String, f64, f64, f64)> = Vec::new();
    for (name, card) in &cards {
        let (_, cold) = draw(&harness, card.request, card);
        let mut rounds: Vec<f64> = Vec::with_capacity(ROUNDS);
        for _ in 0..ROUNDS {
            let (_, took) = draw(&harness, card.request, card);
            rounds.push(took);
        }
        let pixels = pixels_of(&harness, card);
        let (bytes, encode) = encode_of(&pixels, card.request.format, card.request.quality);
        let total = median(&rounds);
        println!(
            "{:<20} {:>11} {:>8} {:>6.1} {:>6.1} {:>6.1} {:>6.1} {:>6.1} {:>6.1} {:>7.0}",
            name.trim_end_matches(".png"),
            format!("{}x{}", pixels.width, pixels.height),
            format!("{}q{}", card.request.format.name(), card.request.quality),
            rounds[0],
            rounds[1],
            rounds[2],
            (total - encode).max(0.0),
            encode,
            total,
            bytes as f64 / 1024.0
        );
        println!("{:<20} 冷启动 {cold:>6.1}ms", "");
        slowest.push((
            name.trim_end_matches(".png").to_string(),
            (total - encode).max(0.0),
            encode,
            total,
        ));
    }
    slowest.sort_by(|left, right| right.3.partial_cmp(&left.3).expect("耗时必须是数字"));
    println!();
    println!(
        "{:<20} {:>8} {:>8} {:>8}",
        "按总计排序", "绘制", "编码", "总计"
    );
    for (name, paint, encode, total) in &slowest {
        println!("{name:<20} {paint:>7.1} {encode:>7.1} {total:>7.1}");
    }
}
