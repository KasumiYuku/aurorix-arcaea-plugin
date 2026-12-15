use super::*;
use std::path::Path;

pub fn check(root: &Path) -> Vec<String> {
    let mut out = Vec::new();
    if root.join("skins").is_dir() {
        out.push(String::from(
            "skins/ 是改名前的目录, 现在是 themes/ (清单也从 skin.json 改名 theme.json)",
        ));
    }
    let mut names: Vec<String> = std::fs::read_dir(root.join(THEME_DIR))
        .map(|entries| {
            entries
                .flatten()
                .filter(|entry| entry.path().is_dir())
                .filter_map(|entry| entry.file_name().to_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    for name in names {
        out.extend(check_theme(root, name.as_str()));
    }
    out
}

fn check_theme(root: &Path, name: &str) -> Vec<String> {
    let dir = root.join(THEME_DIR).join(name);
    let at = format!("{THEME_DIR}/{name}");
    let files = count_files(&dir);
    if files == 0 {
        return vec![format!("{at} (主题目录是空的)")];
    }
    let path = dir.join(THEME_MANIFEST);
    if !path.is_file() {
        return vec![format!("{at}/{THEME_MANIFEST} (没有清单: 这套主题只换素材, 改不了判定几何)")];
    }
    let Ok(body) = std::fs::read_to_string(&path) else {
        return vec![format!("{at}/{THEME_MANIFEST} (读不出来)")];
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(body.as_str()) else {
        return vec![format!("{at}/{THEME_MANIFEST} (清单不是合法 JSON)")];
    };
    // 纯 token 主题(清单里带 b50 段, 不引用任何素材文件)只有清单是合理的
    if files == 1 && value.get("b50").is_none() {
        return vec![format!("{at} (只有清单, 没有一张素材)")];
    }
    let mut out = Vec::new();
    for key in unknown_fields(&value, &MANIFEST_KEYS) {
        out.push(format!("{at}/{THEME_MANIFEST} (多写的字段 \"{key}\")"));
    }
    if let Some(pages) = value.get("pages").and_then(|item| item.as_array()) {
        for page in pages.iter().filter_map(|item| item.as_str()) {
            if ThemePage::parse(page).is_none() {
                out.push(format!("{at}/{THEME_MANIFEST} (pages 里的 \"{page}\" 不是认得的页名)"));
            }
        }
    }
    if let Some(fonts) = value.get("fonts").and_then(|item| item.as_object()) {
        for key in unknown_fields(&serde_json::Value::Object(fonts.clone()), &FONT_KEYS) {
            out.push(format!("{at}/{THEME_MANIFEST} (fonts 里多写的字段 \"{key}\")"));
        }
        for (key, decl) in fonts {
            let Some(decl) = decl.as_str().filter(|item| !item.trim().is_empty()) else {
                continue;
            };
            let rel = match decl.contains('/') {
                true => format!("{THEME_DIR}/{name}/{decl}"),
                false => format!("{THEME_DIR}/{name}/fonts/{decl}"),
            };
            if !root.join(rel.as_str()).is_file() {
                out.push(format!("{at}/{THEME_MANIFEST} (fonts.{key} 指向的 {rel} 不存在)"));
            }
        }
    }
    if let Some(score) = value.get("score") {
        let schema = crate::cards::pages::score::skin::score_schema();
        let mut unknown: Vec<String> = Vec::new();
        unknown_paths(score, &schema, "score", &mut unknown);
        for path in unknown {
            out.push(format!("{at}/{THEME_MANIFEST} ({path} 不是 score 认识的字段)"));
        }
        if let Err(error) =
            serde_json::from_value::<crate::cards::pages::score::skin::ScoreStyle>(score.clone())
        {
            out.push(format!("{at}/{THEME_MANIFEST} (score 段读不出来: {error})"));
        }
    }
    if let Some(b50) = value.get("b50") {
        let schema = crate::cards::pages::b50::skin::classic_schema();
        let mut unknown: Vec<String> = Vec::new();
        unknown_paths(b50, &schema, "b50", &mut unknown);
        for path in unknown {
            out.push(format!("{at}/{THEME_MANIFEST} ({path} 不是 b50 认识的字段)"));
        }
        if let Some(columns) = b50
            .get("grid")
            .and_then(|grid| grid.get("columns"))
            .and_then(|item| item.as_u64())
        {
            if columns == 0 {
                out.push(format!(
                    "{at}/{THEME_MANIFEST} (b50.grid.columns 不能是 0, 至少 1 列)"
                ));
            }
        }
        if let Err(error) = serde_json::from_value::<crate::cards::pages::b50::skin::B50Theme>(b50.clone()) {
            out.push(format!("{at}/{THEME_MANIFEST} (b50 段读不出来: {error})"));
        }
    }
    if let Some(palette) = value.get("palette").and_then(|item| item.as_object()) {
        for key in unknown_fields(&serde_json::Value::Object(palette.clone()), &PALETTE_KEYS) {
            out.push(format!("{at}/{THEME_MANIFEST} (palette 里多写的字段 \"{key}\")"));
        }
        for (key, value) in palette {
            if value.is_null() {
                continue;
            }
            let text = value.as_str().unwrap_or_default();
            if parse_color(text).is_none() {
                out.push(format!(
                    "{at}/{THEME_MANIFEST} (palette.{key} 的 \"{text}\" 不是 #RRGGBB 或 #RRGGBBAA)"
                ));
            }
        }
    }
    out
}

const MANIFEST_KEYS: [&str; 8] = [
    "label",
    "aliases",
    "pages",
    "order",
    "fonts",
    "score",
    "palette",
    "b50",
];

const FONT_KEYS: [&str; 2] = ["display", "text"];

const PALETTE_KEYS: [&str; 8] = [
    "panel",
    "panelAlt",
    "slot",
    "stripe",
    "text",
    "muted",
    "accent",
    "divider",
];

fn unknown_paths(value: &serde_json::Value, schema: &serde_json::Value, prefix: &str, out: &mut Vec<String>) {
    match (value, schema) {
        (serde_json::Value::Object(fields), serde_json::Value::Object(known)) => {
            for (key, item) in fields {
                let path = format!("{prefix}.{key}");
                match known.get(key) {
                    Some(slot) => unknown_paths(item, slot, path.as_str(), out),
                    None => out.push(path),
                }
            }
        }
        (serde_json::Value::Array(items), serde_json::Value::Array(slots)) => {
            if let Some(slot) = slots.first() {
                for (index, item) in items.iter().enumerate() {
                    unknown_paths(item, slot, format!("{prefix}[{index}]").as_str(), out);
                }
            }
        }
        _ => {}
    }
}

fn unknown_fields(value: &serde_json::Value, allowed: &[&str]) -> Vec<String> {
    let Some(map) = value.as_object() else {
        return Vec::new();
    };
    map.keys()
        .filter(|key| !allowed.iter().any(|item| item.eq_ignore_ascii_case(key)))
        .cloned()
        .collect()
}

fn count_files(dir: &Path) -> usize {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    entries
        .flatten()
        .map(|entry| match entry.path().is_dir() {
            true => count_files(entry.path().as_path()),
            false => 1,
        })
        .sum()
}
