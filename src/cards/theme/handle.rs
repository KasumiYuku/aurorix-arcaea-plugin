use super::*;
use std::sync::Arc;

#[derive(Clone)]
pub struct Theme {
    inner: Arc<ThemeInner>,
}

#[derive(Debug, Clone)]
pub struct ThemeInner {
    pub name: String,
    pub label: String,
    pub aliases: Vec<String>,
    pub pages: Vec<ThemePage>,
    pub backdrop: String,
    pub backdrop_fallback: String,
    pub panel: Color,
    pub panel_alt: Color,
    pub slot: Color,
    pub stripe: Color,
    pub text: Color,
    pub muted: Color,
    pub accent: Color,
    pub divider: Color,
    pub score: ScoreStyle,
    pub font_display: String,
    pub font_text: String,
    pub b50: B50Theme,
    pub digest: u64,
}

impl std::fmt::Debug for Theme {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("theme")
    }
}

impl PartialEq for Theme {
    fn eq(&self, other: &Theme) -> bool {
        Arc::ptr_eq(&self.inner, &other.inner) || self.inner.name == other.inner.name
    }
}

impl std::ops::Deref for Theme {
    type Target = ThemeInner;

    fn deref(&self) -> &ThemeInner {
        &self.inner
    }
}

impl Theme {
    pub fn official() -> Theme {
        static OFFICIAL: std::sync::OnceLock<Theme> = std::sync::OnceLock::new();
        OFFICIAL
            .get_or_init(|| {
                Theme::new(ThemeInner {
                    name: String::from("default"),
                    label: String::from(OFFICIAL_LABEL),
                    aliases: vec![
                        String::from("official"),
                        String::from("默认"),
                        String::from("原版"),
                        String::from("官方"),
                        String::from("经典"),
                    ],
                    pages: Vec::new(),
                    backdrop: String::from(OFFICIAL_BACKDROP),
                    backdrop_fallback: String::from(OFFICIAL_BACKDROP),
                    panel: Palette::OFFICIAL.panel,
                    panel_alt: Palette::OFFICIAL.panel_alt,
                    slot: Palette::OFFICIAL.slot,
                    stripe: Palette::OFFICIAL.stripe,
                    text: Palette::OFFICIAL.text,
                    muted: Palette::OFFICIAL.muted,
                    accent: Palette::OFFICIAL.accent,
                    divider: Palette::OFFICIAL.divider,
                    score: ScoreStyle::official(),
                    font_display: String::new(),
                    font_text: String::new(),
                    b50: B50Theme::official().clone(),
                    digest: 0,
                })
            })
            .clone()
    }

    pub fn new(inner: ThemeInner) -> Theme {
        Theme {
            inner: Arc::new(inner),
        }
    }

    pub fn all() -> Vec<Theme> {
        with_registry(|registry| registry.list.clone()).unwrap_or_default()
    }

    pub fn by_name(name: &str) -> Theme {
        let wanted = name.trim();
        if wanted.is_empty() || is_official_name(wanted) {
            return Theme::official();
        }
        with_registry(|registry| registry.find(wanted))
            .flatten()
            .unwrap_or_else(Theme::official)
    }

    pub fn find(name: &str) -> Option<Theme> {
        let wanted = name.trim();
        if wanted.is_empty() {
            return None;
        }
        with_registry(|registry| registry.find(wanted)).flatten()
    }

    pub fn is_official(&self) -> bool {
        self.inner.name == Theme::official().inner.name
    }

    pub fn covers(&self, page: ThemePage) -> bool {
        self.inner.pages.is_empty() || self.inner.pages.contains(&page)
    }

    pub fn asset(&self, page: ThemePage, rel: &str) -> String {
        match self.is_official() || !self.covers(page) {
            true => rel.to_string(),
            false => format!("{THEME_DIR}/{}/{rel}", self.inner.name),
        }
    }

    pub fn family(&self, family: &str) -> String {
        let declared = match family == FONT_TEXT {
            true => self.inner.font_text.as_str(),
            false => match family == FONT_DISPLAY {
                true => self.inner.font_display.as_str(),
                false => "",
            },
        };
        match declared.is_empty() {
            true => family.to_string(),
            false => declared.to_string(),
        }
    }

    pub fn b50(&self) -> &B50Theme {
        match self.is_official() || !self.covers(ThemePage::B50) {
            true => B50Theme::official(),
            false => &self.inner.b50,
        }
    }

    pub fn digest(&self) -> u64 {
        self.inner.digest
    }

    pub fn inner(&self) -> &ThemeInner {
        &self.inner
    }
}

pub fn is_official_name(name: &str) -> bool {
    matches!(
        name.trim().to_ascii_lowercase().as_str(),
        "" | "0" | "official" | "default" | "经典" | "默认" | "原版" | "官方"
    )
}
