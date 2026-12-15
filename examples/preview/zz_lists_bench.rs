use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Instant;

use aurorix_arcaea_plugin::cards::harness::Harness;
use aurorix_arcaea_plugin::cards::pages::lists;
use aurorix_arcaea_plugin::cards::stats;
use aurorix_arcaea_plugin::cards::widgets::PlayerBadge;
use aurorix_arcaea_plugin::domain::suggest::{NotePlan, SuggestBoard, SuggestGroup, SuggestHint, PICK_TITLE};
use aurorix_arcaea_plugin::model::{Difficulty, Grade};
use aurorix_plugin::RenderCard;
use aurorix_render::RenderRequest;

const ROUNDS: usize = 5;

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

fn ms(start: Instant) -> f64 {
    start.elapsed().as_secs_f64() * 1000.0
}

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
            let chart = lists::TableChart::new(
                format!("chart{:03}", index),
                TITLES[index % TITLES.len()],
                difficulty,
                band,
            )
            .with_jacket(JACKETS[index % JACKETS.len()]);
            let chart = if index % 7 == 3 {
                chart
            } else {
                chart.with_score(9_800_000 + index as i64 * 9_000)
            };
            sheet = sheet.with_chart(chart);
            index += 1;
        }
        sheets.push(sheet);
        band -= 0.1;
    }
    lists::TableInput::new(badge())
        .with_subtitle("定数 10.4 – 12.4")
        .with_library(1899)
        .with_sheets(sheets)
}

fn report(name: &str, harness: &Harness, card: &RenderCard) {
    let painter = Arc::clone(&card.painter);
    let request = card.request;
    let render = || {
        let started = Instant::now();
        let bytes = harness
            .context()
            .draw(request, |canvas, context| {
                let kit = aurorix_render::CanvasKit::new(canvas, context);
                painter(&kit);
            })
            .expect("渲染失败");
        (bytes.to_vec(), ms(started))
    };
    let (_, cold) = render();
    let mut rounds: Vec<f64> = Vec::with_capacity(ROUNDS);
    let mut encoded = 0usize;
    for _ in 0..ROUNDS {
        let (bytes, took) = render();
        encoded = bytes.len();
        rounds.push(took);
    }
    let mut sorted = rounds.clone();
    sorted.sort_by(|left, right| left.partial_cmp(right).expect("耗时必须是数字"));
    let best = sorted[0];
    let median = sorted[sorted.len() / 2];
    let (physical_width, physical_height) = request.physical_size();
    let mpx = i64::from(physical_width) as f64 * i64::from(physical_height) as f64 / 1_000_000.0;
    let peak = request.estimated_bytes() as f64 / (1024.0 * 1024.0);
    println!(
        "{:<20} {}x{} {:<5} 画布 {}x{} {:.2}Mpx 峰值≈{:.1}MB 冷 {:>7.1}ms  最快 {:>7.1}ms  中位 {:>7.1}ms  {}KB",
        name,
        request.width,
        request.height,
        request.format.name(),
        physical_width,
        physical_height,
        mpx,
        peak,
        cold,
        best,
        median,
        encoded / 1024
    );
}

pub fn run() {
    {
        let harness = Harness::new();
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
        for count in [100usize, 200, 300, 400] {
            report(
                &format!("ahv {count}"),
                &harness,
                &lists::ahv_card(ahv_input(count)),
            );
            report(
                &format!("table {count}"),
                &harness,
                &lists::table_card(table_input(count)),
            );
        }
        dump("ahv", &harness, &lists::ahv_card(ahv_input(400)));
        dump("table", &harness, &lists::table_card(table_input(400)));
    }
    {
        let harness = Harness::new();
        let warm = aurorix_arcaea_plugin::warmup(harness.assets(), harness.context());
        println!(
            "预热 字体 {} 模板 {} 贴图 {} 缺失 {}",
            warm.fonts, warm.templates, warm.textures, warm.missing
        );
        const N: usize = 300;
        const ROUNDS: usize = 3;
        let cases = [
            (
                "ahv",
                lists::ahv_card(ahv_input(N)),
                lists::ahv_card(ahv_input_plain(N)),
            ),
            (
                "table",
                lists::table_card(table_input(N)),
                lists::table_card(table_input_plain(N)),
            ),
        ];
        for (name, full_card, plain_card) in cases {
            let request = full_card.request;
            let blank = best_ms(&harness, request, |_| {}, ROUNDS);
            let plain = {
                let painter = Arc::clone(&plain_card.painter);
                best_ms(&harness, request, move |kit| painter(kit), ROUNDS)
            };
            let full = {
                let painter = Arc::clone(&full_card.painter);
                best_ms(&harness, request, move |kit| painter(kit), ROUNDS)
            };
            println!(
                "{:<6} {}x{:<6} {:<5} 空白 {:>7.1}  无曲绘 {:>7.1}  完整 {:>7.1}  曲绘差 {:>7.1}  底噪 {:>7.1}",
                name,
                request.width,
                request.height,
                request.format.name(),
                blank,
                plain,
                full,
                full - plain,
                plain - blank
            );
        }
    }
    {
        let harness = Harness::new();
        warm(&harness);
        for count in [200usize, 300, 400] {
            report(
                &format!("list {count}"),
                &harness,
                &lists::list::card(list_input(count)),
            );
        }
    }
    {
        let harness = Harness::new();
        warm(&harness);
        for count in [150usize, 200, 250] {
            report(
                &format!("suggest {count}"),
                &harness,
                &stats::suggest_card(suggest_input(count)),
            );
        }
    }
    {
        let harness = Harness::new();
        warm(&harness);
        report("chap 65包实况", &harness, &stats::chap_card(chap_input(65, false)));
        report("chap 38包实况", &harness, &stats::chap_card(chap_input(38, false)));
        report("chap 单包60", &harness, &stats::chap_card(chap_focus(60)));
        report("chap 单包120", &harness, &stats::chap_card(chap_focus(120)));
        report(
            "chap 65包全展开",
            &harness,
            &stats::chap_card(chap_input(65, true)),
        );
        report(
            "chap 38包全展开",
            &harness,
            &stats::chap_card(chap_input(38, true)),
        );
        report(
            "chap 单包449",
            &harness,
            &stats::chap_card(chap_focus(449)),
        );
    }
}

fn dump(name: &str, harness: &Harness, card: &RenderCard) {
    let painter = Arc::clone(&card.painter);
    let request = card.request;
    let bytes = harness
        .context()
        .draw(request, |canvas, context| {
            let kit = aurorix_render::CanvasKit::new(canvas, context);
            painter(&kit);
        })
        .expect("渲染失败");
    let data = bytes.to_vec();
    let path = format!("/tmp/preview_{name}_400.jpg");
    std::fs::write(&path, &data).expect("写预览图失败");
    println!(
        "预览 {:<6} {}x{} {} {}KB -> {path}",
        name,
        request.width,
        request.height,
        request.format.name(),
        data.len() / 1024
    );
}

fn record_plain(index: usize, constant: f64) -> lists::AhvRecord {
    let out = lists::AhvRecord::new(
        format!("song{:03}", index),
        TITLES[index % TITLES.len()],
        Difficulty::Future,
        constant,
    )
    .with_score(10_000_000 - (index as i64 % 5) * 41_000 - (index as i64 % 4) * 3_000)
    .with_judgement((index as i64 % 3) * 2, (index as i64) % 4)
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

fn ahv_input_plain(count: usize) -> lists::AhvInput {
    let records = (0..count)
        .map(|index| record_plain(index, 10.4 + (index % 21) as f64 * 0.1))
        .collect();
    lists::AhvInput::new(badge())
        .with_subtitle("定数 10.4 – 12.4")
        .with_records(records)
        .with_generated_at("2026/12/03 13:00")
}

fn table_input_plain(count: usize) -> lists::TableInput {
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
                .with_score(9_800_000 + index as i64 * 9_000),
            );
            index += 1;
        }
        sheets.push(sheet);
        band -= 0.1;
    }
    lists::TableInput::new(badge())
        .with_subtitle("定数 10.4 – 12.4")
        .with_library(1899)
        .with_sheets(sheets)
}

fn best_ms<F>(harness: &Harness, request: RenderRequest, painter: F, rounds: usize) -> f64
where
    F: Fn(&aurorix_render::CanvasKit<'_>),
{
    let mut best = f64::MAX;
    for _ in 0..rounds {
        let started = Instant::now();
        let _ = harness.context().draw(request, |canvas, context| {
            let kit = aurorix_render::CanvasKit::new(canvas, context);
            painter(&kit);
        });
        let took = ms(started);
        if took < best {
            best = took;
        }
    }
    best
}

fn list_entry(index: usize) -> lists::ListEntry {
    let difficulty = match index % 5 {
        0 => Difficulty::Past,
        1 => Difficulty::Present,
        2 => Difficulty::Future,
        3 => Difficulty::Beyond,
        _ => Difficulty::Eternal,
    };
    let constant = 5.0 + (index % 61) as f64 * 0.1;
    lists::ListEntry::new(
        format!("list{:04}", index),
        TITLES[index % TITLES.len()],
        difficulty,
        constant,
    )
    .with_artist("Various Artists")
    .with_level(format!("{constant:.1}"))
    .with_score(10_000_000 - (index as i64 % 9) * 23_000)
    .with_judgement(
        1_240 - (index as i64 % 40),
        1_180,
        (index as i64 % 5) * 2,
        index as i64 % 3,
    )
    .with_loss(0.3 + index as f64 * 0.07)
    .with_grade(match index % 4 {
        0 => Grade::Pm,
        1 => Grade::ExPlus,
        2 => Grade::Ex,
        _ => Grade::Aa,
    })
    .with_clear(index as i32 % 4)
    .with_jacket(JACKETS[index % JACKETS.len()])
}

fn list_input(count: usize) -> lists::ListInput {
    let entries = (0..count).map(list_entry).collect();
    lists::ListInput::new(badge())
        .with_subtitle(format!("全部成绩 · 命中 {count} 条 · 画 {count} 行"))
        .with_note(format!("排序 定数降序 · 命中 {count} 条 · 画 {count} 行"))
        .with_entries(entries)
}

fn hint(index: usize, constant: f64) -> SuggestHint {
    let difficulty = match index % 3 {
        0 => Difficulty::Future,
        1 => Difficulty::Beyond,
        _ => Difficulty::Eternal,
    };
    let score = 9_900_000 - (index as i64 % 11) * 30_000;
    SuggestHint {
        song_id: format!("hint{:04}", index),
        title: TITLES[index % TITLES.len()].to_string(),
        difficulty,
        constant,
        note: 800 + (index as i64 % 600),
        score,
        has_score: index % 6 != 5,
        far: (index as i64 % 4) * 2,
        lost: index as i64 % 3,
        has_judgement: true,
        rating: 12.5 - index as f64 * 0.01,
        target_rating: 12.8,
        delta: (index as i64 % 7) * 1_000,
        target: score + 10_000,
        rank: index % 50 + 1,
        target_rank: index % 40 + 1,
        pick: index < 6,
        notes: NotePlan {
            known: true,
            far_need: 3,
            lost_need: 1,
            far_room: 12,
            lost_room: 4,
            far_use: 2,
            lost_use: 1,
            short: index.is_multiple_of(3),
        },
    }
}

fn suggest_input(count: usize) -> stats::SuggestInput {
    let hints: Vec<SuggestHint> = (0..count)
        .map(|index| hint(index, 10.4 + (index % 21) as f64 * 0.1))
        .collect();
    let pick_count = hints.iter().filter(|hint| hint.pick).count();
    let mut picks: Vec<SuggestHint> = hints.iter().filter(|hint| hint.pick).cloned().collect();
    picks.sort_by_key(|hint| hint.target_rank);
    let mut groups: Vec<SuggestGroup> = Vec::new();
    if !picks.is_empty() {
        groups.push(SuggestGroup {
            label: String::new(),
            title: Some(PICK_TITLE),
            hints: picks,
        });
    }
    let mut buckets: BTreeMap<i64, Vec<SuggestHint>> = BTreeMap::new();
    for hint in hints.iter().filter(|hint| !hint.pick) {
        buckets
            .entry(hint.constant.floor() as i64)
            .or_default()
            .push(hint.clone());
    }
    for (label, hints) in buckets.iter().rev() {
        groups.push(SuggestGroup {
            label: label.to_string(),
            title: None,
            hints: hints.clone(),
        });
    }
    stats::SuggestInput::new(
        badge(),
        SuggestBoard {
            groups,
            hint_count: count,
            pick_count,
            pool: 1899,
            played: 1899,
            pushable: count,
        },
    )
    .with_subtitle(format!("推分 {count} 条 · 目标 12.90"))
    .with_note(format!("推分 {count} 条 · 池 1899 · 可推 {count}"))
    .with_ptt(12.68, 12.9)
}

const CHAP_PACK_CHARTS: [usize; 65] = [
    177, 94, 27, 25, 23, 20, 14, 14, 12, 12, 11, 11, 10, 10, 10, 9, 9, 9, 9, 9, 8, 8, 8, 8, 8,
    8, 7, 7, 7, 7, 7, 7, 7, 6, 6, 6, 6, 6, 6, 6, 6, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 5, 4, 4, 4,
    4, 4, 4, 3, 3, 3, 3, 3, 3, 3,
];

const CHAP_SECTIONS: [&str; 6] = ["主线", "主线 II", "支线", "联动", "Arcaea", "Variety"];

fn chap_song(index: usize) -> stats::ChapSong {
    let difficulty = match index % 4 {
        0 => Difficulty::Present,
        1 => Difficulty::Future,
        2 => Difficulty::Beyond,
        _ => Difficulty::Eternal,
    };
    let constant = 7.0 + (index % 51) as f64 * 0.1;
    let played = index % 9 != 4;
    let mut song = stats::ChapSong::new(
        format!("chap{:04}", index),
        TITLES[index % TITLES.len()],
        difficulty,
    )
    .with_level(format!("{constant:.1}"))
    .with_constant(constant)
    .with_jacket(JACKETS[index % JACKETS.len()])
    .with_played(played);
    if played {
        song = song
            .with_score(9_900_000 - (index as i64 % 13) * 15_000)
            .with_grade(match index % 4 {
                0 => Grade::Pm,
                1 => Grade::ExPlus,
                2 => Grade::Ex,
                _ => Grade::Aa,
            })
            .with_ptt(12.4 - (index % 30) as f64 * 0.1)
            .with_judgement(1_100, 1_090, (index as i64 % 4) * 2, index as i64 % 3);
    }
    song
}

fn chap_pack(pack_index: usize, charts: usize, expanded: bool, offset: &mut usize) -> stats::ChapPack {
    let mut pack = stats::ChapPack::new(
        format!("pack{pack_index:02}"),
        format!("曲包 {:02}", pack_index + 1),
        charts,
    )
    .with_owned(charts.saturating_sub(2))
    .with_cleared(charts.saturating_sub(5))
    .with_full_combo(charts.saturating_sub(9))
    .with_pure_memory(charts.saturating_sub(17))
    .with_jacket(JACKETS[pack_index % JACKETS.len()])
    .with_section(CHAP_SECTIONS[pack_index % CHAP_SECTIONS.len()])
    .with_average(9_800_000.0, 11.8)
    .with_loss(0.42);
    if expanded {
        for _ in 0..charts {
            pack = pack.with_chart(chap_song(*offset));
            *offset += 1;
        }
    }
    pack
}

fn chap_input(packs: usize, expanded: bool) -> stats::ChapInput {
    let total: usize = CHAP_PACK_CHARTS.iter().take(packs).sum();
    let note = format!("曲包 {packs} · 谱面 {total} · 已记录 640/{total}");
    let mut input = stats::ChapInput::new(badge())
        .with_subtitle(note.clone())
        .with_note(note)
        .with_expand(stats::ChapExpand::All)
        .with_totals(640, total);
    let mut offset = 0usize;
    for (pack_index, &charts) in CHAP_PACK_CHARTS.iter().take(packs).enumerate() {
        input = input.with_pack(chap_pack(pack_index, charts, expanded, &mut offset));
    }
    input
}

fn chap_focus(charts: usize) -> stats::ChapInput {
    let mut offset = 0usize;
    stats::ChapInput::new(badge())
        .with_subtitle(format!("曲包 1 · 谱面 {charts} · 已记录 640/{charts}"))
        .with_note(format!("曲包 1 · 谱面 {charts} · 已记录 640/{charts}"))
        .with_expand(stats::ChapExpand::All)
        .with_totals(640, charts)
        .with_pack(chap_pack(0, charts, true, &mut offset))
        .with_focus(0)
}

fn warm(harness: &Harness) {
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
}
