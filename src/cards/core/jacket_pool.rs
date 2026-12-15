use std::hash::{Hash, Hasher};
use std::path::Path;
use std::sync::OnceLock;

use rustc_hash::FxHasher;

const POOL_FILE: &str = "jacket_pool.json";

const POOL_VERSION: i32 = 1;

#[derive(serde::Deserialize)]
struct PoolDoc {
    #[serde(default)]
    version: i32,
    #[serde(default)]
    jackets: Vec<String>,
}

fn pool() -> &'static [String] {
    static POOL: OnceLock<Vec<String>> = OnceLock::new();
    POOL.get_or_init(|| {
        let root = crate::assets_root();
        let Ok(text) = std::fs::read_to_string(root.join(POOL_FILE)) else {
            return Vec::new();
        };
        let Ok(doc) = serde_json::from_str::<PoolDoc>(&text) else {
            return Vec::new();
        };
        if doc.version != POOL_VERSION {
            return Vec::new();
        }
        let mut ids: Vec<String> = doc
            .jackets
            .into_iter()
            .map(|id| id.trim().to_string())
            .filter(|id| !id.is_empty())
            .filter(|id| has_art(&root, id))
            .collect();
        ids.sort();
        ids.dedup();
        ids
    })
}

fn has_art(root: &Path, id: &str) -> bool {
    root.join("jackets").join(format!("{id}.jpg")).exists()
        || root.join("jacket_thumbs").join(format!("{id}.jpg")).exists()
}

pub fn seed64(parts: &[&str]) -> u64 {
    let mut hasher = FxHasher::default();
    for part in parts {
        part.hash(&mut hasher);
    }
    hasher.finish()
}

pub fn board_art(parts: &[&str]) -> Option<&'static str> {
    let ids = pool();
    if ids.is_empty() {
        return None;
    }
    Some(&ids[(seed64(parts) % ids.len() as u64) as usize])
}

pub fn ledger_art(parts: &[&str]) -> Option<&'static str> {
    let ids = pool();
    if ids.is_empty() {
        return None;
    }
    Some(&ids[(seed64(parts) % ids.len() as u64) as usize])
}

/// 池内曲绘数量.
pub fn pool_len() -> usize {
    pool().len()
}

/// 按索引取池内曲绘 id.
pub fn pool_at(index: usize) -> Option<&'static str> {
    pool().get(index).map(String::as_str)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_096() {
        let a = seed64(&["trend", "12.345", "40"]);
        let b = seed64(&["trend", "12.345", "40"]);
        let c = seed64(&["trend", "12.346", "40"]);
        assert_eq!(a, b);
        assert_ne!(a, c);
    }

    #[test]
    fn case_097() {
        assert_eq!(seed64(&[]), FxHasher::default().finish());
        assert_eq!(seed64(&["a", "b"]), seed64(&["a", "b"]));
        assert_ne!(seed64(&["a", "b"]), seed64(&["ab"]), "分段参与哈希, 不能拼成同一个种子");
    }
}
