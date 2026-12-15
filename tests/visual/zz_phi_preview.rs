use std::fs;

use aurorix_arcaea_plugin::cards::b50::{self, B50Input};
use aurorix_arcaea_plugin::cards::harness;
use aurorix_arcaea_plugin::cards::theme::Theme;
use aurorix_arcaea_plugin::cards::widgets::PlayerBadge;
use aurorix_arcaea_plugin::domain::board::BoardRow;
use aurorix_arcaea_plugin::{Difficulty, Grade};
use aurorix_render::RenderFormat;
use chrono::{TimeZone, Utc};

const GRID_SCORE: [i64; 7] = [
    9_962_100, 9_834_500, 9_602_300, 9_318_700, 8_947_200, 8_702_400, 8_120_800,
];

const SONGS: [(&str, &str); 50] = [
    ("0xe0e1ccull", "0xe0e1ccull"),
    ("abstrusedilemma", "Abstruse Dilemma"),
    ("aegleseeker", "Aegleseeker"),
    ("aethercrest", "Aether Crest"),
    ("aiueoon", "AIUEON"),
    ("alicealamode", "Alice à la mode"),
    ("alicessuitcase", "Alice's Suitcase"),
    ("aloneandlorn", "Alone & Lorn"),
    ("alterale", "AlterAle"),
    ("alterego", "Alter Ego"),
    ("angelsboundary", "Angel's Boundary"),
    ("antagonism", "Antagonism"),
    ("arcanaeden", "Arcana Eden"),
    ("arghena", "Arghena"),
    ("auxesia", "Auxesia"),
    ("awakeninruins", "Awaken In Ruins"),
    ("axiumcrisis", "Axium Crisis"),
    ("azalea", "Azalea"),
    ("balor", "Balor"),
    ("bassline", "Bassline"),
    ("beautifuldreamer", "Beautiful Dreamer"),
    ("besideyou", "Beside You"),
    ("bethere", "Be There"),
    ("blockedlibrary", "Blocked Library"),
    ("blrink", "B.L.Rink"),
    ("bluecomet", "Blue Comet"),
    ("bluerose", "Blue Rose"),
    ("bookmaker", "Bookmaker"),
    ("breachoffaith", "Breach of Faith"),
    ("capella", "Capella"),
    ("caramelpop", "Caramel Pop"),
    ("cataclysmcry", "Cataclysm Cry"),
    ("chelsea", "Chelsea"),
    ("cosmogyral", "Cosmogyral"),
    ("crimsonquartz", "Crimson Quartz"),
    ("diode", "Diode"),
    ("distortedfate", "Distorted Fate"),
    ("epitaxy", "Epitaxy"),
    ("equilibrium", "Equilibrium"),
    ("etherstrike", "Ether Strike"),
    ("evoltex", "Evoltex"),
    ("farawaylight", "Faraway Light"),
    ("gloryroad", "Glory Road"),
    ("grievouslady", "Grievous Lady"),
    ("hearditsaid", "Heard It Said"),
    ("heartjackin", "Heart Jackin'"),
    ("heavenlycaress", "Heavenly Caress"),
    ("iconoclast", "Iconoclast"),
    ("infinitedim", "Infinite Dimension"),
    ("innocence", "Innocence"),
];

const AVATAR: &str = "char_icons/阿米娅_amiya_102_icon.png";

const CHARACTER: &str = "characters/阿米娅_amiya_102.png";

const BANNER: &str = "banners/course_banner_01.png";

fn badge() -> PlayerBadge {
    PlayerBadge::new("Afkeru")
        .with_ptt(12.784)
        .with_star(6)
        .with_frame(Some(7))
        .with_subtitle("星野ゆめ")
        .with_avatar(AVATAR)
        .with_banner(BANNER)
        .with_character(CHARACTER)
        .with_global_rank(Some(1024))
}

fn row(index: usize) -> BoardRow {
    let (song_id, title) = SONGS[index % SONGS.len()];
    let difficulty = match index % 3 {
        0 => Difficulty::Future,
        1 => Difficulty::Beyond,
        _ => Difficulty::Eternal,
    };
    let constant = 8.5 + (index % 19) as f64 * 0.2;
    let slot = index % (GRID_SCORE.len() * 3);
    let score = GRID_SCORE[slot / 3];
    let (far, lost, clear_type) = match slot % 3 {
        0 => (0_i64, 0_i64, 3_i32),
        1 => (7, 0, 2),
        _ => (12, 3, 1),
    };
    let normal_perfect = (60 - far - lost).max(0);
    let grade = Grade::from_score(score);
    let object_amount = 900 + (index % 61) as i64 * 10;
    let rating = 9.0 + (constant - 8.5) / 3.6 * 4.2;
    BoardRow {
        rank: index + 1,
        song_id: song_id.to_string(),
        title: match index % 7 {
            0 => String::from("光与暗的旋律"),
            1 => String::from("テスト中文曲名"),
            _ => title.to_string(),
        },
        difficulty,
        constant,
        has_constant: true,
        score,
        rating,
        grade,
        far,
        lost,
        normal_perfect,
        object_amount,
        clear_type: Some(clear_type),
        has_judgement: true,
        band: None,
        span: 0.0,
        pressure: 0.0,
        play_at: Some(
            Utc.with_ymd_and_hms(
                2026,
                11,
                (index % 28) as u32 + 1,
                20,
                (index * 3 % 60) as u32,
                0,
            )
            .unwrap(),
        ),
        mess: 0.0,
        over_delta: 0.0,
        has_over_level: false,
        over_level: None,
        over_band: None,
        over_mess: None,
        backend_pressure: None,
    }
}

fn input(theme: Theme) -> B50Input {
    B50Input::new(badge(), theme)
        .with_best((0..30).map(row).collect())
        .with_recent((30..50).map(row).collect())
        .with_ptt(12.784)
        .with_averages(Some(12.6412), Some(12.1357), 30)
        .with_max_ptt(12.9410)
        .with_cn(true)
        .with_generated_at("2026/12/02 10:30")
        .with_friend_code("812 459 307")
        .with_rank_frame(7)
        .with_library(vec![
            b50::LibraryBand {
                label: String::from("byd"),
                played: 64,
                total: 64,
            },
            b50::LibraryBand {
                label: String::from("etr"),
                played: 123,
                total: 124,
            },
            b50::LibraryBand {
                label: String::from("ftr"),
                played: 567,
                total: 568,
            },
            b50::LibraryBand {
                label: String::from("ins"),
                played: 4,
                total: 4,
            },
        ])
        .with_bot_rank(37, 1284)
        .with_anchor_upper(0.0)
}

#[test]
fn theme_heads() {
    let harness = harness::Harness::new();
    for name in ["html", "opart"] {
        let data = input(Theme::by_name(name));
        let request = b50::request(&data).with_format(RenderFormat::Png);
        let bytes = harness.render(request, |kit| b50::paint(kit, &data));
        let path = format!("/tmp/b50_{name}_preview.png");
        fs::write(path.as_str(), &bytes).expect("预览图必须可写入");
        println!("{name} preview {} bytes", bytes.len());
    }
}

#[test]
fn phi_preview() {
    let harness = harness::Harness::new();
    let theme = Theme::by_name("phi");
    assert_eq!(theme.name, "phi", "Phigros 主题必须能被选中");
    let data = input(theme);
    let request = b50::request(&data).with_format(RenderFormat::Png);
    let bytes = harness.render(request, |kit| b50::paint(kit, &data));
    fs::write("/tmp/b50_phi_preview.png", &bytes).expect("预览图必须可写入");
    assert!(
        harness::image_size(&bytes).is_some(),
        "预览图必须是可解码的位图"
    );
    println!("phi preview {} bytes", bytes.len());
    let mut long = input(Theme::by_name("phi"));
    long.board = Some(aurorix_arcaea_plugin::domain::board::BoardKind::Pm50);
    let request = b50::request(&long).with_format(RenderFormat::Png);
    let bytes = harness.render(request, |kit| b50::paint(kit, &long));
    fs::write("/tmp/b50_phi_long.png", &bytes).expect("长标题预览必须可写入");
}

#[test]
fn phi_board_heads() {
    use aurorix_arcaea_plugin::domain::board::BoardKind;
    let harness = harness::Harness::new();
    type BoardCase<'a> = (&'a str, Option<BoardKind>, Option<(&'a str, &'a str)>);
    let cases: [BoardCase<'_>; 8] = [
        ("b50", None, None),
        ("pm50", Some(BoardKind::Pm50), Some(("PM 覆盖率", "31%"))),
        ("fr50", Some(BoardKind::Fr50), Some(("FR 覆盖率", "48%"))),
        ("x50", Some(BoardKind::X50), Some(("F + L ≤ 2", "23"))),
        ("nm50", Some(BoardKind::Nm50), Some(("平均差 PTT", "0.4213"))),
        ("mx50", Some(BoardKind::Mx50), Some(("理论值谱面", "2"))),
        ("0ls50", Some(BoardKind::ZeroLoss), Some(("0LS", "12"))),
        ("ol50", Some(BoardKind::Ol50), Some(("能力线", "12.3456"))),
    ];
    for (key, board, stat) in cases {
        let mut data = input(Theme::by_name("phi"));
        data.board = board;
        if let Some((label, value)) = stat {
            data = data.with_board_stat(label, value);
        }
        if key == "ol50" {
            data = data.with_anchor_upper(13.05).with_over_count(17);
        }
        let request = b50::request(&data).with_format(RenderFormat::Png);
        let bytes = harness.render(request, |kit| b50::paint(kit, &data));
        let path = format!("/tmp/b50_phi_{key}.png");
        fs::write(path.as_str(), &bytes).expect("榜面预览必须可写入");
        println!("{key} -> {} bytes", bytes.len());
    }
}

#[test]
fn theme_board_titles() {
    use aurorix_arcaea_plugin::domain::board::BoardKind;
    let harness = harness::Harness::new();
    for name in ["pixel", "glitch", "opart", "doodle", "construct", "graffiti", "particle", "html"] {
        for (tag, board) in [
            ("b50", None),
            ("ol50", Some(BoardKind::Ol50)),
            ("pm50", Some(BoardKind::Pm50)),
        ] {
            let mut data = input(Theme::by_name(name));
            data.board = board;
            let request = b50::request(&data).with_format(RenderFormat::Png);
            let bytes = harness.render(request, |kit| b50::paint(kit, &data));
            let path = format!("/tmp/head_{name}_{tag}.png");
            fs::write(path.as_str(), &bytes).expect("榜面标题预览必须可写入");
        }
    }
}
