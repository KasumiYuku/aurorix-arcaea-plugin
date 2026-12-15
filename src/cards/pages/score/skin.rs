use std::sync::OnceLock;

const CLASSIC: &str = include_str!("classic.json");

pub const OFFICIAL_COUNT_X: f32 = 700.0;

pub const OFFICIAL_BADGE_PURE: Badge = Badge {
    w: 249.0,
    h: 45.0,
    cx: 0.0,
};

pub const OFFICIAL_BADGE_FAR: Badge = Badge {
    w: 248.0,
    h: 43.0,
    cx: 0.0,
};

pub const OFFICIAL_BADGE_LOST: Badge = Badge {
    w: 248.0,
    h: 43.0,
    cx: 0.0,
};

pub const OFFICIAL_PANEL_INK: RectF = RectF {
    x0: 20.0,
    x1: 261.0,
    y0: 156.0,
    y1: 209.0,
};

pub fn classic_schema() -> serde_json::Value {
    serde_json::from_str(CLASSIC).unwrap_or_else(|_| serde_json::json!({}))
}

pub fn score_schema() -> serde_json::Value {
    classic_schema()
        .get("score")
        .cloned()
        .unwrap_or_else(|| serde_json::json!({}))
}

#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Deserialize)]
pub struct RectF {
    pub x0: f32,
    pub x1: f32,
    pub y0: f32,
    pub y1: f32,
}

impl RectF {
    pub fn is_zero(self) -> bool {
        self == RectF::default()
    }

    pub fn tuple(self) -> (f64, f64, f64, f64) {
        (
            f64::from(self.x0),
            f64::from(self.x1),
            f64::from(self.y0),
            f64::from(self.y1),
        )
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Deserialize)]
pub struct Badge {
    pub w: f32,
    pub h: f32,
    pub cx: f32,
}

impl Badge {
    pub fn is_zero(self) -> bool {
        self.w <= 0.0 || self.h <= 0.0
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Deserialize)]
pub struct CountStyle {
    pub x: f32,
    pub dy: f32,
    pub right: f32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Deserialize)]
pub struct ScoreBadges {
    pub pure: Badge,
    pub far: Badge,
    pub lost: Badge,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JudgeStyle {
    pub label_from_art: bool,
    #[serde(rename = "badge")]
    pub badges: ScoreBadges,
    pub ink: RectF,
    pub count: CountStyle,
    pub label_right: f32,
}

impl JudgeStyle {
    pub fn official() -> JudgeStyle {
        ScoreStyle::official().judge
    }

    pub fn badge(&self, key: &str) -> Badge {
        let declared = match key {
            "far" => self.badges.far,
            "lost" => self.badges.lost,
            _ => self.badges.pure,
        };
        if declared.is_zero() {
            official_badge(key)
        } else {
            declared
        }
    }

    pub fn count_x(&self) -> f32 {
        match self.count.x > 0.0 {
            true => self.count.x,
            false => OFFICIAL_COUNT_X,
        }
    }

    pub fn count_dy(&self) -> f32 {
        self.count.dy
    }

    pub fn count_right(&self) -> Option<f32> {
        (self.count.right > 0.0).then_some(self.count.right)
    }

    pub fn label_right(&self, fallback: f64) -> f64 {
        match self.label_right > 0.0 {
            true => f64::from(self.label_right),
            false => fallback,
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PanelStyle {
    pub ink: RectF,
    #[serde(rename = "wordDX")]
    pub word_dx: f32,
}

impl PanelStyle {
    pub fn official() -> PanelStyle {
        ScoreStyle::official().panel
    }

    pub fn has_custom_ink(self) -> bool {
        !self.ink.is_zero()
    }

    pub fn ink(self) -> (f64, f64, f64, f64) {
        match self.has_custom_ink() {
            true => self.ink.tuple(),
            false => OFFICIAL_PANEL_INK.tuple(),
        }
    }

    pub fn word_dx(self) -> f64 {
        f64::from(self.word_dx)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ScoreStyle {
    pub judge: JudgeStyle,
    pub panel: PanelStyle,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct ScoreSection {
    judge: JudgeStyle,
    panel: PanelStyle,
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

fn hydrate(overlay: serde_json::Value) -> Result<ScoreStyle, serde_json::Error> {
    let mut base = score_schema();
    merge(&mut base, overlay);
    let section: ScoreSection = serde_json::from_value(base)?;
    Ok(ScoreStyle {
        judge: section.judge,
        panel: section.panel,
    })
}

impl ScoreStyle {
    pub fn official() -> ScoreStyle {
        static OFFICIAL: OnceLock<ScoreStyle> = OnceLock::new();
        *OFFICIAL.get_or_init(|| hydrate(serde_json::Value::Null).unwrap_or_default())
    }
}

impl<'de> serde::Deserialize<'de> for ScoreStyle {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        hydrate(serde_json::Value::deserialize(deserializer)?).map_err(serde::de::Error::custom)
    }
}

pub fn official_badge(key: &str) -> Badge {
    match key {
        "far" => OFFICIAL_BADGE_FAR,
        "lost" => OFFICIAL_BADGE_LOST,
        _ => OFFICIAL_BADGE_PURE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_103_official_matches_classic_and_constants() {
        let official = ScoreStyle::official();
        assert_eq!(official.judge.badges.pure, OFFICIAL_BADGE_PURE);
        assert_eq!(official.judge.badges.far, OFFICIAL_BADGE_FAR);
        assert_eq!(official.judge.badges.lost, OFFICIAL_BADGE_LOST);
        assert_eq!(official.judge.count_x(), OFFICIAL_COUNT_X);
        assert_eq!(official.judge.label_right(629.0), 629.0);
        assert!(!official.panel.has_custom_ink());
        assert_eq!(official.panel.ink(), OFFICIAL_PANEL_INK.tuple());
        assert_eq!(official.panel.word_dx(), 0.0);
        assert!(!official.judge.label_from_art);
    }

    #[test]
    fn case_104_partial_override_inherits_classic() {
        let style: ScoreStyle = serde_json::from_str(
            "{\"judge\":{\"count\":{\"x\":709,\"dy\":-3,\"right\":746},\"labelFromArt\":true},\"panel\":{\"wordDX\":12}}",
        )
        .expect("解析 score 段");
        assert!(style.judge.label_from_art);
        assert_eq!(style.judge.count_x(), 709.0);
        assert_eq!(style.judge.count_dy(), -3.0);
        assert_eq!(style.judge.count_right(), Some(746.0));
        assert_eq!(style.judge.badges.pure, OFFICIAL_BADGE_PURE);
        assert_eq!(style.panel.word_dx(), 12.0);
        assert_eq!(style.panel.ink(), OFFICIAL_PANEL_INK.tuple());
    }
}
