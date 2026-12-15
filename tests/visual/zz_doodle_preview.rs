use std::fs;

use aurorix_arcaea_plugin::cards::b50::{self, B50Input};
use aurorix_arcaea_plugin::cards::theme::Theme;
use aurorix_arcaea_plugin::cards::widgets::PlayerBadge;
use aurorix_arcaea_plugin::cards::harness;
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
        .with_global_rank(Some(233))
}

fn row(index: usize) -> BoardRow {
    let (song_id, title) = SONGS[index % SONGS.len()];
    let difficulty = match index % 5 {
        0 => Difficulty::Future,
        1 => Difficulty::Beyond,
        2 => Difficulty::Future,
        3 => Difficulty::Eternal,
        _ => Difficulty::Future,
    };
    let constant = 9.6 + (index % 7) as f64 * 0.3;
    let (score, far, lost, clear_type) = match index % 6 {
        0 => (10_000_000_i64, 0_i64, 0_i64, 3),
        1 => (9_954_320, 12, 0, 2),
        2 => (9_876_540, 34, 2, 1),
        3 => (9_612_780, 68, 5, 1),
        4 => (9_921_050, 26, 1, 1),
        _ => (9_734_900, 52, 0, 0),
    };
    let grade = if score >= 10_000_000 {
        Grade::Pm
    } else {
        Grade::from_score(score)
    };
    BoardRow {
        rank: index + 1,
        song_id: song_id.to_string(),
        title: title.to_string(),
        difficulty,
        constant,
        has_constant: true,
        score,
        rating: (12.91 - index as f64 * 0.052).max(9.8),
        grade,
        far,
        lost,
        normal_perfect: 24 + index as i64 % 17,
        object_amount: 1080 + index as i64 * 11,
        clear_type: Some(clear_type),
        has_judgement: true,
        band: None,
        span: 0.0,
        pressure: 0.0,
        play_at: Some(Utc.with_ymd_and_hms(2026, 11, 30, 21, 34, 56).unwrap()),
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
        .with_generated_at("2026/12/01 21:10")
        .with_friend_code("812 459 307")
        .with_rank_frame(7)
        .with_bot_rank(37, 1284)
        .with_anchor_upper(0.0)
}

#[test]
fn doodle_preview() {
    let harness = harness::Harness::new();
    let theme = Theme::by_name("doodle");
    assert_eq!(theme.name, "doodle", "涂鸦主题必须能被选中");
    let input = input(theme);
    let request = harness::request_with(b50::CARD_WIDTH, b50::CARD_HEIGHT, RenderFormat::Png);
    let bytes = harness.render(request, |kit| b50::paint(kit, &input));
    fs::write("/tmp/b50_theme_preview.png", &bytes).expect("预览图必须可写入");
    assert_eq!(
        harness::image_size(&bytes),
        Some((b50::CARD_WIDTH as u32, b50::CARD_HEIGHT as u32))
    );
    println!("preview {} bytes", bytes.len());
}
