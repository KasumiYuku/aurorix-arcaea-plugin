use aurorix_arcaea_plugin::cards::theme::Theme;
use aurorix_arcaea_plugin::cards::widgets::PlayerBadge;
use aurorix_arcaea_plugin::cards::{
    b50, diff, gallery, guess, lists, score, search, select, song, stats,
};
use aurorix_arcaea_plugin::domain::board::BoardRow;
use aurorix_arcaea_plugin::domain::song::Chart;
use aurorix_arcaea_plugin::domain::suggest::{suggest, SuggestCandidate};
use aurorix_arcaea_plugin::{Difficulty, Grade, Region};
use aurorix_plugin::RenderCard;
use chrono::{TimeZone, Utc};

const JACKETS: [&str; 8] = [
    "jacket_thumbs/acheron.jpg",
    "jacket_thumbs/prism_prs.jpg",
    "jacket_thumbs/conflict.jpg",
    "jacket_thumbs/aiueoon.jpg",
    "jacket_thumbs/alterego.jpg",
    "jacket_thumbs/ascent.jpg",
    "jacket_thumbs/antithese_byd.jpg",
    "jacket_thumbs/lastcelebration.jpg",
];

const TITLES: [&str; 8] = [
    "Acheron",
    "PRAGMATISM -RESURRECTION-",
    "Conflict",
    "AIUEON",
    "AlterAle",
    "Ascent",
    "Antithese",
    "Last Celebration",
];

fn case_425(index: usize) -> String {
    let key = JACKETS[index % JACKETS.len()];
    key.trim_start_matches("jacket_thumbs/")
        .trim_end_matches(".jpg")
        .to_string()
}

const SAMPLE_AVATAR: &str = "char_icons/阿米娅_amiya_102_icon.png";
const SAMPLE_CHARACTER: &str = "characters/阿米娅_amiya_102.png";
const SAMPLE_BANNER: &str = "banners/course_banner_01.png";
const SAMPLE_TIME: &str = "2025-11-20 12:34";

fn case_426() -> PlayerBadge {
    PlayerBadge::new("Afkeru")
        .with_ptt(12.34)
        .with_star(6)
        .with_frame(Some(5))
        .with_subtitle("星野ゆめ")
        .with_avatar(SAMPLE_AVATAR)
        .with_banner(SAMPLE_BANNER)
        .with_character(SAMPLE_CHARACTER)
        .with_global_rank(Some(233))
}

fn case_427(index: usize, recent: bool) -> BoardRow {
    let difficulty = match index % 4 {
        0 => Difficulty::Future,
        1 => Difficulty::Beyond,
        2 => Difficulty::Present,
        _ => Difficulty::Eternal,
    };
    BoardRow {
        rank: index + 1,
        song_id: case_425(index),
        title: TITLES[index % TITLES.len()].to_string(),
        difficulty,
        constant: 10.1 + (index % 9) as f64 * 0.1,
        has_constant: true,
        score: 9_800_000 + (index as i64 % 20) * 9_000,
        rating: 11.2 + (index % 7) as f64 * 0.13,
        grade: Grade::ExPlus,
        far: (index as i64 % 5) * 2,
        lost: index as i64 % 3,
        normal_perfect: 18,
        object_amount: 1100 + index as i64 * 7,
        clear_type: if recent { Some(1) } else { Some(0) },
        has_judgement: true,
        band: None,
        span: 0.0,
        pressure: 0.0,
        play_at: Some(Utc.with_ymd_and_hms(2025, 11, 20, 12, 34, 56).unwrap()),
        mess: 0.0,
        over_delta: 0.0,
        has_over_level: false,
        over_level: None,
        over_band: None,
        over_mess: None,
        backend_pressure: None,
    }
}

fn case_254(index: usize) -> SuggestCandidate {
    SuggestCandidate::new(
        format!("song-{index:02}"),
        TITLES[index % TITLES.len()],
        if index.is_multiple_of(2) {
            Difficulty::Future
        } else {
            Difficulty::Beyond
        },
        11.4 + (index % 6) as f64 * 0.1,
        1250 + index as i64 * 9,
    )
}

fn case_428() -> Vec<Chart> {
    vec![
        Chart::new(Difficulty::Past, "6", 6.5),
        Chart::new(Difficulty::Present, "8", 8.4),
        Chart::new(Difficulty::Future, "10", 10.4),
        Chart::new(Difficulty::Beyond, "11", 11.2),
    ]
}

pub fn b50_input_for(theme: Theme) -> b50::B50Input {
    let mut input = b50_input(&case_426());
    input.theme = theme;
    input
}

pub fn score_input_for(theme: Theme) -> score::ScoreInput {
    let mut input = score_input();
    input.theme = theme;
    input
}

fn b50_input(badge: &PlayerBadge) -> b50::B50Input {
    b50::B50Input {
        badge: badge.clone(),
        theme: Theme::official(),
        board: None,
        best: (0..50).map(|i| case_427(i, false)).collect(),
        recent: (0..10).map(|i| case_427(i + 50, true)).collect(),
        ptt: Some(12.34),
        note: String::new(),
        generated_at: Some(SAMPLE_TIME.to_string()),
        rank_frame: Some(7),
        board_stat: None,
        library: None,
        anchor_upper: 0.0,
        over_count: None,
        cn: true,
        friend_code: String::new(),
        best10_avg: None,
        best50_avg: None,
        best_count: None,
        max_ptt: None,
        bot_rank: None,
        bot_total: None,
    }
}

fn score_input() -> score::ScoreInput {
    score::ScoreInput {
        badge: case_426(),
        theme: Theme::official(),
        song_id: String::from("acheron"),
        title: String::from("Acheron"),
        artist: String::from("sasakure.UK"),
        difficulty: Difficulty::Future,
        constant: Some(10.4),
        level: String::new(),
        score: 9_912_345,
        grade: Grade::ExPlus,
        pure: 1043,
        far: 7,
        lost: 1,
        judged: true,
        shiny_perfect: Some(886),
        normal_perfect: Some(157),
        rating: 12.6,
        ptt: Some(12.34),
        rating_frame: Some(7),
        ptt_delta: Some(0.03),
        previous_rating: Some(12.31),
        health: None,
        modifier: None,
        clear_type: Some(0),
        skill: String::from("回忆率上限提升 20%"),
        jacket: Some(JACKETS[0].to_string()),
        play_at: Some(Utc.with_ymd_and_hms(2025, 11, 20, 12, 34, 56).unwrap()),
        note: String::new(),
    }
}

fn song_input() -> song::SongInput {
    song::SongInput {
        song_id: String::from("acheron"),
        title: String::from("Acheron"),
        title_ja: String::from("アケローン"),
        aliases: vec![String::from("黑河"), String::from("阿刻戎")],
        artist: String::from("sasakure.UK"),
        bpm: 197.0,
        bpm_label: None,
        release: String::from("2026-01-01"),
        duration: 162,
        pack_id: String::from("single"),
        pack_name: String::from("Memory Archive"),
        pack_name_zh: String::from("回忆档案馆"),
        jacket: Some(JACKETS[0].to_string()),
        charts: case_428(),
        ratings: vec![(Difficulty::Future, Grade::ExPlus)],
        theme: Theme::official(),
        footer_note: String::new(),
        cells: Some(vec![
            (String::from("BPM"), String::from("197")),
            (String::from("时长"), String::from("2:42")),
            (String::from("物量"), String::from("1127")),
            (String::from("谱师"), String::from("Nightmare")),
        ]),
        boards: Some(
            [Difficulty::Past, Difficulty::Present, Difficulty::Future]
                .into_iter()
                .map(|difficulty| song::SongBoard {
                    difficulty,
                    rows: (0..3)
                        .map(|i| song::SongBoardRow {
                            name: format!("玩家 {i}"),
                            avatar: Some(SAMPLE_AVATAR.to_string()),
                            grade: String::from("EX+"),
                            score: 9_950_000 + i as i64 * 9_000,
                            rating: 12.4 + i as f64 * 0.1,
                            has_rating: true,
                            rating_frame: 7,
                            rating_accent: 1,
                            perfect: 1020,
                            normal_perfect: 90,
                            far: 12,
                            lost: 1,
                            judgement: true,
                        })
                        .collect(),
                })
                .collect(),
        ),
    }
}

fn select_input() -> select::SelectInput {
    select::SelectInput {
        song_id: String::from("acheron"),
        title: String::from("Acheron"),
        artist: String::from("sasakure.UK"),
        pack_id: String::from("single"),
        pack_name: String::from("Memory Archive"),
        pack_name_zh: String::from("回忆档案馆"),
        jacket: Some(JACKETS[0].to_string()),
        backdrop: Some(String::from("background/background1.jpg")),
        charts: case_428(),
        selected: Difficulty::Future,
        score: Some(9_912_345),
        grade: Some(Grade::ExPlus),
        pack_count: 42,
        clear_count: 17,
        pure_count: 6,
        total_count: 68,
        retry_hint: String::from("输入 /a rand 重抽"),
        roll: String::from("seed-20251120"),
        theme: Theme::official(),
        footer_note: String::new(),
        rows: Some(
            (0..5)
                .map(|i| select::SelectRow {
                    title: TITLES[i].to_string(),
                    song_id: case_425(i),
                    artist: String::from("Various"),
                    difficulty: Difficulty::Future,
                    level: String::from("10"),
                    constant: 10.1 + i as f64 * 0.1,
                    has_constant: true,
                    selected: i == 2,
                    clear: 'P',
                    grade: String::from("EX+"),
                    bpm: format!("{}", 160 + i * 12),
                })
                .collect(),
        ),
        levels: Some(vec![
            String::from("6"),
            String::from("8"),
            String::from("10"),
            String::from("11"),
        ]),
        page_title: Some(String::from("随机选曲")),
        pack_title: Some(String::from("Memory Archive")),
        player: Some(select::SelectPlayer {
            name: String::from("Afkeru"),
            ptt: 12.34,
            rating_frame: 7,
            rating_accent: 1,
            global_rank: Some(1234),
            banner: Some(SAMPLE_BANNER.to_string()),
            avatar: Some(SAMPLE_AVATAR.to_string()),
        }),
    }
}

fn search_input() -> search::SearchInput {
    search::SearchInput {
        query: String::from("arc"),
        hits: (0..9)
            .map(|i| search::SearchHit {
                song_id: case_425(i),
                title: TITLES[i % TITLES.len()].to_string(),
                artist: String::from("Various"),
                jacket: Some(JACKETS[i % JACKETS.len()].to_string()),
                charts: case_428(),
                group: None,
                active: Some(Difficulty::Future),
            })
            .collect(),
        truncated: 0,
        theme: Theme::official(),
        footer_note: String::new(),
        head: Some(String::from("arc")),
        note: Some(String::from("按相关度排序")),
    }
}

fn guess_input() -> guess::GuessInput {
    guess::GuessInput {
        stage: guess::GuessStage::Question,
        round: 3,
        song_id: String::from("acheron"),
        title: String::from("Acheron"),
        artist: String::from("sasakure.UK"),
        jacket: Some(JACKETS[0].to_string()),
        hints: Vec::new(),
        answer: String::from("Acheron"),
        correct: true,
        cost: 3,
        theme: Theme::official(),
        footer_note: String::new(),
        seed: Some(20251120),
        recipe: aurorix_fx::compose(20251120),
        fx: aurorix_fx::stage(20251120, 6),
        code: Some(String::from("1A2B3C")),
    }
}

fn list_input(badge: &PlayerBadge) -> lists::ListInput {
    lists::ListInput {
        title: String::from("定数 10 曲目清单"),
        subtitle: String::from("全部成绩 · 单曲 PTT降序 · 前 14 条"),
        theme: Theme::official(),
        backdrop: String::new(),
        badge: badge.clone(),
        entries: (0..14)
            .map(|i| lists::ListEntry {
                song_id: case_425(i),
                title: TITLES[i % TITLES.len()].to_string(),
                artist: String::from("Various"),
                difficulty: Difficulty::Future,
                level: String::from("10"),
                constant: 10.1 + i as f64 * 0.05,
                has_constant: true,
                score: 9_800_000 + i as i64 * 7_000,
                has_score: true,
                has_judgement: true,
                perfect: 1_000 - i as i64,
                shiny: 900,
                far: i as i64,
                lost: 0,
                loss: Some(120.0 + i as f64),
                grade: Some(Grade::ExPlus),
                clear_type: Some(0),
                jacket: Some(JACKETS[i % JACKETS.len()].to_string()),
            })
            .collect(),
        note: String::new(),
    }
}

fn table_input(badge: &PlayerBadge) -> lists::TableInput {
    lists::TableInput {
        title: String::from("定数表"),
        subtitle: String::new(),
        library: 1899,
        theme: Theme::official(),
        badge: badge.clone(),
        mode: lists::TableMode::Charts,
        songs: Vec::new(),
        sheets: [9.0, 9.1, 9.2]
            .into_iter()
            .map(|base| lists::TableSheet {
                band: lists::table_band_label(base),
                charts: (0..7)
                    .map(|i| lists::TableChart {
                        song_id: case_425((base * 10.0) as usize + i),
                        title: TITLES[((base * 10.0) as usize + i) % TITLES.len()].to_string(),
                        difficulty: Difficulty::Future,
                        constant: base,
                        has_constant: true,
                        score: 9_700_000 + i as i64 * 12_000,
                        has_score: !i.is_multiple_of(3),
                        jacket: Some(
                            JACKETS[((base * 10.0) as usize + i) % JACKETS.len()].to_string(),
                        ),
                    })
                    .collect(),
            })
            .collect(),
        note: String::new(),
    }
}

fn ahv_input(badge: &PlayerBadge) -> lists::AhvInput {
    lists::AhvInput {
        title: String::from("成就表"),
        subtitle: String::from("定数 12.0"),
        theme: Theme::official(),
        badge: badge.clone(),
        records: (0..18)
            .map(|i| lists::AhvRecord {
                song_id: case_425(i),
                title: TITLES[i % TITLES.len()].to_string(),
                difficulty: Difficulty::Future,
                constant: 10.2 + (i % 5) as f64 * 0.1,
                has_constant: true,
                score: 9_800_000 + i as i64 * 6_000,
                score_max: 10_000_000,
                far: (i as i64 % 4) * 3,
                lost: i as i64 % 2,
                has_judgement: !i.is_multiple_of(5),
                clear_type: Some(i as i32 % 3),
                grade: Some(aurorix_arcaea_plugin::domain::ptt::grade_for(
                    9_800_000 + i as i64 * 6_000,
                    (i as i64 % 4) * 3,
                    i as i64 % 2,
                    !i.is_multiple_of(5),
                )),
                jacket: Some(JACKETS[i % JACKETS.len()].to_string()),
                pure: Some(1020),
                shiny: Some(880),
                rating: Some(12.4),
                loss: Some(0.4),
            })
            .collect(),
        note: String::new(),
        generated_at: Some(SAMPLE_TIME.to_string()),
    }
}

fn stats_input(badge: &PlayerBadge) -> stats::StatsInput {
    stats::StatsInput {
        title: String::from("9 - 15 区间成绩"),
        note: String::from("命中 42 条 · 已收录 512 张谱面成绩"),
        backdrop: String::new(),
        badge: badge.clone(),
        bands: vec![
            stats::StatsBand {
                name: String::from("FTR"),
                total: 120,
                played: 96,
                cleared: 88,
                full_combo: 41,
                pm: 12,
                avg_score: 9_642_310.0,
            },
            stats::StatsBand {
                name: String::from("BYD"),
                total: 40,
                played: 18,
                cleared: 15,
                full_combo: 6,
                pm: 1,
                avg_score: 9_512_880.0,
            },
        ],
        consts: (0..12)
            .map(|i| stats::StatsConst {
                constant: 9.0 + i as f64 * 0.1,
                total: 24 + i * 2,
                played: 18 + i,
            })
            .collect(),
        const_note: String::from("已截断 12 档"),
        grades: [("EX+", 3), ("EX", 21), ("AA", 44), ("A", 31), ("B", 9)]
            .into_iter()
            .map(|(name, count)| stats::StatsGrade {
                name: String::from(name),
                count,
            })
            .collect(),
        short_title: String::from("短板"),
        short: (0..8usize)
            .map(|i| stats::StatsRow {
                song_id: case_425(i),
                title: TITLES[i % TITLES.len()].to_string(),
                diff: String::from("FTR"),
                constant: 10.4 + i as f64 * 0.1,
                known: true,
                score: 9_720_000 - i as i64 * 9_000,
                grade: String::from("EX"),
                next: String::from("EX+"),
                need: 12_000 + i as i64 * 1_000,
            })
            .collect(),
        short_note: String::new(),
    }
}

fn suggest_input(badge: &PlayerBadge) -> stats::SuggestInput {
    stats::SuggestInput::new(
        badge.clone(),
        suggest(
            &(0..14).map(case_254).collect::<Vec<SuggestCandidate>>(),
            0.08,
            4,
        ),
    )
}

fn chap_input(badge: &PlayerBadge) -> stats::ChapInput {
    stats::ChapInput {
        title: String::from(""),
        subtitle: String::from("曲包 3 · 谱面 18 · 已记录 15 · 覆盖 83% · 通关 12 · 失败 3"),
        theme: Theme::official(),
        badge: badge.clone(),
        packs: (0..3)
            .map(|p| stats::ChapPack {
                pack_id: format!("pack-{p}"),
                name: format!("曲包 {p}"),
                song_count: 6,
                owned: 5,
                cleared: 4,
                full_combo: 3,
                pure_memory: 2,
                jackets: vec![JACKETS[p].to_string()],
                charts: (0..6)
                    .map(|i| stats::ChapSong {
                        song_id: case_425(p + i),
                        title: TITLES[(p + i) % TITLES.len()].to_string(),
                        difficulty: Difficulty::Future,
                        level: String::from("10"),
                        constant: Some(10.3),
                        jacket: JACKETS[(p + i) % JACKETS.len()].to_string(),
                        score: 9_800_000 + i as i64 * 8_000,
                        grade: Some(Grade::ExPlus),
                        ptt: 11.8,
                        played: i != 5,
                        perfect: 1200,
                        shiny_perfect: 1100,
                        near: 12,
                        miss: 0,
                        loss: (i != 5).then_some(123.456),
                    })
                    .collect(),
                section: String::new(),
                avg_score: 0.0,
                avg_ptt: 0.0,
                loss: 0.0,
            })
            .collect(),
        expand: stats::ChapExpand::All,
        totals: None,
        focus: None,
        note: String::from("Generated At 11-29 09:22"),
    }
}

fn trend_input(badge: &PlayerBadge) -> stats::TrendInput {
    stats::TrendInput {
        title: String::from("潜力值趋势"),
        subtitle: String::from("11-01 → 11-12 · 12 天 · 12 个记录点"),
        theme: Theme::official(),
        backdrop: String::from("lastcelebration"),
        badge: badge.clone(),
        points: (0..12)
            .map(|i| {
                let day = match i {
                    0..=2 => 1,
                    3..=5 => 2,
                    other => other - 2,
                };
                let hour = 9 + (i % 3) * 3;
                let minute = (i * 7) % 60;
                stats::TrendPoint {
                    label: format!("2025-11-{day:02} {hour:02}:{minute:02}"),
                    value: 12.0 + i as f64 * 0.04,
                    date: format!("2025-11-{day:02}"),
                    time: format!("{hour:02}:{minute:02}"),
                    minute: (day as i64 * 24 + hour as i64) * 60 + minute as i64,
                }
            })
            .collect(),
        note: String::new(),
        span: Some(String::from("12 天 · 12 个记录点")),
        rank: Some(1234),
        rank_total: Some(56789),
        peak: Some(12.44),
        recent7: Some(0.12),
        recent30: Some(0.28),
        records: Some(12),
        hidden: false,
        frame: Some(5),
        bounds: vec![3.49, 6.99, 9.99, 10.99, 11.99, 12.49, 12.99, 13.5],
    }
}

fn his_input(badge: &PlayerBadge) -> stats::HisInput {
    stats::HisInput {
        title: String::from("历史记录"),
        subtitle: String::from("Acheron · FTR"),
        theme: Theme::official(),
        badge: badge.clone(),
        song_id: String::from("acheron"),
        song_title: String::from("Acheron"),
        artist: String::from("sasakure.UK"),
        jacket: Some(JACKETS[0].to_string()),
        sections: vec![
            stats::HisSection::new(Difficulty::Future)
                .with_constant(10.4)
                .with_records(
                    (0..8)
                        .map(|i| stats::HisRecord {
                            normal_perfect: 0,
                            label: format!("11-{:02} 12:34", i + 1),
                            score: 9_800_000 + i as i64 * 11_000,
                            delta: if i == 0 { 0 } else { 11_000 },
                            ptt: 12.1 + i as f64 * 0.02,
                            perfect: 1020 + i as i64,
                            far: 20 - i as i64,
                            lost: i as i64,
                            grade: Some(Grade::ExPlus),
                            clear_type: Some(0),
                        })
                        .collect(),
                ),
        ],
        note: String::new(),
        omitted: String::new(),
    }
}

fn me_input(badge: &PlayerBadge) -> gallery::MeInput {
    gallery::MeInput {
        title: String::from("我的档案"),
        subtitle: String::from("绑定与成绩概览"),
        theme: Theme::official(),
        badge: badge.clone(),
        user_id: String::from("10001"),
        region: Region::Cn,
        joined: String::from("2024-03-01"),
        updated: String::from(SAMPLE_TIME),
        best_average: 12.61,
        best: (0..6)
            .map(|i| gallery::MeScore {
                title: TITLES[i].to_string(),
                difficulty: Difficulty::Future,
                constant: 10.4,
                score: 9_900_000 + i as i64 * 4_000,
                ptt: 12.7 - i as f64 * 0.03,
                grade: Some(Grade::ExPlus),
                jacket: Some(JACKETS[i].to_string()),
            })
            .collect(),
        recent: (0..6)
            .map(|i| gallery::MeScore {
                title: TITLES[(i + 2) % TITLES.len()].to_string(),
                difficulty: Difficulty::Beyond,
                constant: 11.2,
                score: 9_850_000 + i as i64 * 3_000,
                ptt: 12.2,
                grade: Some(Grade::Ex),
                jacket: Some(JACKETS[(i + 2) % JACKETS.len()].to_string()),
            })
            .collect(),
        note: String::new(),
        curve: Some(gallery::MeCurve {
            points: (0..30)
                .map(|i| gallery::MeCurvePoint {
                    at: 1_760_000_000 + i as i64 * 86_400,
                    ptt: 11.4 + i as f64 * 0.03,
                })
                .collect(),
            peak: 12.61,
            peak_at: Some(1_762_592_000),
            recent7: Some(0.12),
            recent30: Some(0.34),
            records30: Some(128),
            first: Some(1_710_000_000),
            last: Some(1_762_592_000),
        }),
        pm_small_p: 3487,
        bands: Some(
            [
                (Difficulty::Ins, 6, 5, 4, 2, 1),
                (Difficulty::Beyond, 30, 22, 12, 4, 1),
                (Difficulty::Eternal, 8, 6, 4, 2, 0),
                (Difficulty::Future, 120, 110, 88, 40, 12),
                (Difficulty::Present, 60, 58, 50, 30, 10),
                (Difficulty::Past, 42, 42, 40, 30, 12),
            ]
            .into_iter()
            .map(|(kind, total, played, cleared, fc, pm)| gallery::MeBand {
                kind,
                name: kind.as_str().to_string(),
                played,
                total,
                cleared,
                full_combo: fc,
                pm,
                ex_plus: cleared.saturating_sub(4),
                ex: cleared.saturating_sub(2),
                loss_played: f64::from(played) * 137.421,
                loss_total: f64::from(total) * 291.337,
            })
            .collect(),
        ),
        scatter: Some(gallery::MeScatter {
            bins: (0..6)
                .map(|i| gallery::MeBin {
                    constant: 9.0 + i as f64 * 0.6,
                    low: 9.0 + i as f64 * 0.6,
                    high: 9.6 + i as f64 * 0.6,
                    avg: 9.3 + i as f64 * 0.6,
                    count: 12 - i,
                })
                .collect(),
            max_ptt: 12.5,
            avg_ptt: Some(11.2),
            ability: Some(11.6),
        }),
        board: Some(gallery::MeBoard {
            total: 342,
            gap: Some(137.5),
            metric: gallery::BoardMetric::Loss,
            rows: (0..10)
                .map(|i| gallery::MeBoardRow {
                    rank: i + 1,
                    name: format!("玩家 {:02}", i + 1),
                    avatar: Some(SAMPLE_AVATAR.to_string()),
                    ptt: Some(12.9 - i as f64 * 0.06),
                    loss: Some(289_420.0 - i as f64 * 137.5),
                    rating_frame: Some(7),
                    rating_accent: Some(1),
                    global_rank: None,
                    me: i == 3,
                })
                .collect(),
        }),
        changes: Some(
            (0..5)
                .map(|i| gallery::MeChange {
                    title: TITLES[i].to_string(),
                    diff: String::from("FTR"),
                    old_score: Some(9_800_000),
                    new_score: 9_850_000 + i as i64 * 5_000,
                    at: Some(1_762_592_000 - i as i64 * 86_400),
                    jacket: Some(JACKETS[i].to_string()),
                })
                .collect(),
        ),
        rating_frame: Some(7),
        rating_accent: Some(1),
    }
}

pub fn me_input_for(region: Region) -> gallery::MeInput {
    let mut input = me_input(&case_426());
    input.region = region;
    if let Some(board) = input.board.as_mut() {
        board.metric = gallery::BoardMetric::of(region);
        if region.is_cn() {
            board.rows = board
                .rows
                .iter()
                .enumerate()
                .map(|(index, row)| gallery::MeBoardRow {
                    loss: Some(1_000.0 + index as f64 * 12.0),
                    ..row.clone()
                })
                .collect();
            board.gap = Some(-0.06);
        }
    }
    input
}

fn char_input() -> gallery::CharInput {
    gallery::CharInput {
        title: String::from("搭档一览"),
        subtitle: String::from("共 24 位"),
        theme: Theme::official(),
        cells: (0..12usize)
            .map(|i| gallery::CharCell {
                name: format!("搭档 {i}"),
                label: String::from("平衡型"),
                thumb: String::from("char_thumbs/71u_s1.png"),
                art: String::from(SAMPLE_CHARACTER),
                unlocked: !i.is_multiple_of(4),
            })
            .collect(),
        group: String::from("全部"),
        note: String::new(),
    }
}

fn banner_input() -> gallery::BannerInput {
    gallery::BannerInput {
        title: String::from("背景一览"),
        subtitle: String::from("课程背景"),
        theme: Theme::official(),
        cells: (0..8usize)
            .map(|i| gallery::BannerCell {
                key: format!("banners/course_banner_{:02}.png", i % 4 + 1),
                label: format!("课程背景 {}", i + 1),
                unlocked: !i.is_multiple_of(3),
            })
            .collect(),
        group: String::from("全部"),
        note: String::new(),
    }
}

fn theme_input() -> gallery::ThemeInput {
    gallery::ThemeInput {
        title: String::from("主题"),
        subtitle: String::from("当前 1 / 2"),
        theme: Theme::official(),
        hint: String::new(),
        sections: vec![
            gallery::ThemeSection::new("SCORE", 1.512).with_entries(vec![
                gallery::ThemeEntry::new(Theme::official().name.clone(), "默认初始主题")
                    .with_number(1)
                    .with_preview("previews/score-default.jpg")
                    .with_active(true),
                gallery::ThemeEntry::new(Theme::by_name("arknights").name.clone(), "Arknights")
                    .with_number(2)
                    .with_preview("previews/score-arknights.jpg"),
            ]),
            gallery::ThemeSection::new("B50", 0.853).with_entries(vec![
                gallery::ThemeEntry::new(Theme::official().name.clone(), "默认初始主题")
                    .with_number(1)
                    .with_preview("previews/b50-default.jpg"),
            ]),
        ],
        note: String::new(),
    }
}

fn diff_input(badge: &PlayerBadge) -> diff::DiffInput {
    let rows = [
        (
            "acheron",
            "Acheron",
            Difficulty::Future,
            10.9,
            Some(1234),
            10_012_345,
            Some(12.61),
            Some(0.12),
        ),
        (
            "prism_prs",
            "PRAGMATISM -RESURRECTION-",
            Difficulty::Beyond,
            10.6,
            None,
            9_980_000,
            Some(11.20),
            None,
        ),
        (
            "conflict",
            "Conflict",
            Difficulty::Present,
            8.3,
            Some(-210),
            9_876_543,
            Some(9.87),
            Some(-0.04),
        ),
        (
            "fractureray",
            "Fracture Ray",
            Difficulty::Future,
            10.8,
            Some(3400),
            10_023_456,
            Some(12.74),
            Some(0.31),
        ),
        (
            "grievouslady",
            "Grievous Lady",
            Difficulty::Future,
            11.0,
            Some(0),
            9_999_999,
            Some(12.30),
            None,
        ),
        (
            "tempestissimo",
            "Tempestissimo",
            Difficulty::Ins,
            10.7,
            Some(-88),
            9_950_000,
            Some(11.80),
            Some(-0.01),
        ),
        (
            "saikyostronger",
            "最強 STRONGER",
            Difficulty::Future,
            10.5,
            Some(15000),
            9_871_234,
            Some(10.44),
            Some(0.52),
        ),
        (
            "worldvanquisher",
            "World Vanquisher",
            Difficulty::Eternal,
            8.7,
            None,
            10_000_000,
            Some(11.02),
            None,
        ),
    ];
    let mut input = diff::DiffInput::new(badge.clone(), 7)
        .with_summary(8, 8, Some(0.18))
        .with_created(SAMPLE_TIME.to_string());
    for (index, (id, title, difficulty, constant, delta, score, ptt, ptt_delta)) in
        rows.into_iter().enumerate()
    {
        input = input.with_entry(
            diff::DiffEntry::new(id, title, difficulty)
                .with_constant(Some(constant))
                .with_score(score)
                .with_delta(delta)
                .with_rating(ptt)
                .with_rating_delta(ptt_delta)
                .with_loss(Some(4.3))
                .with_judgement(1050, 998, 12, 3)
                .with_at(Some(format!("0{}-14 21:0{index}", index + 1))),
        );
    }
    input
}

pub fn scenarios() -> Vec<(String, RenderCard)> {
    let badge = case_426();
    let score_input = score_input_for(Theme::official());
    let dark_score = score_input_for(Theme::by_name("arknights"));

    vec![
        (
            String::from("01-b50.png"),
            b50::card(b50_input_for(Theme::official())),
        ),
        (
            String::from("02-score.png"),
            score::score_card(score_input.clone()),
        ),
        (
            String::from("03-recent.png"),
            score::recent_card(score_input),
        ),
        (
            String::from("20-score-arknights.png"),
            score::score_card(dark_score),
        ),
        (String::from("04-song.png"), song::card(song_input())),
        (String::from("05-rand.png"), select::card(select_input())),
        (
            String::from("06-search.png"),
            search::card(search_input()),
        ),
        (String::from("07-guess.png"), guess::card(guess_input())),
        (String::from("08-list.png"), lists::card(list_input(&badge))),
        (
            String::from("09-table.png"),
            lists::table_card(table_input(&badge)),
        ),
        (
            String::from("10-ahv.png"),
            lists::ahv_card(ahv_input(&badge)),
        ),
        (
            String::from("11-stats.png"),
            stats::stats_card(stats_input(&badge)),
        ),
        (
            String::from("12-suggest.png"),
            stats::suggest_card(suggest_input(&badge)),
        ),
        (
            String::from("13-chap.png"),
            stats::chap_card(chap_input(&badge)),
        ),
        (
            String::from("14-trend.png"),
            stats::trend_card(trend_input(&badge)),
        ),
        (
            String::from("15-his.png"),
            stats::his_card(his_input(&badge)),
        ),
        (String::from("16-me.png"), gallery::card(me_input(&badge))),
        (
            String::from("17-char.png"),
            gallery::char_card(char_input()),
        ),
        (
            String::from("18-banner.png"),
            gallery::banner_card(banner_input()),
        ),
        (
            String::from("19-theme.png"),
            gallery::theme_card(theme_input()),
        ),
        (
            String::from("20-diff.png"),
            diff::diff_card(diff_input(&badge)),
        ),
    ]
}
