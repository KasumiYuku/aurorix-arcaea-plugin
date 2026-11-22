use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};

use aurorix_render::{Color, FontChain, FontWeight, TextStyle};


mod check;
mod load;
mod page;
mod route;
mod palette;
mod style;
mod handle;

pub use handle::{Theme, ThemeInner};
pub use style::{
    body_style, bold_style, chain, clear_color, difficulty_color, difficulty_deep, grade_color,
    narrow_style, number_style, style, title_style,
};

#[cfg(test)]
use crate::model::Difficulty;

pub use check::check;
#[cfg(test)]
pub(crate) use load::Manifest;
pub(crate) use load::load_theme;
pub use page::ThemePage;
pub use handle::is_official_name;
pub use route::{set_global, set_page, theme_for, ThemeSelection};
pub use palette::Palette;
pub use crate::cards::pages::score::skin::{
    Badge, CountStyle, JudgeStyle, PanelStyle, RectF, ScoreStyle,
};

pub use crate::cards::core::tokens::{AccentColors, BandColors, ClearColors, Ink, ScoreColors};
pub use crate::cards::pages::b50::skin::{
    B50Avatar, B50Canvas, B50Card, B50Character, B50Decal, B50Footer, B50Glow, B50Grid, B50Header,
    B50Plate, B50Shadow, B50Stats, B50Texts, B50Theme, FrameKind,
};

pub const FONT_TEXT: &str = "L2-Regular";

pub const FONT_DISPLAY: &str = "L2-Semibold";

pub const FONT_LIGHT: &str = "L2-Light";

pub const FONT_NUMBER: &str = "Exo-Semibold";

pub const FONT_LATIN: &str = "Exo-Medium";

pub const FONT_SCORE: &str = "GeosansLight";

pub const FONT_MONO: &str = "NotoSansMono-Medium";

pub const FONT_TYPEWRITER: &str = "LiberationMono-Regular";

pub const FONT_FALLBACK: &str = "NotoSansCJK-Regular#2";

pub const FONT_TITLE: &str = FONT_NUMBER;

pub const FONT_NARROW: &str = FONT_TEXT;

pub const FONT_NARROW_BOLD: &str = FONT_DISPLAY;

pub const FONT_BODY: &str = FONT_TEXT;

pub const FONT_BOLD: &str = FONT_DISPLAY;

pub const FONT_CJK: &str = FONT_FALLBACK;

pub const FONT_SOFT: &str = FONT_SCORE;

pub const DISPLAY_INK_SCALE: f32 = 0.93;

pub const CARD_RADIUS: f32 = 18.0;

pub const ROW_RADIUS: f32 = 12.0;

pub const SLOT_RADIUS: f32 = 10.0;

pub const THEME_DIR: &str = "themes";

pub const THEME_MANIFEST: &str = "theme.json";

pub const OFFICIAL_LABEL: &str = "默认主题";

pub const OFFICIAL_BACKDROP: &str = "background/background1.jpg";

#[derive(Clone)]
struct Registry {
    list: Vec<Theme>,
    by_name: HashMap<String, Theme>,
}

impl Registry {
    fn load(root: &Path) -> Registry {
        let mut list = Vec::new();
        let mut by_name = HashMap::new();
        let mut names: Vec<String> = std::fs::read_dir(root.join(THEME_DIR))
            .map(|entries| {
                entries
                    .flatten()
                    .filter(|entry| entry.path().is_dir())
                    .filter_map(|entry| entry.file_name().to_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        names.sort();
        for name in names {
            let Some(theme) = load_theme(root, name.as_str()) else {
                continue;
            };
            by_name.insert(name.to_ascii_lowercase(), theme.clone());
            for alias in theme.aliases.iter() {
                by_name.insert(alias.to_ascii_lowercase(), theme.clone());
            }
            by_name
                .entry(theme.label.to_ascii_lowercase())
                .or_insert_with(|| theme.clone());
            list.push(theme);
        }
        Registry { list, by_name }
    }

    fn find(&self, name: &str) -> Option<Theme> {
        self.by_name.get(&name.to_ascii_lowercase()).cloned()
    }
}

static REGISTRY: LazyLock<Mutex<Option<Registry>>> = LazyLock::new(|| Mutex::new(None));

fn with_registry<R>(body: impl FnOnce(&Registry) -> R) -> Option<R> {
    let mut guard = REGISTRY
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if guard.is_none() {
        *guard = Some(Registry::load(&crate::assets_root()));
    }
    guard.as_ref().map(body)
}

pub fn reload() {
    let mut guard = REGISTRY
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    *guard = None;
}

pub fn parse_color(value: &str) -> Option<Color> {
    let text = value.trim().trim_start_matches('#');
    if !text.chars().all(|item| item.is_ascii_hexdigit()) {
        return None;
    }
    let byte = |index: usize| -> Option<u8> {
        text.get(index..index + 2)
            .and_then(|pair| u8::from_str_radix(pair, 16).ok())
    };
    match text.len() {
        6 => Some(Color::new(byte(0)?, byte(2)?, byte(4)?, 255)),
        8 => Some(Color::new(byte(0)?, byte(2)?, byte(4)?, byte(6)?)),
        _ => None,
    }
}

thread_local! {
    static CURRENT: std::cell::RefCell<Option<Theme>> = const { std::cell::RefCell::new(None) };
}

pub struct ThemeScope(Option<Theme>);

impl Drop for ThemeScope {
    fn drop(&mut self) {
        CURRENT.with(|cell| *cell.borrow_mut() = self.0.take());
    }
}

pub fn enter(theme: Theme) -> ThemeScope {
    let previous = CURRENT.with(|cell| cell.borrow_mut().replace(theme));
    ThemeScope(previous)
}

pub fn current() -> Theme {
    CURRENT
        .with(|cell| cell.borrow().clone())
        .unwrap_or_else(Theme::official)
}

pub fn family(name: &str) -> String {
    current().family(name)
}

pub fn han_family() -> String {
    let declared = current();
    if declared.font_text.is_empty() {
        return String::from(FONT_CJK);
    }
    let alias = declared.font_text.clone();
    match covers_han(alias.as_str()) {
        true => alias,
        false => String::from(FONT_CJK),
    }
}

fn covers_han(alias: &str) -> bool {
    static COVERAGE: LazyLock<Mutex<HashMap<String, bool>>> =
        LazyLock::new(|| Mutex::new(HashMap::new()));
    let mut cache = match COVERAGE.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    if let Some(hit) = cache.get(alias) {
        return *hit;
    }
    let covered = aurorix_render::font_face(alias)
        .and_then(|face| aurorix_render::data_font_manager().typeface_at(&face.regular, 0))
        .map(|typeface| typeface.typeface().unichar_to_glyph(0x4E2D) != 0)
        .unwrap_or(false);
    cache.insert(String::from(alias), covered);
    covered
}

pub fn registry_root() -> PathBuf {
    crate::assets_root().join(THEME_DIR)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_091() {
        assert_eq!(Theme::by_name("arknights").name, "arknights");
        assert_eq!(Theme::by_name("明日方舟").name, "arknights");
        assert_eq!(Theme::by_name("glacier").name, "default");
        assert_eq!(Theme::by_name("  DEFAULT ").name, "default");
    }

    #[test]
    fn case_092() {
        let arknights = Theme::by_name("arknights");
        assert!(arknights.backdrop.starts_with("themes/arknights/"));
        assert!(Theme::official().backdrop.starts_with("background/"));
        assert_ne!(arknights.panel, Theme::official().panel);
    }

    #[test]
    fn case_093() {
        let mut seen = Vec::new();
        for difficulty in Difficulty::ALL {
            let color = difficulty_color(difficulty);
            assert!(!seen.contains(&color), "{difficulty} 的颜色和别的难度撞了");
            let deep = difficulty_deep(difficulty);
            assert!(deep.r <= color.r && deep.g <= color.g && deep.b <= color.b);
            seen.push(color);
        }
    }

    #[test]
    fn case_094() {
        use crate::cards::pages::score::skin::{
            OFFICIAL_BADGE_FAR, OFFICIAL_BADGE_PURE, OFFICIAL_COUNT_X, OFFICIAL_PANEL_INK,
        };
        let official = ScoreStyle::official();
        assert_eq!(official.judge.count_x(), OFFICIAL_COUNT_X);
        assert_eq!(official.judge.badge("pure").w, OFFICIAL_BADGE_PURE.w);
        assert_eq!(official.judge.badge("far").h, OFFICIAL_BADGE_FAR.h);
        assert!(!official.panel.has_custom_ink());
        assert_eq!(official.panel.ink(), OFFICIAL_PANEL_INK.tuple());
        assert_eq!(official.panel.word_dx(), 0.0);
        assert_eq!(official.judge.label_right(629.0), 629.0);
    }

    #[test]
    fn case_095() {
        assert_eq!(parse_color("#112233"), Some(Color::new(17, 34, 51, 255)));
        assert_eq!(parse_color("11223344"), Some(Color::new(17, 34, 51, 68)));
        assert_eq!(parse_color("#12345"), None);
        assert_eq!(parse_color("zzzzzz"), None);
        assert_eq!(parse_color(""), None);
    }

    #[test]
    fn case_097() {
        let theme = Theme::by_name("arknights");
        assert_eq!(theme.panel, Color::new(14, 15, 17, 226));
        assert_eq!(theme.accent, Color::rgb(214, 60, 60));
        assert!(theme.score.judge.label_from_art);
        assert_eq!(theme.score.judge.count_x(), 709.0);
        assert_eq!(theme.score.judge.count_dy(), -3.0);
        assert_eq!(theme.score.judge.count_right(), Some(746.0));
        assert!(theme.score.panel.has_custom_ink());
        assert_eq!(theme.score.panel.ink(), (46.0, 232.0, 170.0, 198.0));
        assert_eq!(theme.score.panel.word_dx(), 12.0);
        assert_eq!(theme.score.judge.badge("pure").w, 367.0);
        assert_eq!(theme.score.judge.badge("far").h, 56.0);
    }

    #[test]
    fn case_098() {
        let root = std::env::temp_dir().join(format!("aurorix-theme-check-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("themes/broken")).expect("建目录");
        std::fs::write(root.join("themes/broken/theme.json"), "{\"lable\":\"x\"}").expect("写清单");
        std::fs::write(root.join("themes/broken/a.png"), b"x").expect("写素材");
        let issues = check(root.as_path());
        assert!(
            issues.iter().any(|item| item.contains("lable")),
            "拼错的键必须被 check 报出来: {issues:?}"
        );
        std::fs::write(root.join("themes/broken/theme.json"), "not json").expect("写清单");
        assert!(load_theme(root.as_path(), "broken").is_none(), "非法 JSON 必须装载失败");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn case_099() {
        let root = std::env::temp_dir().join(format!("aurorix-font-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("themes/probe/fonts")).expect("建目录");
        let font = std::fs::read_dir(crate::assets_root().join("fonts"))
            .expect("读字体目录")
            .flatten()
            .map(|entry| entry.path())
            .find(|path| {
                path.extension()
                    .and_then(|ext| ext.to_str())
                    .map(|ext| ext.eq_ignore_ascii_case("ttf") || ext.eq_ignore_ascii_case("otf"))
                    .unwrap_or(false)
            })
            .expect("素材里要有一支字体");
        std::fs::copy(font.as_path(), root.join("themes/probe/fonts/probe.ttf")).expect("复制字体");
        std::fs::write(
            root.join("themes/probe/theme.json"),
            "{\"label\":\"Probe\",\"pages\":[\"score\"],\"fonts\":{\"display\":\"fonts/probe.ttf\",\"text\":\"probe.ttf\"}}",
        )
        .expect("写清单");
        let theme = load_theme(root.as_path(), "probe").expect("装载主题");
        assert_eq!(theme.font_display, "theme.probe.display");
        assert_eq!(theme.font_text, "theme.probe.text");
        assert!(aurorix_render::has_font_family("theme.probe.display"));
        {
            let _guard = enter(theme.clone());
            assert_eq!(family(FONT_TEXT), "theme.probe.text");
            assert_eq!(family(FONT_DISPLAY), "theme.probe.display");
            assert_eq!(family(FONT_NUMBER), FONT_NUMBER);
        }
        assert_eq!(family(FONT_TEXT), FONT_TEXT);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn case_096() {
        let theme = Theme::official();
        assert!(theme.is_official());
        assert!(theme.covers(ThemePage::Score));
        assert_eq!(
            theme.asset(ThemePage::Score, "result/judge/pure.png"),
            "result/judge/pure.png"
        );
        assert_eq!(
            theme.asset(ThemePage::B50, "background/background1.jpg"),
            "background/background1.jpg"
        );
        let themed = Theme::by_name("arknights");
        assert_eq!(
            themed.asset(ThemePage::Score, "result/judge/pure.png"),
            "themes/arknights/result/judge/pure.png"
        );
        assert!(!themed.covers(ThemePage::B50), "arknights 只覆盖 score");
        assert_eq!(
            themed.asset(ThemePage::B50, "background/background1.jpg"),
            "background/background1.jpg"
        );
        assert_eq!(themed.b50(), B50Theme::official());
    }

    #[test]
    fn case_100_b50_theme_defaults_match_classic_geometry() {
        let b50 = B50Theme::official();
        assert_eq!(b50.canvas.width, 1300.0);
        assert_eq!(b50.canvas.height, 1524.0);
        assert_eq!(b50.grid.columns, 5);
        assert_eq!(b50.grid.cw, 228.0);
        assert_eq!(b50.card.corners, [18.0, 18.0, 18.0, 30.0]);
        assert_eq!(b50.card.frame, FrameKind::Rounded);
        assert_eq!(b50.colors.tick.pm, Ink::rgb(0x4A, 0x90, 0xC8));
        assert_eq!(b50.colors.score_ink.pm, Ink::rgb(0x1F, 0x4E, 0x78));
        assert_eq!(b50.kicker(Some("pm50")), "PLAYER PURE MEMORY 50");
        assert_eq!(b50.kicker(None), "PLAYER BEST 50");
    }

    #[test]
    fn case_101_b50_partial_override_inherits_defaults() {
        let manifest: Manifest = serde_json::from_str(
            "{\"pages\":[\"b50\"],\"b50\":{\"canvas\":{\"width\":1000.0},\"card\":{\"frame\":\"rounded\",\"corners\":[8,8,8,8],\"glow\":{\"sigma\":6.0,\"color\":\"#9A4EC2FF\",\"only_pm_fr\":true}},\"texts\":{\"decals\":[{\"text\":\"{{name}}\",\"x\":40,\"y\":1480,\"size\":20,\"color\":\"#D14F87\"}]}}}",
        )
        .expect("解析 b50 段");
        let b50 = manifest.b50.expect("b50 段");
        assert_eq!(b50.canvas.width, 1000.0);
        assert_eq!(b50.canvas.height, 1524.0);
        assert_eq!(b50.card.frame, FrameKind::Rounded);
        assert_eq!(b50.card.corners, [8.0, 8.0, 8.0, 8.0]);
        assert_eq!(b50.card.glow.sigma, 6.0);
        assert_eq!(b50.card.glow.color, Ink::rgb(0x9A, 0x4E, 0xC2));
        assert_eq!(b50.card.stroke_width, 1.1);
        assert_eq!(b50.texts.decals.len(), 1);
        assert_eq!(b50.texts.kicker.get("pm50").map(String::as_str), Some("PLAYER PURE MEMORY 50"));
    }

    #[test]
    fn case_102_selection_round_trip() {
        let selection = ThemeSelection::parse("arknights,b50=official");
        assert_eq!(selection.global, "arknights");
        assert_eq!(selection.page(ThemePage::B50), Some("official"));
        assert_eq!(selection.render(), "arknights,b50=official");
        let scoped = ThemeSelection::parse("score=x,b50=y");
        assert_eq!(scoped.global, "");
        assert_eq!(scoped.render(), "score=x,b50=y");
    }
}
