use std::time::Duration;

use chrono::{DateTime, FixedOffset, NaiveDate, NaiveDateTime, Offset, TimeZone, Utc};

use crate::model::{Difficulty, Grade};

use super::error::BackendError;

pub use arc_contract::wire::b50::Payload as B50Payload;
pub use arc_contract::wire::profile::{BoardRowView as ProfileBoardRow, SingleResult};
pub use arc_contract::wire::request::{
    ArcDataChange, ArcDataCounts, ArcDataSync, Binding, ChapterQuery, CnLoginPoll, CnLoginStart,
    CnLoginStatus, CnPlayer, CnRefresh, CnRenew, FriendCodeRequest, PrefsPayload, ProfileQuery,
    RatingEventPayload, ScanEta, SongBoard, SongBoardRow, SongQuery, StatsQuery, SuggestQuery,
    UpdateSummary, UpstreamState,
};
pub use arc_contract::wire::{
    Answer, Board as PlayerBoard, BoardRowView as PlayerBoardRow, BoardView as ProfileBoard,
    ChapterChart, ChapterDetail, ChapterMatch, ChapterPack, ChapterResult as PlayerChapters,
    ChapterSection, ChapterTotals, ChangeView, ChangeView as ProfileChange,
    ChangeView as SongHistoryRow, ChartDetail as Chart, Cooldown, CurveView as ProfilePoint, Envelope,
    Identity as PlayerIdentity, PlayerView as Player, ProfileView as Profile, Progress,
    RankView as PlayerRank, ScoreView as ScoreRecord, SearchHitRow as SongHit, SongDetail as Song,
    SongsResponse as SongSearch, Stats as PlayerStats, StatsBand, StatsConst, StatsGrade,
    StatsShortRow as StatsShort, SuggestHint, SuggestNotePlan as SuggestNotes,
    SuggestResult as PlayerSuggest, Timex,
};

pub const CN_OFFSET_SECONDS: i32 = 8 * 3600;

fn cn_offset() -> FixedOffset {
    FixedOffset::east_opt(CN_OFFSET_SECONDS).unwrap_or_else(|| Utc.fix())
}

fn from_cn_local(naive: NaiveDateTime) -> DateTime<Utc> {
    let offset = cn_offset();
    match offset.from_local_datetime(&naive) {
        chrono::LocalResult::Single(local) => local.with_timezone(&Utc),
        chrono::LocalResult::Ambiguous(first, _) => first.with_timezone(&Utc),
        chrono::LocalResult::None => DateTime::from_naive_utc_and_offset(naive, Utc),
    }
}

pub fn parse_time(text: &str) -> Option<DateTime<Utc>> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Ok(parsed) = DateTime::parse_from_rfc3339(trimmed) {
        return Some(parsed.with_timezone(&Utc));
    }
    for format in [
        "%Y-%m-%d %H:%M:%S",
        "%Y-%m-%dT%H:%M:%S",
        "%Y-%m-%d %H:%M:%S%.f",
        "%Y-%m-%dT%H:%M:%S%.f",
    ] {
        if let Ok(naive) = NaiveDateTime::parse_from_str(trimmed, format) {
            return Some(from_cn_local(naive));
        }
    }
    for format in ["%Y-%m-%d", "%Y/%m/%d"] {
        if let Ok(date) = NaiveDate::parse_from_str(trimmed, format) {
            return date.and_hms_opt(0, 0, 0).map(from_cn_local);
        }
    }
    None
}

pub fn difficulty_of(rating_class: i32, label: &str) -> Option<Difficulty> {
    let class = arc_contract::RatingClass::new(rating_class);
    let named = arc_contract::Difficulty::parse(label)
        .filter(|difficulty| difficulty.rating_class() == class);
    named
        .or_else(|| arc_contract::Difficulty::from_rating_class(class))
        .map(Difficulty::from_contract)
}

fn merge_display(base: &str, own: &str, difficulty: Difficulty) -> String {
    let base = base.trim();
    let own = own.trim();
    if own.is_empty() || own == base {
        return base.to_string();
    }
    if base.is_empty() {
        return format!("{} [{}]", own, difficulty.as_str());
    }
    format!("{} / {} [{}]", base, own, difficulty.as_str())
}

pub trait TimexExt {
    fn text(&self) -> &str;
    fn datetime(&self) -> Option<DateTime<Utc>>;
}

impl TimexExt for Timex {
    fn text(&self) -> &str {
        match self {
            Timex::Zero => "",
            Timex::Local(text) => text.as_str(),
        }
    }

    fn datetime(&self) -> Option<DateTime<Utc>> {
        parse_time(self.text())
    }
}

pub trait SongExt {
    fn chart(&self, difficulty: Difficulty) -> Option<&Chart>;
    fn artist_display(&self, difficulty: Difficulty) -> String;
    fn bpm_display(&self, difficulty: Difficulty) -> String;
    fn has_alias(&self, needle: &str) -> bool;
}

impl SongExt for Song {
    fn chart(&self, difficulty: Difficulty) -> Option<&Chart> {
        let wanted = i32::from(difficulty.as_upstream());
        self.charts
            .iter()
            .find(|chart| chart.rating_class == wanted)
    }

    fn artist_display(&self, difficulty: Difficulty) -> String {
        merge_display(
            &self.artist,
            self.chart(difficulty)
                .map(|c| c.artist.as_str())
                .unwrap_or(""),
            difficulty,
        )
    }

    fn bpm_display(&self, difficulty: Difficulty) -> String {
        merge_display(
            &self.bpm,
            self.chart(difficulty).map(|c| c.bpm.as_str()).unwrap_or(""),
            difficulty,
        )
    }

    fn has_alias(&self, needle: &str) -> bool {
        let needle = needle.trim().to_lowercase();
        self.aliases
            .iter()
            .any(|alias| alias.trim().to_lowercase() == needle)
    }
}

pub trait ChartExt {
    fn difficulty_kind(&self) -> Option<Difficulty>;
}

impl ChartExt for Chart {
    fn difficulty_kind(&self) -> Option<Difficulty> {
        difficulty_of(self.rating_class, &self.difficulty)
    }
}

pub trait ScoreRecordExt {
    fn difficulty_kind(&self) -> Option<Difficulty>;
    fn grade(&self) -> Option<Grade>;
    fn judged(&self) -> bool;
}

impl ScoreRecordExt for ScoreRecord {
    fn difficulty_kind(&self) -> Option<Difficulty> {
        difficulty_of(self.difficulty, &self.difficulty_label)
    }

    fn grade(&self) -> Option<Grade> {
        Grade::parse(self.rank.as_ref())
    }

    fn judged(&self) -> bool {
        self.has_judgement || self.perfect + self.far + self.lost > 0
    }
}

pub trait PlayerIdentityExt {
    fn ptt(&self) -> Option<f64>;
    fn hidden(&self) -> bool;
    fn frame(&self) -> Option<i32>;
    fn accent(&self) -> Option<i32>;
    fn rank(&self) -> Option<i32>;
    fn named(&self, fallback: &str) -> Self;
}

impl PlayerIdentityExt for PlayerIdentity {
    fn ptt(&self) -> Option<f64> {
        self.current_ptt.filter(|value| *value > 0.0)
    }

    fn hidden(&self) -> bool {
        self.ptt_hidden
    }

    fn frame(&self) -> Option<i32> {
        self.rating_frame.filter(|value| *value >= 0)
    }

    fn accent(&self) -> Option<i32> {
        self.rating_accent.filter(|value| *value >= 0)
    }

    fn rank(&self) -> Option<i32> {
        self.global_rank.filter(|value| *value >= 1)
    }

    fn named(&self, fallback: &str) -> Self {
        let mut out = self.clone();
        if out.name.is_empty() {
            out.name = fallback.to_string();
        }
        out
    }
}

pub trait PlayerExt {
    fn has_rating(&self) -> bool;
    fn identity(&self) -> PlayerIdentity;
}

impl PlayerExt for Player {
    fn has_rating(&self) -> bool {
        self.rating.is_some_and(|value| value > 0.0)
    }

    fn identity(&self) -> PlayerIdentity {
        PlayerIdentity {
            name: self.name.clone(),
            current_ptt: self.rating,
            ptt_hidden: self.ptt_hidden,
            rating_frame: self.rating_frame,
            rating_accent: self.rating_accent,
            global_rank: self.global_rank,
            character: self.character,
            char_uncapped: self.char_uncapped,
            char_override: self.char_override,
            banner: self.banner.clone(),
            char_pref: self.char_pref.clone(),
            banner_pref: self.banner_pref.clone(),
            pfp_pref: self.pfp_pref.clone(),
        }
    }
}

pub trait PlayerRankExt {
    fn listed(&self) -> bool;
}

impl PlayerRankExt for PlayerRank {
    fn listed(&self) -> bool {
        self.rank > 0
    }
}

pub trait PlayerBoardRowExt {
    fn difficulty_kind(&self) -> Option<Difficulty>;
}

impl PlayerBoardRowExt for PlayerBoardRow {
    fn difficulty_kind(&self) -> Option<Difficulty> {
        difficulty_of(self.difficulty, &self.difficulty_label)
    }
}

pub trait StatsBandExt {
    fn difficulty_kind(&self) -> Option<Difficulty>;
}

impl StatsBandExt for StatsBand {
    fn difficulty_kind(&self) -> Option<Difficulty> {
        difficulty_of(self.difficulty, &self.diff_label)
    }
}

pub trait StatsGradeExt {
    fn grade_kind(&self) -> Option<Grade>;
}

impl StatsGradeExt for StatsGrade {
    fn grade_kind(&self) -> Option<Grade> {
        Grade::parse(self.grade.as_ref())
    }
}

pub trait ChapterChartExt {
    fn difficulty_kind(&self) -> Option<Difficulty>;
}

impl ChapterChartExt for ChapterChart {
    fn difficulty_kind(&self) -> Option<Difficulty> {
        difficulty_of(self.rating_class, &self.difficulty)
    }
}

pub trait SuggestHintExt {
    fn difficulty_kind(&self) -> Option<Difficulty>;
}

impl SuggestHintExt for SuggestHint {
    fn difficulty_kind(&self) -> Option<Difficulty> {
        difficulty_of(self.chart.difficulty, "")
    }
}

pub trait ChangeViewExt {
    fn difficulty_kind(&self) -> Option<Difficulty>;
    fn improved(&self) -> bool;
}

impl ChangeViewExt for ChangeView {
    fn difficulty_kind(&self) -> Option<Difficulty> {
        difficulty_of(self.difficulty, "")
    }

    fn improved(&self) -> bool {
        self.has_old && self.new_score > self.old_score
    }
}

pub trait ArcDataSyncExt {
    fn song_delta(&self) -> i64;
    fn chart_delta(&self) -> i64;
    fn alias_delta(&self) -> i64;
}

impl ArcDataSyncExt for ArcDataSync {
    fn song_delta(&self) -> i64 {
        self.after.songs - self.before.songs
    }

    fn chart_delta(&self) -> i64 {
        self.after.charts - self.before.charts
    }

    fn alias_delta(&self) -> i64 {
        self.after.aliases - self.before.aliases
    }
}

pub trait ProfileExt {
    fn name(&self) -> &str;
    fn points(&self) -> Vec<(Option<DateTime<Utc>>, Option<f64>)>;
}

impl ProfileExt for Profile {
    fn name(&self) -> &str {
        self.player.name.as_str()
    }

    fn points(&self) -> Vec<(Option<DateTime<Utc>>, Option<f64>)> {
        self.curve
            .iter()
            .map(|point| (parse_time(point.day.as_str()), point.rating))
            .collect()
    }
}

pub trait CnLoginStartExt {
    const DEFAULT_INTERVAL_SECONDS: u32 = 5;

    fn interval(&self) -> Duration;
}

impl CnLoginStartExt for CnLoginStart {
    fn interval(&self) -> Duration {
        let seconds = if self.interval_seconds == 0 {
            Self::DEFAULT_INTERVAL_SECONDS
        } else {
            self.interval_seconds
        };
        Duration::from_secs(u64::from(seconds))
    }
}

pub trait CnLoginStatusExt {
    fn as_str(&self) -> &'static str;
    fn waiting(self) -> bool;
    fn terminal(self) -> bool;
    fn ready(self) -> bool;
}

impl CnLoginStatusExt for CnLoginStatus {
    fn as_str(&self) -> &'static str {
        match *self {
            Self::Pending => "pending",
            Self::Ready => "ready",
            Self::Expired => "expired",
            Self::Failed => "failed",
            Self::Unknown => "unknown",
        }
    }

    fn waiting(self) -> bool {
        matches!(self, Self::Pending | Self::Unknown)
    }

    fn terminal(self) -> bool {
        matches!(self, Self::Ready | Self::Expired | Self::Failed)
    }

    fn ready(self) -> bool {
        matches!(self, Self::Ready)
    }
}

pub trait CnLoginPollExt {
    fn waiting(&self) -> bool;
    fn ready(&self) -> bool;
}

impl CnLoginPollExt for CnLoginPoll {
    fn waiting(&self) -> bool {
        self.status.waiting()
    }

    fn ready(&self) -> bool {
        self.status.ready()
    }
}

pub trait SongQueryExt {
    fn new(text: impl Into<String>) -> Self;
    fn with_filter(self, filter: impl Into<String>) -> Self;
    fn with_sort(self, sort: impl Into<String>) -> Self;
    fn with_offset(self, offset: u32) -> Self;
    fn with_limit(self, limit: u32) -> Self;
}

impl SongQueryExt for SongQuery {
    fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }

    fn with_filter(mut self, filter: impl Into<String>) -> Self {
        self.filter = filter.into();
        self
    }

    fn with_sort(mut self, sort: impl Into<String>) -> Self {
        self.sort = sort.into();
        self
    }

    fn with_offset(mut self, offset: u32) -> Self {
        self.offset = offset;
        self
    }

    fn with_limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }
}

pub trait ProfileQueryExt {
    const DEFAULT_DAYS: u32 = 365;
    const DEFAULT_CHANGES: u32 = 8;
    const DEFAULT_BOARD: u32 = 12;
    const DEFAULT_AROUND: u32 = 2;

    fn new() -> Self;
    fn trend(days: u32) -> Self;
    fn params(&self) -> Vec<(&'static str, String)>;
}

impl ProfileQueryExt for ProfileQuery {
    fn new() -> Self {
        Self {
            days: Self::DEFAULT_DAYS,
            changes: Self::DEFAULT_CHANGES,
            board: Self::DEFAULT_BOARD,
            around: Self::DEFAULT_AROUND,
        }
    }

    fn trend(days: u32) -> Self {
        Self {
            days,
            changes: 1,
            board: 1,
            around: 0,
        }
    }

    fn params(&self) -> Vec<(&'static str, String)> {
        vec![
            ("days", self.days.to_string()),
            ("changes", self.changes.to_string()),
            ("board", self.board.to_string()),
            ("around", self.around.to_string()),
        ]
    }
}

pub trait StatsQueryExt {
    const OPEN_END: &'static str = "+Inf";

    fn new(from: impl Into<String>, view: impl Into<String>) -> Self;
    fn with_to(self, to: impl Into<String>) -> Self;
    fn with_diff(self, diff: Vec<String>) -> Self;
    fn with_short(self, short: u32) -> Self;
    fn params(&self) -> Vec<(&'static str, String)>;
}

fn joined(values: &[String]) -> String {
    values
        .iter()
        .map(|item| item.trim())
        .filter(|item| !item.is_empty())
        .collect::<Vec<&str>>()
        .join(",")
}

impl StatsQueryExt for StatsQuery {
    fn new(from: impl Into<String>, view: impl Into<String>) -> Self {
        Self {
            from: from.into(),
            to: Self::OPEN_END.to_string(),
            diff: Vec::new(),
            view: view.into(),
            short: None,
        }
    }

    fn with_to(mut self, to: impl Into<String>) -> Self {
        self.to = to.into();
        self
    }

    fn with_diff(mut self, diff: Vec<String>) -> Self {
        self.diff = diff;
        self
    }

    fn with_short(mut self, short: u32) -> Self {
        self.short = Some(short);
        self
    }

    fn params(&self) -> Vec<(&'static str, String)> {
        let to = self.to.trim();
        let to = if to.is_empty() || to.eq_ignore_ascii_case(Self::OPEN_END) {
            String::new()
        } else {
            to.to_string()
        };
        let mut params = vec![
            ("from", self.from.trim().to_string()),
            ("to", to),
            ("diff", joined(&self.diff)),
            ("view", self.view.trim().to_string()),
        ];
        if let Some(short) = self.short.filter(|short| *short > 0) {
            params.push(("short", short.to_string()));
        }
        params
    }
}

pub trait SuggestQueryExt {
    fn new() -> Self;
    fn with_limit(self, limit: u32) -> Self;
    fn with_filter(self, filter: impl Into<String>) -> Self;
    fn with_text(self, q: impl Into<String>) -> Self;
    fn params(&self) -> Vec<(&'static str, String)>;
}

impl SuggestQueryExt for SuggestQuery {
    fn new() -> Self {
        Self::default()
    }

    fn with_limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    fn with_filter(mut self, filter: impl Into<String>) -> Self {
        self.filter = filter.into();
        self
    }

    fn with_text(mut self, q: impl Into<String>) -> Self {
        self.q = q.into();
        self
    }

    fn params(&self) -> Vec<(&'static str, String)> {
        let mut params = Vec::new();
        if let Some(limit) = self.limit.filter(|limit| *limit > 0) {
            params.push(("limit", limit.to_string()));
        }
        params.push(("filter", self.filter.trim().to_string()));
        params.push(("q", self.q.trim().to_string()));
        params
    }
}

pub trait ChapterQueryExt {
    fn new() -> Self;
    fn with_text(self, q: impl Into<String>) -> Self;
    fn with_rating_class(self, rating_class: Vec<String>) -> Self;
    fn params(&self) -> Vec<(&'static str, String)>;
}

impl ChapterQueryExt for ChapterQuery {
    fn new() -> Self {
        Self::default()
    }

    fn with_text(mut self, q: impl Into<String>) -> Self {
        self.q = q.into();
        self
    }

    fn with_rating_class(mut self, rating_class: Vec<String>) -> Self {
        self.rating_class = rating_class;
        self
    }

    fn params(&self) -> Vec<(&'static str, String)> {
        vec![
            ("q", self.q.trim().to_string()),
            ("rating_class", joined(&self.rating_class)),
        ]
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct EtaEstimate {
    pub seconds: Option<u32>,
    pub low: Option<u32>,
    pub high: Option<u32>,
    pub remaining: Option<u32>,
}

impl EtaEstimate {
    pub fn new(
        seconds: Option<u32>,
        low: Option<u32>,
        high: Option<u32>,
        remaining: Option<u32>,
    ) -> Self {
        Self {
            seconds,
            low,
            high,
            remaining,
        }
    }

    pub fn is_known(&self) -> bool {
        self.seconds.is_some()
            || self.low.is_some()
            || self.high.is_some()
            || self.remaining.is_some()
    }

    pub fn finish(&self) -> Duration {
        let seconds = self.seconds.or(self.remaining).unwrap_or(0);
        Duration::from_secs(u64::from(seconds))
    }

    pub fn display(&self) -> String {
        if let Some(remaining) = self.remaining {
            return format!("还剩 {remaining} 秒");
        }
        match (self.low, self.high) {
            (Some(low), Some(high)) => format!("约 {low}~{high} 秒"),
            _ => match self.seconds {
                Some(seconds) => format!("预计 {seconds} 秒"),
                None => "预计时间未知".to_string(),
            },
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TaskProgress {
    pub task_id: String,
    pub status: String,
    pub done: u32,
    pub total: u32,
    pub elapsed_ms: i64,
    pub eta: EtaEstimate,
}

impl TaskProgress {
    pub fn running(&self) -> bool {
        matches!(
            self.status.to_ascii_lowercase().as_str(),
            "pending" | "running" | "queued"
        )
    }

    pub fn failed(&self) -> bool {
        self.status.eq_ignore_ascii_case("failed")
    }

    pub fn completed(&self) -> bool {
        self.status.eq_ignore_ascii_case("completed")
    }

    pub fn percent(&self) -> Option<f32> {
        if self.total == 0 {
            return None;
        }
        Some((self.done as f32) * 100.0 / (self.total as f32))
    }
}

#[derive(Debug, Clone, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct QueryMeta {
    pub kind: String,
    pub reason: String,
    pub msg: String,
    pub retry_after_seconds: Option<u64>,
    pub cooldown_seconds: i64,
    pub cooldown_text: String,
    pub source: String,
    pub cached: bool,
    pub cached_at: Option<DateTime<Utc>>,
    pub elapsed_ms: i64,
    pub status: String,
    pub task_id: String,
    pub eta: EtaEstimate,
    pub task: Option<TaskProgress>,
}

impl QueryMeta {
    pub fn awaiting_task(&self) -> bool {
        fn active(status: &str) -> bool {
            matches!(
                status.to_ascii_lowercase().as_str(),
                "pending" | "running" | "queued"
            )
        }
        if active(self.status.as_str()) || active(self.kind.as_str()) {
            return true;
        }
        self.task.as_ref().is_some_and(TaskProgress::running)
    }

    pub fn live_task(&self) -> Option<&TaskProgress> {
        self.task
            .as_ref()
            .filter(|task| task.running() || task.total > 0)
    }

    pub fn is_cached(&self) -> bool {
        self.cached
    }
}

pub trait EnvelopeExt<T> {
    fn payload(&self) -> Option<&T>;
    fn eta(&self) -> EtaEstimate;
    fn task(&self) -> Option<TaskProgress>;
    fn meta(&self) -> QueryMeta;
    fn terminal_error(&self) -> Option<BackendError>;
}

impl<T> EnvelopeExt<T> for Envelope<T> {
    fn payload(&self) -> Option<&T> {
        self.data.as_ref().or(self.result.as_ref())
    }

    fn eta(&self) -> EtaEstimate {
        EtaEstimate::new(
            self.eta_seconds,
            None,
            None,
            self.eta_remaining_seconds,
        )
    }

    fn task(&self) -> Option<TaskProgress> {
        let task_id = self.task_id.clone()?;
        let progress = self.progress.clone().unwrap_or_default();
        Some(TaskProgress {
            task_id,
            status: self.status.as_deref().unwrap_or_default().to_string(),
            done: progress.done,
            total: progress.total,
            elapsed_ms: metered_elapsed(self),
            eta: self.eta(),
        })
    }

    fn meta(&self) -> QueryMeta {
        let answer = self.answer.clone().unwrap_or_else(blank_answer);
        let retry = self
            .cooldown_remaining_seconds
            .or_else(|| i64::try_from(answer.retry_after_seconds).ok())
            .filter(|seconds| *seconds > 0);
        QueryMeta {
            kind: answer.kind.to_string(),
            reason: answer.reason.as_deref().unwrap_or_default().to_string(),
            msg: self.msg.as_deref().unwrap_or_default().to_string(),
            retry_after_seconds: retry.and_then(|seconds| u64::try_from(seconds).ok()),
            cooldown_seconds: self.cooldown_remaining_seconds.unwrap_or(0),
            cooldown_text: self
                .cooldown_remaining_text
                .as_deref()
                .unwrap_or_default()
                .to_string(),
            source: self.source.to_string(),
            cached: self.cached,
            cached_at: self
                .cached_at
                .as_ref()
                .and_then(TimexExt::datetime)
                .or_else(|| self.last_updated.as_ref().and_then(TimexExt::datetime))
                .or_else(|| answer.cached_at.as_deref().and_then(parse_time)),
            elapsed_ms: metered_elapsed(self),
            status: self.status.as_deref().unwrap_or_default().to_string(),
            task_id: self.task_id.clone().unwrap_or_default(),
            eta: self.eta(),
            task: self.task(),
        }
    }

    fn terminal_error(&self) -> Option<BackendError> {
        let failed = self
            .status
            .as_deref()
            .is_some_and(|status| status.eq_ignore_ascii_case("failed"));
        if !failed && self.error.as_deref().unwrap_or("").is_empty() {
            return None;
        }
        let message = match self.error.as_deref() {
            Some(error) if !error.is_empty() => error.to_string(),
            _ => "扫描失败，请稍后重试".to_string(),
        };
        Some(BackendError::Upstream {
            code: "scan_failed".to_string(),
            message,
            request_id: None,
        })
    }
}

fn metered_elapsed<T>(envelope: &Envelope<T>) -> i64 {
    let top = envelope.elapsed_ms.unwrap_or(0);
    let inner = envelope
        .answer
        .as_ref()
        .map(|answer| answer.elapsed_ms)
        .unwrap_or(0);
    if inner > 0 {
        i64::try_from(inner).unwrap_or(i64::MAX)
    } else {
        i64::try_from(top).unwrap_or(i64::MAX)
    }
}

pub fn blank_answer() -> Answer {
    Answer {
        cached_at: None,
        detail: None,
        elapsed_ms: 0,
        kind: "".into(),
        reason: None,
        retry_after_seconds: 0,
        upstream_attempted: false,
    }
}

pub fn blank_profile() -> Profile {
    Profile {
        bound: false,
        player: Player {
            arcaea_uid: 0,
            name: String::new(),
            friend_code: String::new(),
            rating: None,
            ptt_hidden: false,
            rating_frame: None,
            rating_accent: None,
            global_rank: None,
            join_date: None,
            first_seen_at: Timex::Zero,
            last_seen_at: Timex::Zero,
            last_source: String::new(),
            registered: false,
            character: None,
            char_uncapped: false,
            char_override: false,
            banner: String::new(),
            char_pref: String::new(),
            banner_pref: String::new(),
            pfp_pref: String::new(),
        },
        rank: PlayerRank {
            rank: 0,
            total: 0,
            rating: None,
        },
        board: ProfileBoard {
            total: 0,
            rows: Vec::new(),
            omitted: 0,
            gap: None,
        },
        curve: Vec::new(),
        changes: Vec::new(),
    }
}

pub fn blank_stats() -> PlayerStats {
    PlayerStats {
        total: 0,
        played: 0,
        cleared: 0,
        full_combo: 0,
        pm: 0,
        avg_score: 0.0,
        avg_rating: 0.0,
        pm_small_p: 0,
        bands: Vec::new(),
        consts: Vec::new(),
        grades: Vec::new(),
        short: Vec::new(),
        known: 0,
        updated_at: None,
    }
}

pub fn blank_single() -> SingleResult {
    SingleResult {
        identity: PlayerIdentity::default(),
        found: false,
        record: None,
    }
}

pub fn blank_board() -> PlayerBoard {
    PlayerBoard {
        identity: PlayerIdentity::default(),
        kind: "".into(),
        matched: 0,
        known: 0,
        total: 0,
        has_curve: false,
        anchor: None,
        anchor_sd: 0.0,
        rows: Vec::new(),
        anchor_plays: 0,
        anchor_upper: None,
        anchor_source: String::new(),
        calibrated: false,
        band_counts: std::collections::BTreeMap::new(),
        avg_best10: 0.0,
        avg_best50: 0.0,
        best_count: 0,
        over_count: 0,
        mean_gap: 0.0,
        mean_pressure: 0.0,
        updated_at: None,
    }
}

pub fn blank_record() -> ScoreRecord {
    ScoreRecord {
        song_id: String::new(),
        title: String::new(),
        difficulty: 0,
        difficulty_label: String::new(),
        score: 0,
        constant: 0.0,
        rating: 0.0,
        rating_frame: 0,
        rank: String::new().into(),
        next_rank: String::new().into(),
        next_need: 0,
        perfect: 0,
        shiny_perfect: 0,
        normal_perfect: 0,
        far: 0,
        lost: 0,
        object_amount: 0,
        has_judgement: false,
        lose_score: None,
        loss_exact: false,
        equivalent_far: 0,
        clear_type: None,
        time_played: 0,
        artist: String::new(),
        chart_designer: String::new(),
        health: None,
        modifier: None,
    }
}

pub fn blank_song() -> Song {
    Song {
        song_id: String::new(),
        title: String::new(),
        artist: String::new(),
        bpm: String::new(),
        set: String::new(),
        pack_name: String::new(),
        pack_name_zh: String::new(),
        pack_aliases: Vec::new(),
        side: 0,
        release_ts: 0,
        aliases: Vec::new(),
        audio_url: String::new(),
        charts: Vec::new(),
    }
}

pub fn blank_chart() -> Chart {
    Chart {
        rating_class: 0,
        difficulty: String::new(),
        rating: 0,
        rating_display: String::new(),
        constant: None,
        note: None,
        chart_designer: String::new(),
        chart_url: String::new(),
        artist: String::new(),
        bpm: String::new(),
        ill_url: String::new(),
        audio_url: String::new(),
        max_lose: None,
        deleted: false,
    }
}

pub fn blank_history() -> SongHistoryRow {
    SongHistoryRow {
        song_id: String::new(),
        difficulty: 0,
        title: String::new(),
        artist: String::new(),
        has_old: false,
        old_score: 0,
        old_perfect: 0,
        old_shiny_perfect: 0,
        old_near: 0,
        old_miss: 0,
        old_clear_type: 0,
        old_rating: None,
        new_score: 0,
        new_perfect: 0,
        new_shiny_perfect: 0,
        new_near: 0,
        new_miss: 0,
        new_clear_type: 0,
        new_rating: None,
        account_rating: None,
        constant: None,
        lose_score: None,
        at: Timex::Zero,
        old_at: None,
    }
}

pub fn blank_band() -> StatsBand {
    StatsBand {
        difficulty: 0,
        diff_label: String::new(),
        total: 0,
        played: 0,
        cleared: 0,
        full_combo: 0,
        pm: 0,
        avg_score: 0.0,
        ex_plus: 0,
        ex: 0,
        loss_played: 0.0,
        loss_total: 0.0,
    }
}

pub fn blank_chapters() -> PlayerChapters {
    PlayerChapters {
        query: String::new(),
        updated_at: None,
        empty: false,
        totals: ChapterTotals::default(),
        sections: Vec::new(),
        unfiled: ChapterPack::default(),
        detail: None,
        matched: None,
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct B50 {
    pub identity: PlayerIdentity,
    pub best50: f64,
    pub best10: f64,
    pub max_ptt: f64,
    pub count: i32,
    pub records: Vec<ScoreRecord>,
    pub meta: QueryMeta,
}

impl B50 {
    pub fn from_payload(payload: B50Payload, meta: QueryMeta) -> Self {
        Self {
            identity: payload.identity,
            best50: payload.best50,
            best10: payload.best10,
            max_ptt: payload.max_ptt,
            count: i32::try_from(payload.count).unwrap_or(i32::MAX),
            records: payload.records,
            meta,
        }
    }

    pub fn empty(meta: QueryMeta) -> Self {
        Self {
            meta,
            ..Self::default()
        }
    }

    pub fn has_records(&self) -> bool {
        !self.records.is_empty()
    }

    pub fn top(&self, count: usize) -> &[ScoreRecord] {
        let end = count.min(self.records.len());
        &self.records[..end]
    }

    pub fn payload(&self) -> B50Payload {
        B50Payload {
            identity: self.identity.clone(),
            best50: self.best50,
            best10: self.best10,
            max_ptt: self.max_ptt,
            count: usize::try_from(self.count).unwrap_or(0),
            records: self.records.clone(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Play {
    pub found: bool,
    pub record: Option<ScoreRecord>,
    pub identity: PlayerIdentity,
    pub meta: QueryMeta,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RecentPlay {
    pub found: bool,
    pub record: Option<ScoreRecord>,
    pub identity: PlayerIdentity,
    pub meta: QueryMeta,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct AllScores {
    pub records: Vec<ScoreRecord>,
    pub meta: QueryMeta,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct UpdateReport {
    pub summary: UpdateSummary,
    pub meta: QueryMeta,
}

impl UpdateReport {
    pub fn empty(meta: QueryMeta) -> Self {
        Self {
            meta,
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CnLoginWait {
    pub polls: u32,
    pub elapsed: Duration,
    pub timed_out: bool,
    pub poll: CnLoginPoll,
}

#[derive(Debug, Clone, PartialEq)]
pub struct RatingEvent {
    pub at: DateTime<Utc>,
    pub rating: f64,
}

impl RatingEvent {
    pub fn from_payload(payload: RatingEventPayload) -> Option<Self> {
        let at = payload.at.as_ref().and_then(TimexExt::datetime)?;
        let rating = payload.rating.filter(|rating| *rating > 0.0)?;
        Some(Self { at, rating })
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ScoreSource {
    #[default]
    Local,
    Probe,
}

impl ScoreSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Probe => "probe",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ChartPreview {
    pub song_id: String,
    pub title: String,
    pub artist: String,
    pub difficulty: Option<Difficulty>,
    pub rating_class: i32,
    pub constant: Option<f64>,
    pub note: Option<i32>,
    pub chart_designer: String,
    pub chart_url: String,
    pub ill_url: String,
    pub audio_url: String,
}

impl ChartPreview {
    pub fn from_song(song: &Song, chart: &Chart) -> Self {
        Self {
            song_id: song.song_id.clone(),
            title: song.title.clone(),
            artist: song.artist.clone(),
            difficulty: chart.difficulty_kind(),
            rating_class: chart.rating_class,
            constant: chart.constant,
            note: chart.note,
            chart_designer: chart.chart_designer.clone(),
            chart_url: chart.chart_url.clone(),
            ill_url: chart.ill_url.clone(),
            audio_url: chart.audio_url.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song() -> Song {
        serde_json::from_str(
            r#"{"song_id":"axiumcrisis","title":"Axium Crisis","artist":"ak+q","bpm":"170",
                "charts":[{"rating_class":0,"difficulty":"PST","rating":3,"rating_display":"3"},
                          {"rating_class":3,"difficulty":"BYD","rating":9,"rating_display":"9","artist":"ak+q (lowiro)","bpm":"170?"}]}"#,
        )
        .expect("曲目样本要能解出来")
    }

    #[test]
    fn display_merges_difficulty_override() {
        let s = song();
        assert_eq!(
            s.artist_display(Difficulty::Beyond),
            "ak+q / ak+q (lowiro) [BYD]"
        );
        assert_eq!(s.bpm_display(Difficulty::Beyond), "170 / 170? [BYD]");
    }

    #[test]
    fn display_keeps_base_when_not_overridden() {
        let s = song();
        assert_eq!(s.artist_display(Difficulty::Past), "ak+q");
        assert_eq!(s.bpm_display(Difficulty::Past), "170");
    }

    #[test]
    fn display_keeps_base_when_override_is_identical() {
        let s: Song = serde_json::from_str(
            r#"{"song_id":"frums","title":"Frums","artist":"Frums","bpm":"178","charts":[{"rating_class":2,"difficulty":"FTR","rating":8,"artist":"Frums","bpm":"178"}]}"#,
        )
        .expect("曲目样本要能解出来");
        assert_eq!(s.artist_display(Difficulty::Future), "Frums");
        assert_eq!(s.bpm_display(Difficulty::Future), "178");
    }

    #[test]
    fn player_global_rank_parses() {
        let ranked: Player = serde_json::from_str(
            r#"{"arcaea_uid":900001010,"name":"Ranker","rating":13.0,"rating_frame":6,"rating_accent":6,"global_rank":22,"first_seen_at":0,"last_seen_at":0,"last_source":"","registered":false}"#,
        )
        .expect("玩家样本要能解出来");
        assert_eq!(ranked.identity().global_rank, Some(22));

        let unranked: Player = serde_json::from_str(
            r#"{"arcaea_uid":900001011,"name":"Nobody","rating":0.638,"first_seen_at":0,"last_seen_at":0,"last_source":"","registered":false}"#,
        )
        .expect("玩家样本要能解出来");
        assert_eq!(
            unranked.identity().global_rank,
            None,
            "没上榜不该被解出任何名次"
        );
    }

    #[test]
    fn diff_row_parses_timex_stamps() {
        let rows: Vec<SongHistoryRow> = serde_json::from_str(
            r#"[{"song_id":"rise","difficulty":2,"title":"Rise","artist":"Combatplayer","has_old":true,"old_score":9784945,"old_perfect":758,"old_shiny_perfect":682,"old_near":26,"old_miss":4,"old_clear_type":1,"new_score":9816697,"new_perfect":764,"new_shiny_perfect":708,"new_near":19,"new_miss":5,"new_clear_type":1,"account_rating":11.121,"constant":7.8,"lose_score":296.01156000000003,"at":"2026-11-27 21:23:55","old_at":"2026-10-31 12:15:46"},
{"song_id":"oblivia","difficulty":2,"title":"Oblivia","artist":"Saiph","has_old":false,"new_score":9964277,"new_perfect":950,"new_shiny_perfect":900,"new_near":5,"new_miss":1,"new_clear_type":5,"at":"2026-11-27 17:23:29"}]"#,
        )
        .expect("成绩变化样本要能解出来");
        assert_eq!(rows.len(), 2);
        assert_eq!(
            rows[0]
                .old_at
                .as_ref()
                .and_then(TimexExt::datetime)
                .map(|at| at.to_rfc3339()),
            Some("2026-10-31T04:15:46+00:00".to_string())
        );
        assert_eq!(
            rows[0].at.datetime().map(|at| at.to_rfc3339()),
            Some("2026-11-27T13:23:55+00:00".to_string())
        );
        assert!(rows[0].improved());
        assert_eq!(rows[1].old_at, None, "没有旧成绩的行不该被塞时间");
        assert!(!rows[1].improved());
    }
}
