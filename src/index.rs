use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use arc_contract::facts::{ChartFacts, ChartView};
use arc_contract::filter::ScoreFilter;
use arc_swap::ArcSwapOption;
use aurorix_plugin::aurorix_matcher::{
    Field, Hit as MatcherHit, JudgeOptions, LevelSpec, Match, QuerySpec, SongCard, SongIndex, Tier,
};
use rand::seq::SliceRandom;
use arc_contract::wire::{CatalogueSnapshot, PackDetail};

use crate::backend::{
    ArcBackendNext, CatalogueFetch, Chart as BackendChart, Song as BackendSong, SongHit as
    BackendSongHit, SongQuery, SongSearch, DEFAULT_SEARCH_LIMIT,
};
use crate::commands::bridge::{song_of, ResolvedSong};
use crate::domain::{MatchKind, SongHit, SongMatch};
use crate::entity_index::EntityIndex;
use crate::model::Region;

pub const SEARCH_LIMIT: usize = 20;

pub const RETRY_DELAYS: [u64; 5] = [5, 15, 60, 180, 600];

pub const REVALIDATE_SECONDS: u64 = 300;

pub const SONG_ID_PREFIX: &str = "id:";

pub const CACHE_DIR_ENV: &str = "AURORIX_ARCAEA_INDEX_DIR";

pub const CACHE_FILE_PREFIX: &str = "arcaea-catalogue";

const MATCH_ALL: usize = usize::MAX;

static GLOBAL: OnceLock<Arc<ArcaIndex>> = OnceLock::new();

fn pack_names(song: &BackendSong) -> Vec<String> {
    let mut unique: Vec<String> = Vec::new();
    let names = std::iter::once(song.pack_name.as_str())
        .chain(std::iter::once(song.pack_name_zh.as_str()))
        .chain(song.pack_aliases.iter().map(String::as_str));
    for name in names {
        if !name.is_empty() && !unique.iter().any(|seen| seen.as_str() == name) {
            unique.push(name.to_owned());
        }
    }
    unique
}

fn push_credit(into: &mut Vec<String>, text: &str) {
    let text = text.trim();
    if !text.is_empty() {
        into.push(text.to_owned());
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncOutcome {
    Unchanged,
    Updated { total: usize },
    Coalesced,
}

#[derive(Debug)]
pub struct RegionSync {
    pub region: Region,
    pub outcome: Result<SyncOutcome, String>,
}

pub struct Snapshot {
    songs: HashMap<String, Arc<BackendSong>>,
    matcher: SongIndex,
    packs: EntityIndex,
    designers: EntityIndex,
    artists: EntityIndex,

    pack_index: HashMap<String, PackRow>,
    etag: String,
}
#[derive(Debug, Clone)]
pub struct PackRow {
    pub id: String,
    pub name: String,
    pub name_zh: String,
    pub section: String,
    pub sort: i32,
}
impl Snapshot {
    fn build(songs: Vec<BackendSong>, packs: Vec<PackDetail>, etag: String) -> Self {
        let mut by_id: HashMap<String, Arc<BackendSong>> = HashMap::with_capacity(songs.len());
        let mut cards: Vec<SongCard> = Vec::with_capacity(songs.len());
        let mut designers: Vec<String> = Vec::new();
        let mut artists: Vec<String> = Vec::new();
        for song in songs {
            let names = pack_names(&song);
            cards.push(
                SongCard::new(song.song_id.clone(), song.title.clone())
                    .with_aliases(song.aliases.clone())
                    .with_artist(song.artist.clone())
                    .with_packs(names),
            );
            push_credit(&mut artists, &song.artist);
            for chart in &song.charts {
                push_credit(&mut designers, &chart.chart_designer);
            }
            by_id.insert(song.song_id.clone(), Arc::new(song));
        }
        let mut pack_index: HashMap<String, PackRow> = HashMap::with_capacity(packs.len());
        let mut entries: Vec<(String, String, Vec<String>)> = Vec::with_capacity(packs.len());
        for pack in packs {
            let PackDetail {
                id,
                name,
                name_zh,
                section,
                sort,
                aliases,
            } = pack;
            let canonical = match name.trim().is_empty() {
                true => name_zh.trim().to_owned(),
                false => name.trim().to_owned(),
            };
            let mut extras: Vec<String> = vec![name_zh.clone(), id.clone()];
            extras.extend(aliases);
            entries.push((canonical, id.clone(), extras));
            pack_index.insert(
                id.clone(),
                PackRow {
                    id,
                    name,
                    name_zh,
                    section,
                    sort,
                },
            );
        }
        Self {
            songs: by_id,
            matcher: SongIndex::new(cards),
            packs: EntityIndex::build(entries),
            designers: EntityIndex::persons(designers),
            artists: EntityIndex::persons(artists),
            pack_index,
            etag,
        }
    }

    pub fn len(&self) -> usize {
        self.songs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.songs.is_empty()
    }

    pub fn etag(&self) -> &str {
        &self.etag
    }

    pub fn song(&self, id: &str) -> Option<Arc<BackendSong>> {
        self.songs.get(id).cloned()
    }

    pub fn songs(&self) -> impl Iterator<Item = &Arc<BackendSong>> {
        self.songs.values()
    }

    pub fn packs(&self) -> &EntityIndex {
        &self.packs
    }

    pub fn designers(&self) -> &EntityIndex {
        &self.designers
    }

    pub fn artists(&self) -> &EntityIndex {
        &self.artists
    }

    pub fn pack_meta(&self, id: &str) -> Option<&PackRow> {
        self.pack_index.get(id)
    }

    pub fn pack_rows(&self) -> impl Iterator<Item = &PackRow> {
        self.pack_index.values()
    }

    pub fn query(&self, query: &SongQuery) -> Result<SongSearch, String> {
        let filter = ScoreFilter::parse(&query.filter).map_err(|error| error.to_string())?;
        let text = query.text.trim();
        let mut hits: Vec<(Arc<BackendSong>, f64)> = match text.is_empty() {
            true => self
                .songs
                .values()
                .map(|song| (Arc::clone(song), 0.0))
                .collect(),
            false => self
                .matcher
                .search(text, &spec(), MATCH_ALL)
                .hits
                .iter()
                .filter_map(|hit| {
                    self.song(&hit.id)
                        .map(|song| (song, f64::from(hit.score)))
                })
                .collect(),
        };
        if let Some(filter) = filter.as_ref() {
            hits.retain(|(song, _)| keeps_song(filter, song));
        }
        match random_sort(query) {
            true => hits.shuffle(&mut rand::thread_rng()),
            false if text.is_empty() => hits.sort_by(|left, right| {
                max_constant(&right.0)
                    .partial_cmp(&max_constant(&left.0))
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| left.0.song_id.cmp(&right.0.song_id))
            }),
            false => {}
        }
        let total = hits.len();
        let limit = query.limit.unwrap_or(DEFAULT_SEARCH_LIMIT) as usize;
        let items: Vec<BackendSongHit> = hits
            .into_iter()
            .skip(query.offset as usize)
            .take(limit)
            .map(|(song, score)| BackendSongHit {
                song: song.as_ref().clone(),
                score: Some(score),
                match_field: None,
            })
            .collect();
        Ok(SongSearch {
            filter: query.filter.trim().to_string(),
            items,
            limit: i64::from(query.limit.unwrap_or(DEFAULT_SEARCH_LIMIT)),
            offset: i64::from(query.offset),
            query: text.to_string(),
            total,
        })
    }

    fn search(&self, query: &str) -> aurorix_plugin::aurorix_matcher::SearchResult {
        self.matcher.search(query, &spec(), SEARCH_LIMIT)
    }
}

pub struct ArcaIndex {
    intl: SnapshotSlot,
    cn: SnapshotSlot,
}

struct SnapshotSlot {
    snapshot: ArcSwapOption<Snapshot>,
    etag: Mutex<Option<String>>,
    generation: AtomicU64,
    fetch_count: AtomicU64,
    gate: tokio::sync::Mutex<()>,
    cache: Option<PathBuf>,
}

impl SnapshotSlot {
    fn new(cache: Option<PathBuf>) -> Self {
        Self {
            snapshot: ArcSwapOption::const_empty(),
            etag: Mutex::new(None),
            generation: AtomicU64::new(0),
            fetch_count: AtomicU64::new(0),
            gate: tokio::sync::Mutex::new(()),
            cache,
        }
    }

    fn load(&self) -> Option<Arc<Snapshot>> {
        self.snapshot.load_full()
    }

    fn etag(&self) -> Option<String> {
        self.etag
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    fn remember_etag(&self, etag: impl Into<String>) {
        let mut guard = self
            .etag
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let etag = etag.into();
        if !etag.is_empty() {
            *guard = Some(etag);
        }
    }

    fn install(&self, songs: Vec<BackendSong>, packs: Vec<PackDetail>, etag: String) -> usize {
        let snapshot = Snapshot::build(songs, packs, etag.clone());
        let total = snapshot.len();
        self.snapshot.store(Some(Arc::new(snapshot)));
        self.generation.fetch_add(1, Ordering::Release);
        self.remember_etag(etag);
        total
    }

    fn apply(
        &self,
        fetched: CatalogueFetch,
        decode: impl FnOnce(&[u8]) -> Result<CatalogueSnapshot, String>,
    ) -> Result<SyncOutcome, String> {
        let (header_etag, body) = match fetched {
            CatalogueFetch::NotModified { etag } => {
                if let Some(etag) = etag {
                    self.remember_etag(etag);
                }
                return Ok(SyncOutcome::Unchanged);
            }
            CatalogueFetch::Fresh { etag, body } => (etag, body),
        };
        let stored = decode(body.as_ref())?;
        if stored.songs.is_empty() {
            return Err(String::from("后端曲库为空"));
        }
        let etag = header_etag
            .filter(|tag| !tag.is_empty())
            .unwrap_or(stored.etag);
        let total = self.install(stored.songs, stored.packs, etag);
        self.persist(body.as_ref());
        Ok(SyncOutcome::Updated { total })
    }

    fn persist(&self, body: &[u8]) {
        let Some(path) = self.cache.as_ref() else {
            return;
        };
        let Some(parent) = path.parent() else {
            return;
        };
        if std::fs::create_dir_all(parent).is_err() {
            return;
        }
        let temporary = path.with_extension("tmp");
        if std::fs::write(&temporary, body).is_err() {
            return;
        }
        if std::fs::rename(&temporary, path).is_err() {
            let _ = std::fs::remove_file(&temporary);
        }
    }

    fn cold_start(&self) -> Option<usize> {
        let path = self.cache.as_ref()?;
        let raw = std::fs::read(path).ok()?;
        let stored = decode_catalogue(raw.as_slice()).ok()?;
        if stored.songs.is_empty() {
            return None;
        }
        Some(self.install(stored.songs, stored.packs, stored.etag))
    }
}

impl Default for ArcaIndex {
    fn default() -> Self {
        Self::new()
    }
}

impl ArcaIndex {
    pub fn new() -> Self {
        Self::with_cache(Some(cache_dir()))
    }

    pub fn with_cache(root: Option<PathBuf>) -> Self {
        Self {
            intl: SnapshotSlot::new(root.as_ref().map(|dir| dir.join(cache_name(Region::Intl)))),
            cn: SnapshotSlot::new(root.as_ref().map(|dir| dir.join(cache_name(Region::Cn)))),
        }
    }

    fn slot(&self, region: Region) -> &SnapshotSlot {
        if region.is_cn() {
            &self.cn
        } else {
            &self.intl
        }
    }

    pub fn ready(&self, region: Region) -> bool {
        self.slot(region).load().is_some()
    }

    pub fn snapshot(&self, region: Region) -> Option<Arc<Snapshot>> {
        self.slot(region).load()
    }

    pub fn song(&self, region: Region, id: &str) -> Option<Arc<BackendSong>> {
        self.snapshot(region).and_then(|snapshot| snapshot.song(id))
    }

    pub fn query(&self, region: Region, query: &SongQuery) -> Option<Result<SongSearch, String>> {
        self.snapshot(region).map(|snapshot| snapshot.query(query))
    }

    pub fn install(&self, region: Region, songs: Vec<BackendSong>) -> usize {
        self.slot(region).install(songs, Vec::new(), String::new())
    }

    pub fn cold_start(&self) -> usize {
        crate::model::REGIONS
            .iter()
            .filter_map(|region| self.slot(*region).cold_start())
            .sum()
    }

    pub fn fetch_count(&self, region: Region) -> u64 {
        self.slot(region).fetch_count.load(Ordering::Relaxed)
    }

    pub async fn sync(
        &self,
        backend: &ArcBackendNext,
        region: Region,
    ) -> Result<SyncOutcome, String> {
        let slot = self.slot(region);
        let seen = slot.generation.load(Ordering::Acquire);
        let _guard = slot.gate.lock().await;
        if slot.generation.load(Ordering::Acquire) != seen && slot.load().is_some() {
            return Ok(SyncOutcome::Coalesced);
        }
        let etag = slot.etag();
        slot.fetch_count.fetch_add(1, Ordering::Relaxed);
        let fetched = backend
            .catalogue_snapshot(region, etag.as_deref())
            .await
            .map_err(|error| error.user_message())?;
        slot.apply(fetched, decode_catalogue)
    }

    pub async fn sync_regions(&self, backend: &ArcBackendNext) -> Vec<RegionSync> {
        let mut results = Vec::with_capacity(crate::model::REGIONS.len());
        for region in crate::model::REGIONS {
            let outcome = self.sync(backend, region).await;
            results.push(RegionSync { region, outcome });
        }
        results
    }

    pub fn resolve(&self, region: Region, query: &str) -> Option<ResolvedSong> {
        let snapshot = self.snapshot(region)?;
        if let Some(id) = song_id_query(query) {
            let song = snapshot.song(id)?;
            return Some(ResolvedSong {
                matched: SongMatch {
                    best: SongHit {
                        song: song_of(song.as_ref()),
                        relevance: 1.0,
                        matched_by: MatchKind::Id,
                    },
                    exact: true,
                    ambiguous: false,
                    weak: false,
                    alternatives: Vec::new(),
                    total: 1,
                },
                songs: vec![song.as_ref().clone()],
            });
        }
        let found = snapshot.search(query);
        let total = found.hits.len();
        let picked = match &found.outcome {
            Match::Exact(hit) | Match::AutoSelected(hit) => std::slice::from_ref(hit),
            Match::Ambiguous { hits, .. } | Match::Suggested { hits, .. } => hits.as_slice(),
            Match::NotFound { .. } => return None,
        };
        let mut best: Option<SongHit> = None;
        let mut alternatives: Vec<SongHit> = Vec::new();
        let mut songs: Vec<BackendSong> = Vec::with_capacity(picked.len());
        for hit in picked {
            let Some(song) = snapshot.song(&hit.id) else {
                continue;
            };
            let item = SongHit {
                song: song_of(song.as_ref()),
                relevance: f64::from(hit.score),
                matched_by: kind_of(hit),
            };
            songs.push(song.as_ref().clone());
            if best.is_none() {
                best = Some(item);
            } else {
                alternatives.push(item);
            }
        }
        let matched = SongMatch {
            best: best?,
            exact: matches!(found.outcome, Match::Exact(_)),
            ambiguous: matches!(found.outcome, Match::Ambiguous { .. }),
            weak: matches!(found.outcome, Match::Suggested { .. }),
            alternatives,
            total,
        };
        Some(ResolvedSong { matched, songs })
    }

    pub fn judge(&self, region: Region, guess: &str, target: &str) -> Option<bool> {
        let snapshot = self.snapshot(region)?;
        if !snapshot.songs.contains_key(target) {
            return None;
        }
        Some(
            snapshot
                .matcher
                .judge(guess, target, &spec(), &JudgeOptions::default())
                .is_correct(),
        )
    }
}

pub fn install(backend: Arc<ArcBackendNext>) -> Arc<ArcaIndex> {
    let index = GLOBAL
        .get_or_init(|| {
            let index = Arc::new(ArcaIndex::new());
            let warm = index.cold_start();
            if warm > 0 {
                eprintln!("arcaea 本地曲库冷启已加载 {warm} 首");
            }
            spawn_sync(index.clone(), backend);
            index
        })
        .clone();
    index
}

pub fn global() -> Option<Arc<ArcaIndex>> {
    GLOBAL.get().cloned()
}

pub fn resolve(region: Region, query: &str) -> Option<ResolvedSong> {
    global().and_then(|index| index.resolve(region, query))
}

pub fn judge(region: Region, guess: &str, target: &str) -> Option<bool> {
    global().and_then(|index| index.judge(region, guess, target))
}

pub fn song(region: Region, id: &str) -> Option<Arc<BackendSong>> {
    global().and_then(|index| index.song(region, id))
}

pub fn query(region: Region, query: &SongQuery) -> Result<SongSearch, String> {
    match global().and_then(|index| index.query(region, query)) {
        Some(result) => result,
        None => Err(String::from("本地曲库索引还在准备中，稍后再试")),
    }
}

pub fn ready(region: Region) -> bool {
    global().map(|index| index.ready(region)).unwrap_or(false)
}

pub async fn refresh_all(backend: &ArcBackendNext) -> Vec<RegionSync> {
    let Some(index) = global() else {
        return crate::model::REGIONS
            .iter()
            .map(|region| RegionSync {
                region: *region,
                outcome: Err(String::from("本地曲库索引尚未安装")),
            })
            .collect();
    };
    let results = index.sync_regions(backend).await;
    for item in &results {
        match &item.outcome {
            Ok(SyncOutcome::Updated { total }) => {
                eprintln!("arcaea 本地曲库已同步 {} 首（{}）", total, item.region.as_str());
            }
            Ok(SyncOutcome::Unchanged | SyncOutcome::Coalesced) => {}
            Err(error) => aurorix_log::module("arcaea").warn(&format!(
                "曲库同步后刷新本地索引失败（{}）：{error}",
                item.region.as_str()
            )),
        }
    }
    results
}

fn spawn_sync(index: Arc<ArcaIndex>, backend: Arc<ArcBackendNext>) {
    for region in crate::model::REGIONS {
        let index = index.clone();
        let backend = backend.clone();
        tokio::spawn(async move {
            let mut attempt = 0usize;
            loop {
                match index.sync(&backend, region).await {
                    Ok(SyncOutcome::Updated { total }) => {
                        eprintln!("arcaea 本地曲库已同步 {} 首（{}）", total, region.as_str());
                        attempt = 0;
                        tokio::time::sleep(Duration::from_secs(REVALIDATE_SECONDS)).await;
                    }
                    Ok(SyncOutcome::Unchanged | SyncOutcome::Coalesced) => {
                        attempt = 0;
                        tokio::time::sleep(Duration::from_secs(REVALIDATE_SECONDS)).await;
                    }
                    Err(error) => {
                        let wait = RETRY_DELAYS[attempt.min(RETRY_DELAYS.len() - 1)];
                        eprintln!(
                            "arcaea 本地曲库同步失败（{}）：{error}，{}s 后重试",
                            region.as_str(),
                            wait
                        );
                        tokio::time::sleep(Duration::from_secs(wait)).await;
                        attempt += 1;
                    }
                }
            }
        });
    }
}

fn decode_catalogue(body: &[u8]) -> Result<CatalogueSnapshot, String> {
    serde_json::from_slice(body).map_err(|error| format!("曲库快照解析失败：{error}"))
}

fn cache_dir() -> PathBuf {
    match std::env::var(CACHE_DIR_ENV) {
        Ok(dir) if !dir.trim().is_empty() => PathBuf::from(dir),
        _ => Path::new(aurorix_db::DEFAULT_DATA_DIR)
            .join("cache")
            .join("arcaea"),
    }
}

fn cache_name(region: Region) -> String {
    format!("{}-{}.json", CACHE_FILE_PREFIX, region.as_str())
}

pub fn entity_spec() -> QuerySpec {
    spec()
}

fn random_sort(query: &SongQuery) -> bool {
    query
        .sort
        .split(',')
        .any(|key| key.trim().trim_start_matches('-') == "random")
}

fn max_constant(song: &BackendSong) -> f64 {
    song.charts
        .iter()
        .filter_map(|chart| chart.constant)
        .fold(0.0_f64, f64::max)
}

fn keeps_song(filter: &ScoreFilter, song: &BackendSong) -> bool {
    let deleted_allowed = filter.deleted().is_some();
    song.charts.iter().any(|chart| {
        (deleted_allowed || !chart.deleted) && filter.matches_chart(&SongChart { song, chart })
    })
}

struct SongChart<'a> {
    song: &'a BackendSong,
    chart: &'a BackendChart,
}

impl ChartView for SongChart<'_> {
    fn facts(&self) -> ChartFacts<'_> {
        let rating_class = arc_contract::RatingClass::new(self.chart.rating_class);
        let difficulty = arc_contract::Difficulty::parse(self.chart.difficulty.as_str())
            .filter(|difficulty| difficulty.rating_class() == rating_class)
            .or_else(|| arc_contract::Difficulty::from_rating_class(rating_class))
            .unwrap_or(arc_contract::Difficulty::Past);
        ChartFacts {
            id: self.song.song_id.as_str(),
            title: self.song.title.as_str(),
            artist: self.song.artist.as_str(),
            aliases: self.song.aliases.as_slice(),
            bpm: bpm_range(self.chart.bpm.as_str()).or_else(|| bpm_range(self.song.bpm.as_str())),
            set: self.song.set.as_str(),
            pack_name: self.song.pack_name.as_str(),
            pack_name_zh: self.song.pack_name_zh.as_str(),
            pack_aliases: self.song.pack_aliases.as_slice(),
            side: self.song.side,
            release_ts: self.song.release_ts,
            difficulty,
            rating_class: difficulty.rating_class(),
            level_label: self.chart.rating_display.as_str(),
            constant: self.chart.constant,
            note: self.chart.note.map(i64::from),
            designer: self.chart.chart_designer.as_str(),
            deleted: self.chart.deleted,
        }
    }
}

fn bpm_range(text: &str) -> Option<(f64, f64)> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    match text.split_once('-') {
        Some((low, high)) => match (low.trim().parse::<f64>(), high.trim().parse::<f64>()) {
            (Ok(low), Ok(high)) if low > 0.0 && high >= low => Some((low, high)),
            _ => None,
        },
        None => text.parse::<f64>().ok().filter(|bpm| *bpm > 0.0).map(|bpm| (bpm, bpm)),
    }
}

fn kind_of(hit: &MatcherHit) -> MatchKind {
    match hit.tier {
        Tier::Exact => match hit.field {
            Field::Title => MatchKind::Title,
            _ => MatchKind::Alias,
        },
        _ => MatchKind::Fuzzy,
    }
}

fn spec() -> QuerySpec {
    QuerySpec::new(crate::model::difficulty_spec().clone(), LevelSpec::new(1, 12))
}

fn song_id_query(query: &str) -> Option<&str> {
    let rest = query.trim().strip_prefix(SONG_ID_PREFIX)?.trim_start();
    let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
    match rest.get(..end) {
        Some(id) if !id.is_empty() => Some(id),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song(id: &str, title: &str, aliases: &[&str]) -> BackendSong {
        BackendSong {
            song_id: String::from(id),
            title: String::from(title),
            aliases: aliases.iter().map(|alias| alias.to_string()).collect(),
            ..crate::backend::blank_song()
        }
    }

    fn index() -> ArcaIndex {
        let index = ArcaIndex::with_cache(None);
        index.install(
            Region::Intl,
            vec![
                song("fractureray", "Fracture Ray", &["骨折光"]),
                song("grievouslady", "Grievous Lady", &["病女"]),
                song("galacticlove", "Galactic Love", &[]),
            ],
        );
        index
    }

    fn catalogue_body() -> Vec<u8> {
        serde_json::json!({
            "etag": "v1",
            "songs": [{
                "song_id": "fractureray",
                "title": "Fracture Ray",
                "aliases": ["骨折光"],
                "charts": [{
                    "rating_class": 3,
                    "difficulty": "FTR",
                    "rating": 9,
                    "rating_display": "9",
                    "constant": 9.6
                }]
            }]
        })
        .to_string()
        .into_bytes()
    }

    #[test]
    fn local_lookup_answers_without_the_backend() {
        let index = index();
        assert!(index.ready(Region::Intl));
        assert!(!index.ready(Region::Cn));
        assert_eq!(
            index
                .resolve(Region::Intl, "病女")
                .map(|found| found.matched.best.song.id),
            Some(String::from("grievouslady"))
        );
        assert_eq!(
            index
                .resolve(Region::Intl, "Fracture Ray")
                .map(|found| found.matched.best.song.id),
            Some(String::from("fractureray"))
        );
    }

    #[test]
    fn difficulty_and_level_suffixes_are_stripped_before_matching() {
        let index = index();
        for probe in ["病女 11", "病女 FTR", "病女 (FTR)", "grievousladybyd"] {
            let found = index
                .resolve(Region::Intl, probe)
                .unwrap_or_else(|| panic!("{probe} 应该能命中"));
            assert_eq!(found.matched.best.song.id, "grievouslady", "{probe}");
        }
    }

    #[test]
    fn explicit_alias_beats_derived_initials() {
        let index = ArcaIndex::with_cache(None);
        index.install(
            Region::Intl,
            vec![
                song("galacticlove", "Galactic Love", &[]),
                song("grimlights", "Grim Lights", &[]),
                song("distortedfate", "Distorted Fate", &["df"]),
            ],
        );
        assert_eq!(
            index
                .resolve(Region::Intl, "df")
                .map(|found| found.matched.best.song.id),
            Some(String::from("distortedfate")),
            "显式别名必须压过 GL/DF 这类派生首字母"
        );
        let ambiguous = index
            .resolve(Region::Intl, "gl")
            .expect("两首曲目的首字母都是 gl");
        assert_eq!(ambiguous.matched.best.song.id, "galacticlove");
        assert!(
            ambiguous.matched.needs_pick(),
            "两首并列时必须让用户选，而不是硬指一首"
        );
    }

    #[test]
    fn decision_drives_needs_pick() {
        let index = index();
        let fuzzy = index
            .resolve(Region::Intl, "fracture rayy")
            .expect("拼错也该给出结论");
        assert!(
            !fuzzy.matched.needs_pick(),
            "唯一高分领先时不能反过来拦成候选列表"
        );
        let tied = index
            .resolve(Region::Intl, "gl")
            .expect("两首首字母都命中");
        assert!(tied.matched.needs_pick(), "近分并列必须走候选列表交互");
        assert_eq!(tied.matched.alternatives.len(), 1);
    }

    #[test]
    fn ambiguous_aliases_offer_every_clickable_candidate() {
        let index = ArcaIndex::with_cache(None);
        index.install(
            Region::Intl,
            vec![
                song("bigcc", "大 CC", &["cc"]),
                song("smallcc", "小 CC", &["cc"]),
                song("ccc", "CCC", &["cc"]),
            ],
        );
        let found = index
            .resolve(Region::Intl, "cc")
            .expect("三首曲目都挂着同名别名");
        assert!(found.matched.needs_pick(), "三首并列必须走候选列表");
        assert_eq!(found.matched.total, 3, "三首都要算进候选");
        assert_eq!(found.matched.alternatives.len(), 2, "首名之外还有两首可点");
        let mut ids: Vec<&str> = std::iter::once(found.matched.best.song.id.as_str())
            .chain(
                found
                    .matched
                    .alternatives
                    .iter()
                    .map(|hit| hit.song.id.as_str()),
            )
            .collect();
        ids.sort_unstable();
        assert_eq!(ids, vec!["bigcc", "ccc", "smallcc"]);
    }

    #[test]
    fn judge_is_target_scoped() {
        let index = index();
        assert_eq!(index.judge(Region::Intl, "病女", "grievouslady"), Some(true));
        assert_eq!(index.judge(Region::Intl, "gl", "grievouslady"), Some(true));
        assert_eq!(index.judge(Region::Intl, "s", "grievouslady"), Some(false));
        assert_eq!(
            index.judge(Region::Intl, "fracture ray", "grievouslady"),
            Some(false)
        );
        assert_eq!(index.judge(Region::Intl, "病女", "missing"), None);
        assert_eq!(index.judge(Region::Cn, "病女", "grievouslady"), None);
    }

    #[test]
    fn song_id_prefix_picks_without_fuzzy() {
        let index = ArcaIndex::with_cache(None);
        index.install(
            Region::Intl,
            vec![
                song("renegade", "Renegade", &[]),
                song("renegadeark", "Renegade", &[]),
            ],
        );
        let tied = index
            .resolve(Region::Intl, "renegade")
            .expect("同名两首必须出结论");
        assert!(tied.matched.needs_pick(), "同名曲必须让用户选");
        for (probe, expect) in [
            ("id:renegade", "renegade"),
            ("id:renegadeark", "renegadeark"),
            ("id:renegadeark ftr", "renegadeark"),
        ] {
            let found = index.resolve(Region::Intl, probe).expect("显式 ID 必须命中");
            assert_eq!(found.matched.best.song.id, expect, "{probe}");
            assert!(!found.matched.needs_pick(), "{probe} 不能再让用户选");
            assert_eq!(found.songs.len(), 1, "{probe}");
        }
        assert!(
            index.resolve(Region::Intl, "id:nope").is_none(),
            "不存在的 ID 要落空"
        );
    }

    #[test]
    fn a_not_modified_snapshot_never_rebuilds_the_index() {
        let index = index();
        let slot = index.slot(Region::Intl);
        let before = slot.load().expect("快照已安装");
        let generation = slot.generation.load(Ordering::Acquire);
        let mut decoded = false;
        let outcome = slot
            .apply(
                CatalogueFetch::NotModified {
                    etag: Some(String::from("v1")),
                },
                |_| {
                    decoded = true;
                    Ok(CatalogueSnapshot {
                        etag: String::new(),
                        songs: Vec::new(),
                        packs: Vec::new(),
                    })
                },
            )
            .expect("304 不是失败");
        assert_eq!(outcome, SyncOutcome::Unchanged, "304 要短路成未变更");
        assert!(!decoded, "304 不能触发任何解析");
        assert_eq!(
            slot.generation.load(Ordering::Acquire),
            generation,
            "304 不能重建索引"
        );
        let after = slot.load().expect("快照仍在");
        assert!(Arc::ptr_eq(&before, &after), "同一个不可变快照必须原样保留");
        assert_eq!(slot.etag().as_deref(), Some("v1"), "304 的 ETag 要记住");
    }

    #[test]
    fn a_cold_start_hits_the_local_cache_without_any_http() {
        let root = std::env::temp_dir().join(format!("arcaea-index-cold-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("测试目录要能建");
        std::fs::write(root.join(cache_name(Region::Intl)), catalogue_body()).expect("快照要能落盘");
        let index = ArcaIndex::with_cache(Some(root.clone()));
        assert!(!index.ready(Region::Intl), "冷启前没有任何快照");
        assert_eq!(index.cold_start(), 1, "冷启要从本地缓存装一份快照");
        assert!(index.ready(Region::Intl));
        assert_eq!(
            index.fetch_count(Region::Intl),
            0,
            "冷启命中本地缓存时不能发任何请求"
        );
        assert_eq!(
            index
                .snapshot(Region::Intl)
                .map(|snapshot| snapshot.etag().to_string())
                .as_deref(),
            Some("v1"),
            "本地缓存的 ETag 要一起恢复"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn a_snapshot_keeps_pack_and_artist_indexes() {
        let mut track = song("fractureray", "Fracture Ray", &[]);
        track.artist = String::from("Ponchi♪ feat.はぁち");
        let snapshot = Snapshot::build(
            vec![track],
            vec![PackDetail {
                id: String::from("blackfate"),
                name: String::from("Black Fate"),
                name_zh: String::from("黑命"),
                section: String::from("mainstory"),
                sort: 1,
                aliases: vec![String::from("黑皇帝")],
            }],
            String::from("v1"),
        );
        assert_eq!(snapshot.packs().exact("black fate"), Some("Black Fate"));
        assert_eq!(snapshot.packs().alias_exact("黑皇帝"), Some("Black Fate"));
        assert_eq!(
            snapshot.artists().alias_exact("はぁち"),
            Some("Ponchi♪ feat.はぁち")
        );
        assert!(snapshot.designers().is_empty());
    }

    #[test]
    fn a_deleted_chart_stays_hidden_until_it_is_asked_for() {
        let mut track = song("particlearts", "Particle Arts", &[]);
        let mut chart = crate::backend::blank_chart();
        chart.deleted = true;
        track.charts = vec![chart];
        assert!(!keeps_song(&ScoreFilter::text_only(""), &track));
        let asked = ScoreFilter::parse("deleted=1")
            .expect("表达式要能解析")
            .expect("已删除是显式条件");
        assert!(keeps_song(&asked, &track));
    }


    #[test]
    fn a_single_high_relevance_candidate_is_hit_directly() {
        let index = ArcaIndex::with_cache(None);
        index.install(
            Region::Intl,
            vec![
                song("xxiumandpurplehaze", "Xxium and Purple haze", &[]),
                song("fractureray", "Fracture Ray", &[]),
                song("grievouslady", "Grievous Lady", &[]),
                song("lumia", "Lumia", &[]),
            ],
        );
        let found = index.resolve(Region::Intl, "xxium").expect("xxium 必须命中");
        assert_eq!(found.matched.best.song.id, "xxiumandpurplehaze");
        assert!(
            !found.matched.needs_pick(),
            "高相关度只有一首时必须直出，实际候选 {} 首",
            found.matched.alternatives.len() + 1
        );
    }

    #[test]
    fn low_relevance_tails_are_trimmed_from_the_candidate_list() {
        let index = ArcaIndex::with_cache(None);
        index.install(
            Region::Intl,
            vec![
                song("fractureray", "Fracture Ray", &[]),
                song("fracturerayt", "Fracture Ray (Arcaea TanoC)", &[]),
                song("fracturerayv", "Fracture Ray (ver.2)", &[]),
                song("lumia", "Lumia", &[]),
                song("grievouslady", "Grievous Lady", &[]),
            ],
        );
        let found = index
            .resolve(Region::Intl, "fracture")
            .expect("fracture 必须命中");
        let ids: Vec<&str> = std::iter::once(found.matched.best.song.id.as_str())
            .chain(
                found
                    .matched
                    .alternatives
                    .iter()
                    .map(|hit| hit.song.id.as_str()),
            )
            .collect();
        assert!(ids.contains(&"fractureray"), "{ids:?}");
        assert!(
            !ids.contains(&"lumia") && !ids.contains(&"grievouslady"),
            "低分尾巴必须被裁掉，实际 {ids:?}"
        );
        assert!(ids.len() <= 5, "候选数量必须有上限，实际 {ids:?}");
    }
}
