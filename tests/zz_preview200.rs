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

fn record(index: usize, constant: f64) -> lists::AhvRecord {
    if index % 7 == 3 {
        return lists::AhvRecord::new(
            format!("song{:03}", index),
            TITLES[index % TITLES.len()],
            Difficulty::Future,
            constant,
        )
        .with_jacket(JACKETS[index % JACKETS.len()]);
    }
    let far = (index as i64 % 3) * 2;
    let lost = (index as i64) % 4;
    let score = 10_000_000 - (index as i64 % 5) * 41_000 - lost * 3_000;
    let difficulty = match index % 3 {
        0 => Difficulty::Future,
        1 => Difficulty::Beyond,
        _ => Difficulty::Eternal,
    };
    let out = lists::AhvRecord::new(
        format!("song{:03}", index),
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
    match index % 4 {
        0 => out.with_clear(3).with_grade(Grade::Pm),
        1 => out.with_clear(2).with_grade(Grade::Pm),
        2 => out.with_clear(0).with_grade(Grade::ExPlus),
        _ => out.with_clear(1).with_grade(Grade::Ex),
    }
}

fn ahv_input(count: usize) -> lists::AhvInput {
    let records = (0..count)
        .map(|index| record(index, 10.4 + (index % 21) as f64 * 0.1))
        .collect();
    lists::AhvInput::new(badge())
        .with_subtitle("定数 10.4 – 12.4")
        .with_records(records)
        .with_generated_at("2026/12/03 13:00")
}

fn table_input(count: usize) -> lists::TableInput {
    let mut index = 0usize;
    let mut sheets = Vec::new();
    let mut band = 12.4_f64;
    while index < count {
        let mut sheet = lists::TableSheet::new(format!("{band:.1}"));
        for _ in 0..6 {
            if index >= count {
                break;
            }
            let difficulty = match index % 3 {
                0 => Difficulty::Future,
                1 => Difficulty::Beyond,
                _ => Difficulty::Eternal,
            };
            sheet = sheet.with_chart(
                lists::TableChart::new(
                    format!("chart{:03}", index),
                    TITLES[index % TITLES.len()],
                    difficulty,
                    band,
                )
                .with_score(9_800_000 + index as i64 * 9_000)
                .with_jacket(JACKETS[index % JACKETS.len()]),
            );
            index += 1;
        }
        sheets.push(sheet);
        band = (band - 0.1).max(1.0);
    }
    lists::TableInput::new(badge())
        .with_subtitle("定数 10.4 – 12.4")
        .with_library(1899)
        .with_sheets(sheets)
}

fn shot(harness: &Harness, name: &str, width: i32, height: i32, paint: impl Fn(&aurorix_render::CanvasKit<'_>)) {
    let request = harness::request_with(width, height, RenderFormat::Png);
    let bytes = harness.render(request, paint);
    let path = format!("/tmp/{name}.png");
    fs::write(path.as_str(), &bytes).expect("预览图必须可写入");
    println!("{name} {width}x{height} {} bytes", bytes.len());
}

#[test]
#[ignore]
fn preview_200() {
    let harness = Harness::new();
    let ahv = ahv_input(200);
    let (w, h) = lists::ahv_size(&ahv);
    shot(&harness, "lists_ahv_200", w, h, |kit| {
        lists::paint_ahv(kit, &ahv)
    });
    let table = table_input(200);
    let (w, h) = lists::table_size(&table);
    shot(&harness, "lists_table_200", w, h, |kit| {
        lists::paint_table(kit, &table)
    });
}
