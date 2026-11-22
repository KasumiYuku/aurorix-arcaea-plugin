use super::*;

pub(crate) fn load_theme(root: &Path, name: &str) -> Option<Theme> {
    let dir = root.join(THEME_DIR).join(name);
    let body = std::fs::read_to_string(dir.join(THEME_MANIFEST)).ok()?;
    let manifest: Manifest = serde_json::from_str(body.as_str()).ok()?;
    let mut pages: Vec<ThemePage> = manifest
        .pages
        .iter()
        .filter_map(|page| ThemePage::parse(page.as_str()))
        .collect();
    pages.dedup();
    let label = match manifest.label.trim().is_empty() {
        true => name.to_string(),
        false => manifest.label.trim().to_string(),
    };
    let covers_score = pages.is_empty() || pages.contains(&ThemePage::Score);
    let themed_backdrop = format!("{THEME_DIR}/{name}/background/score.png");
    let backdrop = match covers_score && dir.join("background/score.png").is_file() {
        true => themed_backdrop,
        false => String::from(OFFICIAL_BACKDROP),
    };
    let palette = manifest.palette.unwrap_or_default().resolve();
    let score = manifest.score.unwrap_or_else(ScoreStyle::official);
    let b50 = manifest.b50.unwrap_or_default();
    let fonts = manifest.fonts.unwrap_or_default();
    let font_display = register_theme_font(dir.as_path(), name, "display", fonts.display.as_str());
    let font_text = register_theme_font(dir.as_path(), name, "text", fonts.text.as_str());
    Some(Theme::new(ThemeInner {
        name: name.to_string(),
        label,
        aliases: manifest
            .aliases
            .iter()
            .map(|alias| alias.trim().to_string())
            .filter(|alias| !alias.is_empty())
            .collect(),
        pages,
        backdrop,
        backdrop_fallback: String::from(OFFICIAL_BACKDROP),
        panel: palette.panel,
        panel_alt: palette.panel_alt,
        slot: palette.slot,
        stripe: palette.stripe,
        text: palette.text,
        muted: palette.muted,
        accent: palette.accent,
        divider: palette.divider,
        score,
        font_display,
        font_text,
        b50,
        digest: digest_of(dir.as_path(), body.as_str()),
    }))
}

fn fnv(mut hash: u64, bytes: &[u8]) -> u64 {
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100_0000_01B3);
    }
    hash
}

fn digest_of(dir: &Path, manifest: &str) -> u64 {
    let mut hash = fnv(0xCBF2_9CE4_8422_2325, manifest.as_bytes());
    let mut files: Vec<(String, u64, u64)> = Vec::new();
    collect_files(dir, dir, &mut files);
    files.sort();
    for (rel, size, modified) in files {
        hash = fnv(hash, rel.as_bytes());
        hash = fnv(hash, &size.to_le_bytes());
        hash = fnv(hash, &modified.to_le_bytes());
    }
    hash
}

fn collect_files(root: &Path, dir: &Path, out: &mut Vec<(String, u64, u64)>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_files(root, path.as_path(), out);
            continue;
        }
        let Ok(meta) = path.metadata() else {
            continue;
        };
        let rel = path
            .strip_prefix(root)
            .unwrap_or(path.as_path())
            .to_string_lossy()
            .to_string();
        let modified = meta
            .modified()
            .ok()
            .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|span| span.as_secs())
            .unwrap_or(0);
        out.push((rel, meta.len(), modified));
    }
}

fn register_theme_font(dir: &Path, name: &str, role: &str, decl: &str) -> String {
    let decl = decl.trim();
    if decl.is_empty() {
        return String::new();
    }
    let path = match decl.contains('/') {
        true => dir.join(decl),
        false => dir.join("fonts").join(decl),
    };
    let Ok(bytes) = std::fs::read(path) else {
        return String::new();
    };
    let alias = format!("theme.{name}.{role}");
    match aurorix_render::register_font_family(alias.as_str(), bytes, None) {
        Ok(()) => alias,
        Err(_) => String::new(),
    }
}


#[derive(Debug, Default, serde::Deserialize)]
pub(crate) struct Manifest {
    #[serde(default)]
    label: String,
    #[serde(default)]
    aliases: Vec<String>,
    #[serde(default)]
    pages: Vec<String>,
    #[serde(default)]
    fonts: Option<ManifestFonts>,
    #[serde(default)]
    score: Option<ScoreStyle>,
    #[serde(default)]
    palette: Option<ManifestPalette>,
    #[serde(default)]
    pub(crate) b50: Option<B50Theme>,
}

#[derive(Debug, Default, serde::Deserialize)]
struct ManifestFonts {
    #[serde(default)]
    display: String,
    #[serde(default)]
    text: String,
}

#[derive(Debug, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct ManifestPalette {
    #[serde(default)]
    panel: Option<String>,
    #[serde(default)]
    panel_alt: Option<String>,
    #[serde(default)]
    slot: Option<String>,
    #[serde(default)]
    stripe: Option<String>,
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    muted: Option<String>,
    #[serde(default)]
    accent: Option<String>,
    #[serde(default)]
    divider: Option<String>,
}

impl ManifestPalette {
    fn resolve(self) -> Palette {
        let official = Palette::OFFICIAL;
        Palette {
            panel: parse_color(self.panel.as_deref().unwrap_or_default()).unwrap_or(official.panel),
            panel_alt: parse_color(self.panel_alt.as_deref().unwrap_or_default())
                .unwrap_or(official.panel_alt),
            slot: parse_color(self.slot.as_deref().unwrap_or_default()).unwrap_or(official.slot),
            stripe: parse_color(self.stripe.as_deref().unwrap_or_default())
                .unwrap_or(official.stripe),
            text: parse_color(self.text.as_deref().unwrap_or_default()).unwrap_or(official.text),
            muted: parse_color(self.muted.as_deref().unwrap_or_default()).unwrap_or(official.muted),
            accent: parse_color(self.accent.as_deref().unwrap_or_default())
                .unwrap_or(official.accent),
            divider: parse_color(self.divider.as_deref().unwrap_or_default())
                .unwrap_or(official.divider),
        }
    }
}
