use std::fs;

use aurorix_arcaea_plugin::cards::harness::{self, Harness};
use aurorix_arcaea_plugin::cards::pages::lists;
use aurorix_arcaea_plugin::cards::widgets::PlayerBadge;
use aurorix_arcaea_plugin::model::{Difficulty, Grade};
use aurorix_render::RenderFormat;

const JACKETS: [&str; 12] = [
    "jackets/acheron.jpg",
    "jackets/aegleseeker.jpg",
    "jackets/alephzero.jpg",
    "jackets/altale.jpg",
    "jackets/alexandrite.jpg",
    "jackets/alive.jpg",
    "jackets/acidgod.jpg",
    "jackets/abstrusedilemma.jpg",
    "jackets/aloneandlorn.jpg",
    "jackets/alterego.jpg",
    "jackets/alicessuitcase.jpg",
    "jackets/akinokagerou.jpg",
];

const TITLES: [&str; 12] = [
    "Acheron",
    "Aegleseeker",
    "Aleph-0",
    "Altale",
    "Alexandrite",
    "Alive",
    "ACID GOD",
    "Abstruse Dilemma",
    "Alone & Lorn",
    "Alter Ego",
    "Alice à la mode",
    "Aki no Kagerou",
];

fn badge() -> PlayerBadge {
    PlayerBadge::new("Afkeru").with_ptt(12.68)
}

fn record(index: usize, constant: f64, difficulty: Difficulty) -> lists::AhvRecord {
    let far = (index as i64 % 3) * 2;
    let lost = (index as i64) % 4;
    let score = 10_000_000 - (index as i64 % 5) * 41_000 - lost * 3_000;
    let mut out = lists::AhvRecord::new(
        format!("song{:02}", index),
        TITLES[index % TITLES.len()],
        difficulty,
        constant,
    )
    .with_jacket(JACKETS[index % JACKETS.len()])
    .with_score(score)
    .with_judgement(far, lost)
    .with_pure(1180, 1100)
    .with_rating(12.7 - index as f64 * 0.05)
    .with_loss(0.4 + index as f64 * 0.11);
    out = match index % 4 {
        0 => out.with_clear(3).with_grade(Grade::Pm),
        1 => out.with_clear(2).with_grade(Grade::Pm),
        2 => out.with_clear(0).with_grade(Grade::ExPlus),
        _ => out.with_clear(1).with_grade(Grade::Ex),
    };
    out
}

fn ahv_input() -> lists::AhvInput {
    let mut records = Vec::new();
    let mut index = 0;
    for (band, count) in [(12.4_f64, 5), (11.8, 6), (10.9, 4)] {
        for step in 0..count {
            let difficulty = match step % 3 {
                0 => Difficulty::Future,
                1 => Difficulty::Beyond,
                _ => Difficulty::Eternal,
            };
            records.push(record(index, band, difficulty));
            index += 1;
        }
    }
    records.push(
        lists::AhvRecord::new("missing", "Not Recorded", Difficulty::Future, 10.4)
            .with_jacket("jackets/altair.jpg"),
    );
    records.push(
        lists::AhvRecord::new("missing2", "Blank Slot", Difficulty::Past, 10.4)
            .with_jacket("jackets/alterale.jpg"),
    );
    lists::AhvInput::new(badge())
        .with_subtitle("定数 10.4 – 12.4")
        .with_records(records)
        .with_generated_at("2026/12/03 10:40")
}

fn chart(index: usize, constant: f64, difficulty: Difficulty) -> lists::TableChart {
    lists::TableChart::new(
        format!("chart{:02}", index),
        TITLES[index % TITLES.len()],
        difficulty,
        constant,
    )
    .with_score(9_800_000 + index as i64 * 9_000)
    .with_jacket(JACKETS[index % JACKETS.len()])
}

fn table_charts() -> lists::TableInput {
    let mut index = 0;
    let mut sheets = Vec::new();
    for band in [12.0_f64, 11.5, 10.9, 10.4] {
        let mut sheet = lists::TableSheet::new(format!("{band:.1}"));
        for step in 0..6 {
            let difficulty = match step % 3 {
                0 => Difficulty::Future,
                1 => Difficulty::Beyond,
                _ => Difficulty::Eternal,
            };
            sheet = sheet.with_chart(chart(index, band, difficulty));
            index += 1;
        }
        sheets.push(sheet);
    }
    lists::TableInput::new(badge())
        .with_subtitle("定数 10.4 – 12.0")
        .with_library(1899)
        .with_sheets(sheets)
}

fn table_songs() -> lists::TableInput {
    let songs: Vec<lists::TableSong> = (0..8)
        .map(|index| {
            let mut cells = vec![
                lists::TableCell::new(Difficulty::Future, 9.0 + index as f64 * 0.2),
                lists::TableCell::new(Difficulty::Beyond, 10.0 + index as f64 * 0.2),
            ];
            if index % 3 == 0 {
                cells.push(lists::TableCell::new(Difficulty::Past, 4.5));
                cells.push(lists::TableCell::new(Difficulty::Present, 7.0));
            }
            lists::TableSong::new(format!("song{:02}", index), TITLES[index], cells)
                .with_artist("Various Artists")
                .with_jacket(JACKETS[index])
        })
        .collect();
    lists::TableInput::new(badge())
        .with_subtitle("最高定数 10.0 – 11.4")
        .with_library(1899)
        .with_mode(lists::TableMode::Songs)
        .with_songs(songs)
}

fn shot(harness: &Harness, name: &str, width: i32, height: i32, paint: impl Fn(&aurorix_render::CanvasKit<'_>)) {
    let request = harness::request_with(width, height, RenderFormat::Png);
    let bytes = harness.render(request, paint);
    let path = format!("/tmp/{name}.png");
    fs::write(path.as_str(), &bytes).expect("预览图必须可写入");
    println!("{name} {}x{} {} bytes", width, height, bytes.len());
}

#[test]
fn lists_preview() {
    let harness = Harness::new();
    let ahv = ahv_input();
    let (w, h) = lists::ahv_size(&ahv);
    shot(&harness, "lists_ahv", w, h, |kit| lists::paint_ahv(kit, &ahv));
    let charts = table_charts();
    let (w, h) = lists::table_size(&charts);
    shot(&harness, "lists_table", w, h, |kit| lists::paint_table(kit, &charts));
    let songs = table_songs();
    let (w, h) = lists::table_size(&songs);
    shot(&harness, "lists_songs", w, h, |kit| lists::paint_table(kit, &songs));
}

#[test]
fn ahv_blank_preview() {
    let harness = Harness::new();
    let input = lists::AhvInput::new(badge())
        .with_subtitle("未记录")
        .with_records(vec![
            lists::AhvRecord::new("missing", "Not Recorded", Difficulty::Future, 10.4)
                .with_jacket("jackets/altair.jpg"),
        ])
        .with_generated_at("2026/12/03 11:55");
    let (w, h) = lists::ahv_size(&input);
    shot(&harness, "lists_ahv_blank", w, h, |kit| lists::paint_ahv(kit, &input));
}
