use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use arc_swap::ArcSwapOption;
use aurorix_plugin::aurorix_matcher::{
    DifficultySpec, Field, Hit, JudgeOptions, LevelSpec, QuerySpec, SongCard, SongIndex, Tier,
};

use crate::backend::{ArcBackendNext, Song as BackendSong};
use crate::commands::bridge::{song_of, ResolvedSong};
use crate::domain::{MatchKind, SongHit};
use crate::model::Region;

pub const SEARCH_LIMIT: usize = 20;

pub const SYNC_INTERVAL: Duration = Duration::from_secs(1800);

pub const REFRESH_DEBOUNCE: Duration = Duration::from_secs(30);

pub const TICK: Duration = Duration::from_secs(5);

pub const RETRY_DELAYS: [u64; 5] = [5, 15, 60, 180, 600];

static GLOBAL: OnceLock<Arc<ArcaIndex>> = OnceLock::new();

pub struct Snapshot {
    songs: HashMap<String, Arc<BackendSong>>,
    matcher: SongIndex,
}

impl Snapshot {
    pub fn len(&self) -> usize {
        self.songs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.songs.is_empty()
    }

    pub fn song(&self, id: &str) -> Option<Arc<BackendSong>> {
        self.songs.get(id).cloned()
    }

    pub fn songs(&self) -> impl Iterator<Item = &Arc<BackendSong>> {
        self.songs.values()
    }

    fn search(&self, query: &str) -> aurorix_plugin::aurorix_matcher::SearchResult {
        self.matcher.search(query, &spec(), SEARCH_LIMIT)
    }
}

pub struct ArcaIndex {
    intl: ArcSwapOption<Snapshot>,
    cn: ArcSwapOption<Snapshot>,
    intl_synced: AtomicI64,
    cn_synced: AtomicI64,
    intl_dirty: AtomicBool,
    cn_dirty: AtomicBool,
}

impl Default for ArcaIndex {
    fn default() -> Self {
        Self::new()
    }
}

impl ArcaIndex {
    pub fn new() -> Self {
        Self {
            intl: ArcSwapOption::const_empty(),
            cn: ArcSwapOption::const_empty(),
            intl_synced: AtomicI64::new(0),
            cn_synced: AtomicI64::new(0),
            intl_dirty: AtomicBool::new(false),
            cn_dirty: AtomicBool::new(false),
        }
    }

    fn slot(&self, region: Region) -> &ArcSwapOption<Snapshot> {
        if region.is_cn() {
            &self.cn
        } else {
            &self.intl
        }
    }

    fn dirty(&self, region: Region) -> &AtomicBool {
        if region.is_cn() {
            &self.cn_dirty
        } else {
            &self.intl_dirty
        }
    }

    fn synced(&self, region: Region) -> &AtomicI64 {
        if region.is_cn() {
            &self.cn_synced
        } else {
            &self.intl_synced
        }
    }

    pub fn ready(&self, region: Region) -> bool {
        self.slot(region).load().is_some()
    }

    pub fn snapshot(&self, region: Region) -> Option<Arc<Snapshot>> {
        self.slot(region).load_full()
    }

    pub fn song(&self, region: Region, id: &str) -> Option<Arc<BackendSong>> {
        self.snapshot(region).and_then(|snapshot| snapshot.song(id))
    }

    pub fn install(&self, region: Region, songs: Vec<BackendSong>) -> usize {
        let mut by_id: HashMap<String, Arc<BackendSong>> = HashMap::with_capacity(songs.len());
        let mut cards: Vec<SongCard> = Vec::with_capacity(songs.len());
        for song in songs {
            cards.push(
                SongCard::new(song.song_id.clone(), song.title.clone())
                    .with_aliases(song.aliases.clone()),
            );
            by_id.insert(song.song_id.clone(), Arc::new(song));
        }
        let total = cards.len();
        let snapshot = Snapshot {
            songs: by_id,
            matcher: SongIndex::new(cards),
        };
        self.slot(region).store(Some(Arc::new(snapshot)));
        self.synced(region).store(now(), Ordering::Relaxed);
        total
    }

    pub async fn sync(&self, backend: &ArcBackendNext, region: Region) -> Result<usize, String> {
        let search = backend
            .catalogue(region)
            .await
            .map_err(|error| error.user_message())?;
        let songs: Vec<BackendSong> = search.items.into_iter().map(|hit| hit.song).collect();
        if songs.is_empty() {
            return Err(String::from("后端曲库为空"));
        }
        Ok(self.install(region, songs))
    }

    pub fn resolve(&self, region: Region, query: &str) -> Option<ResolvedSong> {
        let snapshot = self.snapshot(region)?;
        let found = snapshot.search(query);
        let total = found.hits.len();
        let mut hits: Vec<SongHit> = Vec::with_capacity(found.hits.len());
        let mut songs: Vec<BackendSong> = Vec::with_capacity(found.hits.len());
        for hit in &found.hits {
            let Some(song) = snapshot.song(&hit.id) else {
                continue;
            };
            hits.push(SongHit {
                song: song_of(song.as_ref()),
                relevance: f64::from(hit.score),
                matched_by: kind_of(hit),
            });
            songs.push(song.as_ref().clone());
        }
        let matched = crate::domain::resolve_hits(hits, total, query)?;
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

    pub fn due(&self, region: Region, window: Duration) -> bool {
        let last = self.synced(region).load(Ordering::Relaxed);
        last == 0 || now() - last >= window.as_secs() as i64
    }

    pub fn mark_attempt(&self, region: Region) {
        self.synced(region).store(now(), Ordering::Relaxed);
    }

    pub fn request_refresh(&self, region: Region) {
        if !self.due(region, REFRESH_DEBOUNCE) {
            return;
        }
        self.mark_attempt(region);
        self.dirty(region).store(true, Ordering::Relaxed);
    }

    fn take_dirty(&self, region: Region) -> bool {
        self.dirty(region).swap(false, Ordering::Relaxed)
    }
}

pub fn install(backend: Arc<ArcBackendNext>) -> Arc<ArcaIndex> {
    let index = GLOBAL
        .get_or_init(|| {
            let index = Arc::new(ArcaIndex::new());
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

pub fn ready(region: Region) -> bool {
    global().map(|index| index.ready(region)).unwrap_or(false)
}

pub fn request_refresh(region: Region) {
    if let Some(index) = global() {
        index.request_refresh(region);
    }
}

fn spawn_sync(index: Arc<ArcaIndex>, backend: Arc<ArcBackendNext>) {
    tokio::spawn(async move {
        for region in crate::model::REGIONS {
            let mut attempt = 0usize;
            loop {
                match index.sync(&backend, region).await {
                    Ok(total) => {
                        eprintln!("arcaea 本地曲库已同步 {} 首（{}）", total, region.as_str());
                        break;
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
        }
        let mut last = Instant::now();
        loop {
            tokio::time::sleep(TICK).await;
            for region in crate::model::REGIONS {
                if !index.take_dirty(region) {
                    continue;
                }
                if let Err(error) = index.sync(&backend, region).await {
                    eprintln!("arcaea 别名刷新失败（{}）：{error}", region.as_str());
                }
            }
            if last.elapsed() < SYNC_INTERVAL {
                continue;
            }
            last = Instant::now();
            for region in crate::model::REGIONS {
                if let Err(error) = index.sync(&backend, region).await {
                    eprintln!("arcaea 定时同步失败（{}）：{error}", region.as_str());
                }
            }
        }
    });
}

fn kind_of(hit: &Hit) -> MatchKind {
    match hit.tier {
        Tier::Exact => match hit.field {
            Field::Title => MatchKind::Title,
            _ => MatchKind::Alias,
        },
        _ => MatchKind::Fuzzy,
    }
}

fn spec() -> QuerySpec {
    QuerySpec::new(
        DifficultySpec::from_pairs([
            ("pst", "past"),
            ("past", "past"),
            ("prs", "present"),
            ("present", "present"),
            ("ftr", "future"),
            ("future", "future"),
            ("byd", "beyond"),
            ("beyond", "beyond"),
            ("etr", "eternal"),
            ("eternal", "eternal"),
            ("ins", "ins"),
            ("insane", "ins"),
        ]),
        LevelSpec::new(1, 12),
    )
}

fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|span| span.as_secs() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn song(id: &str, title: &str, aliases: &[&str]) -> BackendSong {
        BackendSong {
            song_id: String::from(id),
            title: String::from(title),
            aliases: aliases.iter().map(|alias| alias.to_string()).collect(),
            ..BackendSong::default()
        }
    }

    fn index() -> ArcaIndex {
        let index = ArcaIndex::new();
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
        let index = ArcaIndex::new();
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
            ambiguous.matched.needs_pick("gl"),
            "两首并列时必须让用户选，而不是硬指一首"
        );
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
}
