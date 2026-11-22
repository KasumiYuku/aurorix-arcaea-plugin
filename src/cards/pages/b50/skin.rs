use crate::cards::core::tokens::{AccentColors, BandColors, ClearColors, Ink, ScoreColors};

const CLASSIC: &str = include_str!("classic.json");

pub fn classic_schema() -> serde_json::Value {
    serde_json::from_str(CLASSIC).unwrap_or_else(|_| serde_json::json!({}))
}

#[derive(Debug, Clone, PartialEq, Default, serde::Deserialize)]
pub struct B50Colors {
    pub paper: [Ink; 4],
    pub card_top: Ink,
    pub card_bottom: Ink,
    pub card_rim: Ink,
    pub card_glow: Ink,
    pub card_shadow: Ink,
    pub card_shadow_far: Ink,
    pub header_shadow: Ink,
    pub ink_name: Ink,
    pub ink_stat: Ink,
    pub ink_stat_label: Ink,
    pub ink_label: Ink,
    pub ink_title: Ink,
    pub ink_score: Ink,
    pub ink_sub: Ink,
    pub ink_faint: Ink,
    pub ink_accent: Ink,
    pub ink_white: Ink,
    pub plate_name: Ink,
    pub plate_fallback: Ink,
    pub judge_p: Ink,
    pub judge_f: Ink,
    pub judge_l: Ink,
    pub judge_num: Ink,
    pub judge_note: Ink,
    pub tick: ClearColors,
    pub score_ink: ScoreColors,
    pub art_tray: Ink,
    pub art_tray_in: Ink,
    pub art_empty: Ink,
    pub art_empty_rim: Ink,
    pub art_rim: Ink,
    pub art_inner_rim: Ink,
    pub art_glint: Ink,
    pub vignette: Ink,
    pub char_glow: Ink,
    pub band: BandColors,
    pub accent: AccentColors,
}
#[derive(Debug, Clone, Copy, PartialEq, Default, serde::Deserialize)]
pub struct B50Canvas { pub width: f32, pub height: f32 }
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
#[serde(default)]
pub struct B50Decal {
    pub text: String,
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub color: Ink,
    pub anchor: String,
}
impl Default for B50Decal {
    fn default() -> Self {
        B50Decal {
            text: String::new(),
            x: 0.0,
            y: 0.0,
            size: 12.0,
            color: Ink::rgb(0x60, 0x57, 0x6E),
            anchor: String::from("left"),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Default, serde::Deserialize)]
pub struct B50Texts {
    pub kicker: std::collections::BTreeMap<String, String>,
    pub stat_best10: String,
    pub stat_best50: String,
    pub stat_best_n: String,
    pub stat_max_ptt: String,
    pub stat_count: String,
    pub stat_anchor: String,
    pub stat_over: String,
    pub footer_left: String,
    pub footer_right_cn: String,
    pub footer_right_intl: String,
    pub decals: Vec<B50Decal>,
}
#[derive(Debug, Clone, Copy, PartialEq, Default, serde::Deserialize)]
pub struct B50Grid {
    pub columns: usize,
    pub rows_top: usize,
    pub rows_best: usize,
    pub x0: f32,
    pub dw: f32,
    pub cw: f32,
    pub ch: f32,
    pub row_dh: f32,
    pub top10_y0: f32,
    pub best10_y0: f32,
}
#[derive(Debug, Clone, Copy, PartialEq, Default, serde::Deserialize)]
pub struct B50Shadow { pub dx: f32, pub dy: f32, pub sigma: f32, pub color: Ink }
#[derive(Debug, Clone, Copy, PartialEq, Default, serde::Deserialize)]
pub struct B50Glow { pub sigma: f32, pub color: Ink, pub only_pm_fr: bool }
#[derive(Debug, Clone, Copy, PartialEq, Default, serde::Deserialize)]
pub struct B50Card {
    pub corners: [f32; 4],
    pub frame: FrameKind,
    pub stroke_width: f32,
    pub stroke: Ink,
    pub inner_width: f32,
    pub inner_inset: f32,
    pub inner_radius_inset: f32,
    pub shadow: B50Shadow,
    pub shadow_near: B50Shadow,
    pub glow: B50Glow,
    pub jacket_size: f32,
    pub jacket_radius: f32,
    pub tick_x: f32,
    pub tick_y0: f32,
    pub tick_y1: f32,
    pub tick_width: f32,
    pub tick_radius: f32,
    pub pad: f32,
    pub text_x: f32,
    pub text_r: f32,
    pub rank_y: f32,
    pub title_y: f32,
    pub score_y: f32,
    pub judge_y: f32,
    pub rank_size: f32,
    pub rank_hash_size: f32,
    pub title_size: f32,
    pub score_size: f32,
    pub score_min: f32,
    pub ptt_size: f32,
    pub judge_size: f32,
    pub judge_min: f32,
    pub aside_size: f32,
    pub tail_size: f32,
    pub corner_size: f32,
    pub chip_top: f32,
    pub chip_bottom: f32,
    pub chip_pad: f32,
    pub chip_radius: f32,
    pub chip_size: f32,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FrameKind {
    #[default]
    Rounded,
    Chamfered,
}
impl<'de> serde::Deserialize<'de> for FrameKind {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        match text.trim().to_ascii_lowercase().as_str() {
            "rounded" | "round" => Ok(FrameKind::Rounded),
            "chamfered" | "chamfer" | "blade" => Ok(FrameKind::Chamfered),
            _ => Err(serde::de::Error::custom(format!(
                "外框模式 {text} 只有 rounded 与 chamfered"
            ))),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Default, serde::Deserialize)]
pub struct B50Header {
    pub band_h: f32,
    pub drop: f32,
    pub outdent: f32,
    pub logo_x: f32,
    pub logo_y: f32,
    pub logo_w: f32,
    pub logo_cut: f32,
    pub logo_plate_from: f64,
    pub logo_plate_to: f64,
    pub logo_ink_alpha: u8,
    pub logo_ink_offset: f32,
    pub logo_rule_y: f32,
    pub logo_key: String,
    pub kicker_pad: f32,
    pub kicker_lift: f32,
    pub kicker_size: f32,
    pub kicker_spacing: f32,
}
#[derive(Debug, Clone, Copy, PartialEq, Default, serde::Deserialize)]
pub struct B50Plate {
    pub max_w: f32,
    pub right_cols: f32,
    pub name_cap: f32,
    pub cap_height: f32,
    pub name_min_ratio: f32,
    pub tail: f32,
    pub slack: f32,
    pub name_shift: f32,
    pub name_optical: f32,
    pub h: f32,
    pub inner_pad_ratio: f32,
    pub left_pad_ratio: f32,
    pub halo: f32,
    pub shadow_dy: f32,
}
#[derive(Debug, Clone, Copy, PartialEq, Default, serde::Deserialize)]
pub struct B50Avatar { pub cx: f32, pub cy: f32, pub r: f32 }
#[derive(Debug, Clone, Copy, PartialEq, Default, serde::Deserialize)]
pub struct B50Stats {
    pub top: f32,
    pub label_top: f32,
    pub value_top: f32,
    pub tick_w: f32,
    pub opacity: f32,
    pub label_size: f32,
    pub label_wide: f32,
    pub value_size: f32,
    pub value_wide: f32,
    pub gap: f32,
}
#[derive(Debug, Clone, PartialEq, Default, serde::Deserialize)]
pub struct B50Character {
    pub top: f32,
    pub height_mul: f32,
    pub gap: f32,
    pub right_pad: f32,
    pub visible_lift: f32,
    pub bottom_fade: f32,
    pub default_key: String,
}
#[derive(Debug, Clone, Copy, PartialEq, Default, serde::Deserialize)]
pub struct B50Footer { pub base_lift: f32, pub size: f32 }
#[derive(Debug, Clone, PartialEq)]
pub struct B50Theme {
    pub canvas: B50Canvas,
    pub texts: B50Texts,
    pub colors: B50Colors,
    pub grid: B50Grid,
    pub card: B50Card,
    pub header: B50Header,
    pub plate: B50Plate,
    pub avatar: B50Avatar,
    pub stats: B50Stats,
    pub character: B50Character,
    pub footer: B50Footer,
}
fn merge(base: &mut serde_json::Value, overlay: serde_json::Value) {
    if overlay.is_null() {
        return;
    }
    match (base, overlay) {
        (serde_json::Value::Object(into), serde_json::Value::Object(from)) => {
            for (key, value) in from {
                merge(into.entry(key).or_insert(serde_json::Value::Null), value);
            }
        }
        (slot, value) => *slot = value,
    }
}
fn section<T: serde::de::DeserializeOwned + Default>(base: &mut serde_json::Value, key: &str) -> T {
    let slot = base.get_mut(key).map(serde_json::Value::take).unwrap_or_default();
    match serde_json::from_value(slot) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("b50 蓝图 {key} 无效，改用空值: {error}");
            T::default()
        }
    }
}
fn hydrate(overlay: serde_json::Value) -> B50Theme {
    let mut base = serde_json::from_str(CLASSIC).unwrap_or_else(|_| serde_json::json!({}));
    merge(&mut base, overlay);
    B50Theme {
        canvas: section(&mut base, "canvas"),
        texts: section(&mut base, "texts"),
        colors: section(&mut base, "colors"),
        grid: section(&mut base, "grid"),
        card: section(&mut base, "card"),
        header: section(&mut base, "header"),
        plate: section(&mut base, "plate"),
        avatar: section(&mut base, "avatar"),
        stats: section(&mut base, "stats"),
        character: section(&mut base, "character"),
        footer: section(&mut base, "footer"),
    }
}
impl Default for B50Theme {
    fn default() -> Self { B50Theme::official().clone() }
}
impl<'de> serde::Deserialize<'de> for B50Theme {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(hydrate(serde_json::Value::deserialize(deserializer)?))
    }
}
impl B50Theme {
    pub fn official() -> &'static B50Theme {
        static OFFICIAL: std::sync::OnceLock<B50Theme> = std::sync::OnceLock::new();
        OFFICIAL.get_or_init(|| hydrate(serde_json::Value::Null))
    }
    pub fn kicker(&self, board: Option<&str>) -> &str {
        board
            .and_then(|key| self.texts.kicker.get(key))
            .or_else(|| self.texts.kicker.get("default"))
            .map(String::as_str)
            .unwrap_or("PLAYER BEST 50")
    }
}
