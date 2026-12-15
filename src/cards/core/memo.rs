use std::fmt::{Debug, Write};
use std::hash::{Hash, Hasher};
use std::sync::OnceLock;
use std::time::Duration;

use aurorix_render::memory::resource_cache_limit;
use moka::sync::Cache;
use rustc_hash::{FxBuildHasher, FxHasher};

pub const MAX_BYTES: usize = 32 * 1024 * 1024;

const TIME_TO_LIVE: Duration = Duration::from_secs(30 * 60);

const TIME_TO_IDLE: Duration = Duration::from_secs(10 * 60);

pub fn budget() -> usize {
    (resource_cache_limit() / 2).clamp(1, MAX_BYTES)
}

struct Sink(FxHasher);

impl Write for Sink {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        self.0.write(text.as_bytes());
        Ok(())
    }
}

pub fn fingerprint(tag: &str, input: &impl Debug) -> u64 {
    let mut sink = Sink(FxHasher::default());
    let _ = write!(sink, "{tag}|{input:?}");
    sink.0.finish()
}

pub fn fingerprint_page(
    tag: &str,
    page: crate::cards::theme::ThemePage,
    theme: &crate::cards::theme::Theme,
    input: &impl Debug,
) -> u64 {
    let base = fingerprint(tag, input);
    if theme.is_official() || !theme.covers(page) {
        return base;
    }
    let mut sink = Sink(FxHasher::default());
    sink.0.write_u64(base);
    let _ = write!(sink, "{}|{}", theme.name, theme.digest());
    sink.0.finish()
}

pub fn key_of(tag: &str, parts: impl Hash) -> u64 {
    let mut hasher = FxHasher::default();
    tag.hash(&mut hasher);
    parts.hash(&mut hasher);
    hasher.finish()
}

#[derive(Clone)]
struct Entry<T> {
    value: T,
    bytes: u32,
}

impl<T> Entry<T> {
    fn new(value: T, bytes: usize) -> Self {
        Self {
            value,
            bytes: bytes.clamp(1, u32::MAX as usize) as u32,
        }
    }
}

pub struct Memo<T> {
    cache: Cache<u64, Entry<T>, FxBuildHasher>,
}

impl<T: Clone + Send + Sync + 'static> Memo<T> {
    pub fn new(budget: usize) -> Self {
        Self {
            cache: Cache::builder()
                .max_capacity(budget.clamp(1, MAX_BYTES) as u64)
                .weigher(|_key: &u64, entry: &Entry<T>| entry.bytes)
                .time_to_live(TIME_TO_LIVE)
                .time_to_idle(TIME_TO_IDLE)
                .build_with_hasher(FxBuildHasher),
        }
    }

    pub fn fetch(&self, key: u64, build: impl FnOnce() -> Option<(T, usize)>) -> Option<T> {
        self.cache
            .try_get_with(key, || {
                build()
                    .map(|(value, bytes)| Entry::new(value, bytes))
                    .ok_or(())
            })
            .ok()
            .map(|entry| entry.value)
    }
}

#[cfg(test)]
impl<T: Clone + Send + Sync + 'static> Memo<T> {
    fn flush(&self) {
        self.cache.run_pending_tasks();
    }

    fn weighted(&self) -> u64 {
        self.cache.weighted_size()
    }

    fn len(&self) -> u64 {
        self.cache.entry_count()
    }
}

pub fn cached<T: Clone + Send + Sync + 'static>(
    cell: &'static OnceLock<Memo<T>>,
    key: u64,
    build: impl FnOnce() -> Option<(T, usize)>,
) -> Option<T> {
    cell.get_or_init(|| Memo::new(budget())).fetch(key, build)
}

/// 大件缓存: 整屏贴图(单张 30MB 级)放不进默认预算, 单独给一份更大的额度, 否则每帧都会重建.
pub fn cached_large<T: Clone + Send + Sync + 'static>(
    cell: &'static OnceLock<Memo<T>>,
    key: u64,
    build: impl FnOnce() -> Option<(T, usize)>,
) -> Option<T> {
    cell.get_or_init(|| Memo::new(LARGE_BYTES))
        .fetch(key, build)
}

pub const LARGE_BYTES: usize = 96 * 1024 * 1024;

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    use super::*;

    #[test]
    fn case_memo_merges_same_key_builds() {
        static CELL: OnceLock<Memo<u32>> = OnceLock::new();
        let builds = Arc::new(AtomicUsize::new(0));
        let threads: Vec<_> = (0..6)
            .map(|_| {
                let builds = Arc::clone(&builds);
                std::thread::spawn(move || {
                    cached(&CELL, key_of("merge", 7u64), || {
                        std::thread::sleep(Duration::from_millis(80));
                        builds.fetch_add(1, Ordering::SeqCst);
                        Some((11u32, 4))
                    })
                })
            })
            .collect();
        for thread in threads {
            assert_eq!(thread.join().expect("并发构建线程"), Some(11));
        }
        assert_eq!(builds.load(Ordering::SeqCst), 1, "同键并发只允许构建一次");
    }

    #[test]
    fn case_memo_weigher_caps_bytes() {
        let memo = Memo::new(MAX_BYTES);
        let chunk = 8 * 1024 * 1024;
        for index in 0..6u64 {
            assert!(memo.fetch(index, || Some((index as u32, chunk))).is_some());
        }
        memo.flush();
        assert!(
            memo.weighted() <= MAX_BYTES as u64,
            "字节权重必须被压回 32MB 上限之内, 实际 {}",
            memo.weighted()
        );
        assert!(memo.len() < 6, "超限的旧条目必须被淘汰, 实际 {}", memo.len());
    }

    #[test]
    fn case_key_is_stable_and_structured() {
        assert_eq!(key_of("tile", ("a.png", 40, 40)), key_of("tile", ("a.png", 40, 40)));
        assert_ne!(key_of("tile", ("a.png", 40, 40)), key_of("tile", ("a.png", 40, 41)));
        assert_ne!(key_of("tile", ("a.png", 40, 40)), key_of("char", ("a.png", 40, 40)));
        assert_eq!(fingerprint("trend", &[1, 2, 3]), fingerprint("trend", &[1, 2, 3]));
        assert_ne!(fingerprint("trend", &[1, 2, 3]), fingerprint("trend", &[1, 2, 4]));
    }
}
