use arc_contract::facts::{ChartFacts, ChartView};

use crate::model::Difficulty;

#[derive(Debug, Clone, PartialEq)]
pub struct ChartProbe {
    pub title: String,
    pub difficulty: Difficulty,
    pub level: String,
    pub constant: f64,
    pub has_constant: bool,
    pub bpm: Option<(f64, f64)>,
    pub note: i64,
    pub designer: String,
    pub artist: String,
    pub set: String,
    pub pack_name: String,
    pub pack_name_zh: String,
    pub pack_aliases: Vec<String>,
    pub aliases: Vec<String>,
    pub deleted: bool,
}

impl ChartProbe {
    pub fn new(title: impl Into<String>, difficulty: Difficulty, constant: f64) -> Self {
        Self {
            title: title.into(),
            difficulty,
            level: String::new(),
            constant,
            has_constant: constant > 0.0,
            bpm: None,
            note: 0,
            designer: String::new(),
            artist: String::new(),
            set: String::new(),
            pack_name: String::new(),
            pack_name_zh: String::new(),
            pack_aliases: Vec::new(),
            aliases: Vec::new(),
            deleted: false,
        }
    }

    pub fn with_level(mut self, level: impl Into<String>) -> Self {
        self.level = level.into();
        self
    }

    pub fn with_bpm(mut self, bpm: f64) -> Self {
        self.bpm = (bpm > 0.0).then_some((bpm, bpm));
        self
    }

    pub fn with_bpm_text(mut self, raw: &str) -> Self {
        self.bpm = arc_contract::parse_bpm(raw);
        self
    }

    pub fn with_note(mut self, note: i64) -> Self {
        self.note = note;
        self
    }

    pub fn with_designer(mut self, designer: impl Into<String>) -> Self {
        self.designer = designer.into();
        self
    }

    pub fn with_artist(mut self, artist: impl Into<String>) -> Self {
        self.artist = artist.into();
        self
    }

    pub fn with_aliases(mut self, aliases: &[String]) -> Self {
        self.aliases = aliases.to_vec();
        self
    }

    pub fn with_pack(mut self, id: &str, name: &str, name_zh: &str, aliases: &[String]) -> Self {
        self.set = id.to_string();
        self.pack_name = name.to_string();
        self.pack_name_zh = name_zh.to_string();
        self.pack_aliases = aliases.to_vec();
        self
    }

    pub fn with_deleted(mut self, deleted: bool) -> Self {
        self.deleted = deleted;
        self
    }
}

impl ChartView for ChartProbe {
    fn facts(&self) -> ChartFacts<'_> {
        let difficulty = self.difficulty.to_contract();
        ChartFacts {
            id: "",
            title: &self.title,
            artist: &self.artist,
            aliases: &self.aliases,
            bpm: self.bpm,
            set: &self.set,
            pack_name: &self.pack_name,
            pack_name_zh: &self.pack_name_zh,
            pack_aliases: &self.pack_aliases,
            side: 0,
            release_ts: 0,
            difficulty,
            rating_class: difficulty.rating_class(),
            level_label: &self.level,
            constant: self.has_constant.then_some(self.constant),
            note: (self.note > 0).then_some(self.note),
            designer: &self.designer,
            deleted: self.deleted,
        }
    }
}
