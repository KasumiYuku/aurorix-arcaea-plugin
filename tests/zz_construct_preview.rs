use std::fs;

use aurorix_arcaea_plugin::cards::b50::{self, B50Input};
use aurorix_arcaea_plugin::cards::harness;
use aurorix_arcaea_plugin::cards::theme::Theme;
use aurorix_arcaea_plugin::cards::widgets::PlayerBadge;
use aurorix_arcaea_plugin::domain::board::BoardRow;
use aurorix_arcaea_plugin::{Difficulty, Grade};
use aurorix_render::RenderFormat;
use chrono::{TimeZone, Utc};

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
    let (score, far, lost, normal_perfect, clear_type) = match index % 10 {
        0 => (10_000_000_i64, 0_i64, 0_i64, 0_i64, 3_i32),
        1 => (9_987_540, 2, 0, 6, 2),
        2 => (9_968_210, 5, 0, 14, 2),
        3 => (9_954_120, 9, 0, 22, 5),
        4 => (9_932_040, 14, 1, 31, 4),
        5 => (9_901_330, 18, 2, 40, 1),
        6 => (9_874_560, 24, 3, 48, 1),
        7 => (9_812_900, 33, 4, 52, 4),
        8 => (9_738_640, 41, 6, 57, 5),
        _ => (9_596_780, 56, 9, 60, 0),
    };
    let grade = match score >= 10_000_000 {
        true => Grade::parse("PM").expect("PM 评级必须可解析"),
        false => Grade::from_score(score),
    };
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
        .with_bot_rank(37, 1284)
        .with_anchor_upper(0.0)
}

#[test]
fn construct_preview() {
    let harness = harness::Harness::new();
    let theme = Theme::by_name("construct");
    assert_eq!(theme.name, "construct", "构成主义主题必须能被选中");
    let data = input(theme);
    let request = b50::request(&data).with_format(RenderFormat::Png);
    let bytes = harness.render(request, |kit| b50::paint(kit, &data));
    fs::write("/tmp/b50_construct_preview.png", &bytes).expect("预览图必须可写入");
    assert!(
        harness::image_size(&bytes).is_some(),
        "预览图必须是可解码的位图"
    );
    println!("construct preview {} bytes", bytes.len());
    let mut long = input(Theme::by_name("construct"));
    long.board = Some(aurorix_arcaea_plugin::domain::board::BoardKind::Pm50);
    let request = b50::request(&long).with_format(RenderFormat::Png);
    let bytes = harness.render(request, |kit| b50::paint(kit, &long));
    fs::write("/tmp/b50_construct_long.png", &bytes).expect("长标题预览必须可写入");
}
