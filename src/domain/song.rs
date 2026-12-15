use aurorix_plugin::aurorix_matcher::fold_key;

use crate::model::Difficulty;

pub const NEAR_BAND: f64 = 0.05;

pub const ALTERNATIVES_SHOWN: usize = 5;

pub const PICK_ROWS: usize = 10;

pub const ALTERNATIVES_LIMIT: usize = PICK_ROWS - 1;

#[derive(Debug, Clone, PartialEq)]
pub struct Chart {
    pub difficulty: Difficulty,
    pub level: String,
    pub constant: f64,
    pub has_constant: bool,
    pub designer: String,
    pub note: i64,
    pub chart_url: String,
    pub ill_url: String,
    pub audio_url: String,
}

impl Chart {
    pub fn new(difficulty: Difficulty, level: impl Into<String>, constant: f64) -> Self {
        Self {
            difficulty,
            level: level.into(),
            constant,
            has_constant: constant > 0.0,
            designer: String::new(),
            note: 0,
            chart_url: String::new(),
            ill_url: String::new(),
            audio_url: String::new(),
        }
    }

    pub fn with_designer(mut self, designer: impl Into<String>) -> Self {
        self.designer = designer.into();
        self
    }

    pub fn with_note(mut self, note: i64) -> Self {
        self.note = note;
        self
    }

    pub fn with_assets(
        mut self,
        chart_url: impl Into<String>,
        ill_url: impl Into<String>,
        audio_url: impl Into<String>,
    ) -> Self {
        self.chart_url = chart_url.into();
        self.ill_url = ill_url.into();
        self.audio_url = audio_url.into();
        self
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Song {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub bpm: f64,
    pub pack_id: String,
    pub pack_name: String,
    pub pack_name_zh: String,
    pub pack_aliases: Vec<String>,
    pub aliases: Vec<String>,
    pub charts: Vec<Chart>,
}

impl Song {
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            artist: String::new(),
            bpm: 0.0,
            pack_id: String::new(),
            pack_name: String::new(),
            pack_name_zh: String::new(),
            pack_aliases: Vec::new(),
            aliases: Vec::new(),
            charts: Vec::new(),
        }
    }

    pub fn with_artist(mut self, artist: impl Into<String>) -> Self {
        self.artist = artist.into();
        self
    }

    pub fn with_bpm(mut self, bpm: f64) -> Self {
        self.bpm = bpm;
        self
    }

    pub fn with_alias(mut self, alias: impl Into<String>) -> Self {
        self.aliases.push(alias.into());
        self
    }

    pub fn with_aliases(mut self, aliases: &[&str]) -> Self {
        self.aliases
            .extend(aliases.iter().map(|alias| alias.to_string()));
        self
    }

    pub fn with_pack(
        mut self,
        id: impl Into<String>,
        name: impl Into<String>,
        name_zh: impl Into<String>,
    ) -> Self {
        self.pack_id = id.into();
        self.pack_name = name.into();
        self.pack_name_zh = name_zh.into();
        self
    }

    pub fn with_pack_alias(mut self, alias: impl Into<String>) -> Self {
        self.pack_aliases.push(alias.into());
        self
    }

    pub fn with_chart(mut self, chart: Chart) -> Self {
        self.charts.push(chart);
        self
    }

    pub fn chart(&self, difficulty: Difficulty) -> Option<&Chart> {
        self.charts
            .iter()
            .find(|chart| chart.difficulty == difficulty)
            .or_else(|| {
                self.charts
                    .iter()
                    .find(|chart| chart.difficulty.rank() == difficulty.rank())
            })
    }

    pub fn exact(&self, query: &str) -> bool {
        let wanted = fold_key(query);
        if wanted.is_empty() {
            return false;
        }
        if wanted == fold_key(&self.id) || wanted == fold_key(&self.title) {
            return true;
        }
        self.aliases
            .iter()
            .any(|alias| wanted == fold_key(alias.as_str()))
    }

    pub fn strong_hit(&self, query: &str) -> bool {
        let wanted = fold_key(query);
        if wanted.is_empty() {
            return false;
        }
        if self.exact(query) {
            return true;
        }
        if fold_key(&self.title).starts_with(&wanted) {
            return true;
        }
        self.aliases
            .iter()
            .any(|alias| fold_key(alias.as_str()).starts_with(&wanted))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum MatchKind {
    Id,
    Alias,
    Title,
    Artist,
    Fuzzy,
}

impl MatchKind {
    pub fn as_str(self) -> &'static str {
        match self {
            MatchKind::Id => "id",
            MatchKind::Alias => "alias",
            MatchKind::Title => "title",
            MatchKind::Artist => "artist",
            MatchKind::Fuzzy => "fuzzy",
        }
    }

    pub fn parse(value: &str) -> Self {
        match value {
            "id" => MatchKind::Id,
            "alias" => MatchKind::Alias,
            "title" => MatchKind::Title,
            "artist" => MatchKind::Artist,
            _ => MatchKind::Fuzzy,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SongHit {
    pub song: Song,
    pub relevance: f64,
    pub matched_by: MatchKind,
}

impl SongHit {
    pub fn exact(&self, query: &str) -> bool {
        matches!(
            self.matched_by,
            MatchKind::Id | MatchKind::Alias | MatchKind::Title
        ) && self.song.exact(query)
    }

    pub fn label(&self) -> String {
        format!("{}（{}）", self.song.title, self.song.id)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SongMatch {
    pub best: SongHit,
    pub exact: bool,
    pub ambiguous: bool,
    pub weak: bool,
    pub alternatives: Vec<SongHit>,
    pub total: usize,
}

impl SongMatch {
    pub fn needs_pick(&self) -> bool {
        self.ambiguous || self.weak
    }

    pub fn candidates_line(&self) -> String {
        if self.alternatives.is_empty() {
            return String::new();
        }
        let mut text = format!("贴合度接近的还有 {} 首：", self.alternatives.len());
        for (index, hit) in self.alternatives.iter().enumerate() {
            if index >= ALTERNATIVES_SHOWN {
                text.push('…');
                break;
            }
            if index > 0 {
                text.push('、');
            }
            text.push_str(&hit.label());
        }
        let rest = self.total as i64 - 1 - self.alternatives.len() as i64;
        if rest > 0 {
            text.push_str(&format!("。后端共命中 {} 首，其余相关度更低", self.total));
        }
        text.push_str("。都不是你要的那首，直接用曲目 ID 重发");
        text
    }

    pub fn notes(&self, query: &str) -> Vec<String> {
        if self.exact {
            return Vec::new();
        }
        let mut notes = vec![format!(
            "咱把 「{}」 理解为 **{}**",
            query, self.best.song.title
        )];
        let line = self.candidates_line();
        if !line.is_empty() {
            notes.push(line);
        }
        notes
    }

    pub fn notes_brief(&self) -> Vec<String> {
        if self.exact {
            return Vec::new();
        }
        let line = self.candidates_line();
        if line.is_empty() {
            Vec::new()
        } else {
            vec![line]
        }
    }

    pub fn prefer_chart(self, difficulty: Difficulty) -> Self {
        if self.exact {
            return self;
        }
        if self.best.song.chart(difficulty).is_some() {
            return self;
        }
        let mut replacement: Option<usize> = None;
        for (index, hit) in self.alternatives.iter().enumerate() {
            if hit.song.chart(difficulty).is_some() {
                replacement = Some(index);
                break;
            }
        }
        let Some(index) = replacement else {
            return self;
        };
        let mut alternatives = self.alternatives;
        let promoted = alternatives.remove(index);
        alternatives.insert(0, self.best);
        Self {
            best: promoted,
            exact: self.exact,
            ambiguous: self.ambiguous,
            weak: self.weak,
            alternatives,
            total: self.total,
        }
    }
}

pub fn resolve_hits(hits: Vec<SongHit>, total: usize, query: &str) -> Option<SongMatch> {
    let mut rest = hits.into_iter();
    let best = rest.next()?;
    let exact = best.exact(query);
    let mut alternatives: Vec<SongHit> = Vec::new();
    for hit in rest {
        if hit.relevance < best.relevance - NEAR_BAND {
            break;
        }
        if alternatives.len() >= ALTERNATIVES_LIMIT {
            break;
        }
        alternatives.push(hit);
    }
    let exact_hits = usize::from(exact)
        + alternatives
            .iter()
            .filter(|hit| hit.exact(query))
            .count();
    let ambiguous = match alternatives.is_empty() {
        true => false,
        false => match exact_hits {
            0 => {
                usize::from(best.song.strong_hit(query))
                    + alternatives
                        .iter()
                        .filter(|hit| hit.song.strong_hit(query))
                        .count()
                    != 1
            }
            _ => exact_hits > 1,
        },
    };
    Some(SongMatch {
        best,
        exact,
        ambiguous,
        weak: false,
        alternatives,
        total,
    })
}

pub const DELETED_MARK: &str = " [DELETED]";

pub fn deleted_title(title: &str) -> String {
    let title = title.trim();
    match title.is_empty() {
        true => String::from(DELETED_MARK.trim()),
        false => format!("{title}{DELETED_MARK}"),
    }
}

pub fn split_deleted(title: &str) -> (&str, &str) {
    match title.strip_suffix(DELETED_MARK) {
        Some(body) => (body, DELETED_MARK),
        None => (title, ""),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn library() -> Vec<Song> {
        vec![
            Song::new("fractureray", "Fracture Ray")
                .with_artist("Sakuzyo")
                .with_bpm(160.0)
                .with_alias("骨折光")
                .with_alias("骨折")
                .with_chart(Chart::new(Difficulty::Future, "10+", 11.2))
                .with_chart(Chart::new(Difficulty::Beyond, "11", 11.7)),
            Song::new("fractureray_at", "Fracture Ray (Arcaea TanoC)")
                .with_artist("Sakuzyo")
                .with_chart(Chart::new(Difficulty::Future, "9+", 9.8)),
            Song::new("lumia", "Lumia")
                .with_artist("Sky_delta")
                .with_chart(Chart::new(Difficulty::Present, "7", 7.5)),
        ]
    }

    #[test]
    fn case_344() {
        let songs = library();
        assert!(songs[0].exact("fractureray"));
        assert!(
            songs[0].exact("Fracture Ray"),
            "大小写与空格不该影响精确匹配"
        );
        assert!(songs[0].exact("骨折光"));
        assert!(songs[0].exact("F R A C T U R E R A Y"), "空格被归一化掉");
        assert!(!songs[1].exact("Fracture Ray"), "前缀不算逐字命中");
        assert!(songs[1].strong_hit("Fracture Ray"), "前缀算强命中");
        assert!(!songs[1].exact("骨折"), "别名不跨曲目复用");
    }

    #[test]
    fn case_349() {
        let hits = vec![
            SongHit {
                song: Song::new("brandnewworld", "Brand New World"),
                relevance: 0.82,
                matched_by: MatchKind::Fuzzy,
            },
            SongHit {
                song: Song::new("brandnew", "Brand New"),
                relevance: 0.79,
                matched_by: MatchKind::Fuzzy,
            },
            SongHit {
                song: Song::new("other", "Other"),
                relevance: 0.4,
                matched_by: MatchKind::Fuzzy,
            },
        ];
        let matched = resolve_hits(hits, 3, "brans new world").expect("有候选就该有结论");
        assert_eq!(matched.best.song.id, "brandnewworld", "首选沿用后端第一");
        assert_eq!(matched.alternatives.len(), 1, "只收近似带内的候选");
        assert_eq!(matched.alternatives[0].song.id, "brandnew");
        assert!(!matched.exact, "模糊命中不是精确命中");
        assert!(matched.needs_pick(), "拼错时要让用户确认");
    }

    #[test]
    fn the_deleted_mark_keeps_its_own_width() {
        let marked = deleted_title("Particle Arts");
        assert_eq!(marked, "Particle Arts [DELETED]");
        let (body, mark) = split_deleted(&marked);
        assert_eq!(body, "Particle Arts");
        assert_eq!(mark, DELETED_MARK);
        let (body, mark) = split_deleted("Fracture Ray");
        assert_eq!(body, "Fracture Ray");
        assert!(mark.is_empty());
        assert_eq!(deleted_title("   "), "[DELETED]");
    }
}
