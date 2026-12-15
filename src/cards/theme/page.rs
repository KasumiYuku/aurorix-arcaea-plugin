#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ThemePage {
    Score,
    B50,
}

impl ThemePage {
    pub const ALL: [ThemePage; 2] = [ThemePage::Score, ThemePage::B50];

    pub fn name(self) -> &'static str {
        match self {
            ThemePage::Score => "score",
            ThemePage::B50 => "b50",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ThemePage::Score => "单曲成绩页",
            ThemePage::B50 => "B50 家族",
        }
    }

    pub fn gallery_label(self) -> &'static str {
        match self {
            ThemePage::Score => "SCORE · 单曲成绩",
            ThemePage::B50 => "B50 · 最佳成绩",
        }
    }

    pub fn parse(value: &str) -> Option<ThemePage> {
        let wanted = value.trim().to_ascii_lowercase();
        let wanted = match wanted.as_str() {
            "best50" | "b50" | "fr50" | "pm50" | "x50" | "ol50" | "nm50" | "mx50" | "0ls50" => "b50",
            other => return ThemePage::ALL.into_iter().find(|page| page.name() == other),
        };
        ThemePage::ALL
            .into_iter()
            .find(|page| page.name() == wanted)
    }
}
