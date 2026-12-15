use std::collections::HashSet;

use arc_contract::filter::{EntityKind, ScoreFilter};
use aurorix_plugin::aurorix_matcher::{QuerySpec, SongCard, SongIndex, Tier};

const SEARCH_LIMIT: usize = 8;

const ALIAS_SCORE: f64 = 0.9;

const FUZZY_FLOOR: f64 = 0.6;

const FUZZY_MARGIN: f64 = 0.12;

const CANDIDATE_LIMIT: usize = 6;

const SEPARATORS: [&str; 12] = [
    "feat.", "feat", " ft. ", " vs. ", " vs ", " × ", " + ", " & ", " and ", " with ", " / ", "、",
];

#[derive(Debug, Clone, PartialEq)]
pub struct EntityHit {
    pub text: String,
    pub key: String,
    pub score: f64,
    pub tier: Tier,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SlotKind {
    Pack,
    Designer,
    Artist,
}

impl SlotKind {
    #[must_use]
    pub const fn prefix(self) -> &'static str {
        match self {
            SlotKind::Pack => "p:",
            SlotKind::Designer => "d:",
            SlotKind::Artist => "a:",
        }
    }

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            SlotKind::Pack => "曲包",
            SlotKind::Designer => "谱师",
            SlotKind::Artist => "曲师",
        }
    }

    #[must_use]
    pub const fn heading(self) -> &'static str {
        match self {
            SlotKind::Pack => "检索到多个曲包",
            SlotKind::Designer => "检索到多位谱师",
            SlotKind::Artist => "检索到多位曲师",
        }
    }

    #[must_use]
    pub const fn unit(self) -> &'static str {
        match self {
            SlotKind::Pack => "个",
            SlotKind::Designer | SlotKind::Artist => "位",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Slot {
    pub kind: SlotKind,
    pub text: String,
    pub key: String,
    pub exact: bool,
    pub score: f64,
    pub tier: Tier,
}

pub struct EntityIndex {
    matcher: SongIndex,
    entries: Vec<Vec<String>>,
    keys: Vec<String>,
}

impl EntityIndex {
    #[must_use]
    pub fn build(items: impl IntoIterator<Item = (String, String, Vec<String>)>) -> Self {
        let mut seen: HashSet<String> = HashSet::new();
        let mut out: Vec<(String, String, Vec<String>)> = Vec::new();
        for (display, key, extras) in items {
            let key = key.trim().to_owned();
            let display = display.trim().to_owned();
            if display.is_empty() || key.is_empty() || !seen.insert(key_of(&key)) {
                continue;
            }
            out.push((display, key, extras));
        }
        Self::assemble(out)
    }

    #[must_use]
    pub fn persons(credits: impl IntoIterator<Item = String>) -> Self {
        let mut seen: HashSet<String> = HashSet::new();
        let mut out: Vec<(String, String, Vec<String>)> = Vec::new();
        for credit in credits {
            for atom in person_atoms(&credit) {
                let key = key_of(&atom);
                if key.is_empty() || !seen.insert(key) {
                    continue;
                }
                out.push((atom.clone(), atom, Vec::new()));
            }
        }
        Self::assemble(out)
    }

    fn assemble(items: Vec<(String, String, Vec<String>)>) -> Self {
        let mut entries: Vec<Vec<String>> = Vec::with_capacity(items.len());
        let mut keys: Vec<String> = Vec::with_capacity(items.len());
        let mut cards: Vec<SongCard> = Vec::with_capacity(items.len());
        for (display, key, extras) in items {
            let mut variants: Vec<String> = vec![display.clone()];
            for text in std::iter::once(display.as_str()).chain(extras.iter().map(String::as_str)) {
                for atom in split_atoms(text) {
                    if !variants.iter().any(|known| key_of(known) == key_of(&atom)) {
                        variants.push(atom);
                    }
                }
            }
            cards.push(
                SongCard::new(entries.len().to_string(), display)
                    .with_aliases(variants.iter().skip(1).cloned()),
            );
            entries.push(variants);
            keys.push(key);
        }
        Self {
            matcher: SongIndex::new(cards),
            entries,
            keys,
        }
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    #[must_use]
    pub fn exact(&self, query: &str) -> Option<&str> {
        let needle = key_of(query);
        if needle.is_empty() {
            return None;
        }
        self.entries
            .iter()
            .find(|variants| variants.first().is_some_and(|text| key_of(text) == needle))
            .and_then(|variants| variants.first())
            .map(String::as_str)
    }

    #[must_use]
    pub fn alias_exact(&self, query: &str) -> Option<&str> {
        let needle = key_of(query);
        if needle.is_empty() {
            return None;
        }
        self.entries
            .iter()
            .find(|variants| variants.iter().skip(1).any(|text| key_of(text) == needle))
            .and_then(|variants| variants.first())
            .map(String::as_str)
    }

    #[must_use]
    pub fn candidates(&self, query: &str, kind: SlotKind, spec: &QuerySpec) -> Vec<Slot> {
        let mut out: Vec<Slot> = Vec::new();
        let needle = key_of(query);
        if !needle.is_empty() {
            for (index, variants) in self.entries.iter().enumerate() {
                let canonical = key_of(&variants[0]) == needle;
                let alias =
                    !canonical && variants.iter().skip(1).any(|text| key_of(text) == needle);
                if !canonical && !alias {
                    continue;
                }
                push_slot(
                    &mut out,
                    Slot {
                        kind,
                        text: variants[0].clone(),
                        key: self.keys[index].clone(),
                        exact: true,
                        score: match canonical {
                            true => 1.0,
                            false => ALIAS_SCORE,
                        },
                        tier: Tier::Key,
                    },
                );
            }
        }
        if !out.is_empty() {
            return out;
        }
        for hit in self.search(query, spec) {
            push_slot(
                &mut out,
                Slot {
                    kind,
                    text: hit.text,
                    key: hit.key,
                    exact: false,
                    score: hit.score,
                    tier: hit.tier,
                },
            );
        }
        out
    }

    #[must_use]
    pub fn search(&self, query: &str, spec: &QuerySpec) -> Vec<EntityHit> {
        let needle = query.trim();
        if needle.is_empty() {
            return Vec::new();
        }
        let mut hits: Vec<EntityHit> = self
            .matcher
            .search(needle, spec, SEARCH_LIMIT)
            .hits
            .iter()
            .filter_map(|hit| {
                let index: usize = hit.id.parse().ok()?;
                let variants = self.entries.get(index)?;
                Some(EntityHit {
                    text: variants.first()?.clone(),
                    key: self.keys.get(index)?.clone(),
                    score: f64::from(hit.score),
                    tier: hit.tier,
                })
            })
            .collect();
        hits.sort_by(|left, right| {
            right
                .tier
                .cmp(&left.tier)
                .then_with(|| right.score.total_cmp(&left.score))
                .then_with(|| left.text.cmp(&right.text))
        });
        hits
    }
}

fn push_slot(out: &mut Vec<Slot>, slot: Slot) {
    if let Some(known) = out
        .iter_mut()
        .find(|known| known.kind == slot.kind && known.key == slot.key)
    {
        if slot.score > known.score {
            known.score = slot.score;
            known.exact = slot.exact;
            known.tier = slot.tier;
            known.text = slot.text;
        }
        return;
    }
    if out.len() < CANDIDATE_LIMIT {
        out.push(slot);
    }
}

#[must_use]
pub fn key_of(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<&str>>()
        .join(" ")
        .to_lowercase()
}

#[must_use]
pub fn split_atoms(raw: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut rest = raw.trim().to_owned();
    if !rest.is_empty() {
        out.push(rest.clone());
    }
    while let Some(open) = rest.find('(') {
        let Some(close) = rest.get(open..).and_then(|tail| tail.find(')')) else {
            break;
        };
        let inner = rest
            .get(open + 1..open + close)
            .unwrap_or_default()
            .to_owned();
        for atom in split_once(&inner) {
            push_atom(&mut out, &atom);
        }
        rest = format!(
            "{} {}",
            rest.get(..open).unwrap_or_default(),
            rest.get(open + close + 1..).unwrap_or_default()
        );
        rest = rest.trim().to_owned();
        for atom in split_once(&rest) {
            push_atom(&mut out, &atom);
        }
    }
    for atom in split_once(&rest) {
        push_atom(&mut out, &atom);
    }
    out
}

#[must_use]
pub fn person_atoms(credit: &str) -> Vec<String> {
    let parts = split_atoms(credit);
    match parts.len() {
        0 => Vec::new(),
        1 => comma_atoms(&parts[0]),
        _ => parts.into_iter().skip(1).collect(),
    }
}

fn comma_atoms(text: &str) -> Vec<String> {
    if text.contains(['(', ')', '[', ']', '{', '}']) {
        return vec![text.to_owned()];
    }
    let mut out: Vec<String> = Vec::new();
    for part in text.split([',', '，']) {
        push_atom(&mut out, part);
    }
    out
}

fn split_once(text: &str) -> Vec<String> {
    let mut parts: Vec<String> = vec![text.to_owned()];
    for separator in SEPARATORS {
        let mut next: Vec<String> = Vec::with_capacity(parts.len());
        for part in parts {
            let folded = part.to_ascii_lowercase();
            let mut cursor = 0_usize;
            while let Some(offset) = folded.get(cursor..).and_then(|tail| tail.find(separator)) {
                let start = cursor + offset;
                next.push(part.get(cursor..start).unwrap_or_default().to_owned());
                cursor = start + separator.len();
            }
            next.push(part.get(cursor..).unwrap_or_default().to_owned());
        }
        parts = next;
    }
    parts
        .into_iter()
        .map(|part| part.trim().to_owned())
        .filter(|part| !part.is_empty())
        .collect()
}

fn push_atom(out: &mut Vec<String>, atom: &str) {
    let atom = clean_atom(atom);
    if atom.is_empty() || is_noise(atom) {
        return;
    }
    if out.iter().any(|known| key_of(known) == key_of(atom)) {
        return;
    }
    out.push(atom.to_owned());
}

fn clean_atom(atom: &str) -> &str {
    atom.trim().trim_matches(|ch: char| {
        ch.is_whitespace()
            || matches!(ch, '"' | '\'' | '“' | '”' | '‘' | '’' | '「' | '」' | '『' | '』')
            || matches!(ch, '⇓' | '⇑' | '↓' | '↑')
            || matches!(ch, '.' | ',' | '。' | '、')
    })
}

fn is_noise(atom: &str) -> bool {
    let total = atom.chars().count();
    let meaningful = atom.chars().filter(|ch| ch.is_alphanumeric()).count();
    meaningful < 2 || meaningful * 2 < total || !atom.chars().any(char::is_alphabetic)
}

#[derive(Debug, Clone, PartialEq)]
pub enum Arbitration {
    Bound(Slot),
    Ambiguous(Vec<Slot>),
    NotFound,
}

#[must_use]
pub fn arbitrate(
    query: &str,
    spec: &QuerySpec,
    indexes: &[(&EntityIndex, SlotKind)],
) -> Arbitration {
    let needle = query.trim();
    if needle.is_empty() {
        return Arbitration::NotFound;
    }
    let mut found: Vec<Slot> = Vec::new();
    for (index, kind) in indexes {
        for slot in index.candidates(needle, *kind, spec) {
            if slot.score >= FUZZY_FLOOR {
                push_slot(&mut found, slot);
            }
        }
    }
    found.sort_by(|left, right| {
        right
            .exact
            .cmp(&left.exact)
            .then_with(|| right.tier.cmp(&left.tier))
            .then_with(|| right.score.total_cmp(&left.score))
            .then_with(|| left.text.chars().count().cmp(&right.text.chars().count()))
            .then_with(|| left.kind.cmp(&right.kind))
    });
    let Some(best) = found.first().cloned() else {
        return Arbitration::NotFound;
    };
    let rivals: Vec<Slot> = match best.exact {
        true => found.into_iter().filter(|slot| slot.exact).collect(),
        false => found
            .into_iter()
            .filter(|slot| slot.score >= best.score - FUZZY_MARGIN)
            .collect(),
    };
    match rivals.len() > 1 {
        true => Arbitration::Ambiguous(rivals),
        false => Arbitration::Bound(best),
    }
}

#[must_use]
pub const fn slot_kind_of(kind: EntityKind) -> Option<SlotKind> {
    match kind {
        EntityKind::Pack => Some(SlotKind::Pack),
        EntityKind::Designer => Some(SlotKind::Designer),
        EntityKind::Artist => Some(SlotKind::Artist),
        EntityKind::Title => None,
    }
}

#[must_use]
pub const fn entity_kind_of(kind: SlotKind) -> EntityKind {
    match kind {
        SlotKind::Pack => EntityKind::Pack,
        SlotKind::Designer => EntityKind::Designer,
        SlotKind::Artist => EntityKind::Artist,
    }
}

#[must_use]
pub fn family_of(slots: &[Slot]) -> Option<SlotKind> {
    let first = slots.first()?;
    slots
        .iter()
        .all(|slot| slot.kind == first.kind)
        .then_some(first.kind)
}

#[derive(Debug, Clone, PartialEq)]
pub enum Binding {
    Keep(Option<ScoreFilter>),
    Ask {
        filter: ScoreFilter,
        slots: Vec<Slot>,
        text: String,
    },
}

#[must_use]
pub fn bind_filter(
    filter: Option<ScoreFilter>,
    spec: &QuerySpec,
    indexes: [(&EntityIndex, SlotKind); 3],
) -> Binding {
    let Some(mut filter) = filter else {
        return Binding::Keep(None);
    };
    let entities = filter.entities();
    if entities.is_empty() {
        let text = filter.text();
        if text.trim().is_empty() {
            return Binding::Keep(Some(filter));
        }
        let bare: Vec<(&EntityIndex, SlotKind)> = indexes
            .iter()
            .copied()
            .filter(|(_, kind)| *kind == SlotKind::Pack)
            .collect();
        let raw = filter.raw().trim().to_owned();
        let whole = match key_of(&raw) == key_of(&text) {
            true => None,
            false => match arbitrate(raw.as_str(), spec, bare.as_slice()) {
                Arbitration::Bound(slot) if slot.exact => Some(slot),
                _ => None,
            },
        };
        if let Some(slot) = whole {
            return Binding::Keep(Some(bind(
                &ScoreFilter::text_only(raw.as_str()),
                &slot,
            )));
        }
        return match arbitrate(text.as_str(), spec, bare.as_slice()) {
            Arbitration::NotFound => Binding::Keep(Some(filter)),
            Arbitration::Bound(slot) => Binding::Keep(Some(bind(&filter, &slot))),
            Arbitration::Ambiguous(slots) => Binding::Ask {
                filter,
                slots,
                text,
            },
        };
    }
    for entity in entities {
        let Some(slot_kind) = slot_kind_of(entity.kind) else {
            continue;
        };
        let Some(index) = index_of(&indexes, slot_kind) else {
            continue;
        };
        let Some(resolved) = resolve_atoms(index, slot_kind, entity.text.as_str(), spec) else {
            continue;
        };
        let keys: Vec<&str> = resolved.keys.iter().map(String::as_str).collect();
        filter = filter.bind_entity(entity.kind, &keys, &[resolved.label.as_str()]);
    }
    Binding::Keep(Some(filter))
}

fn index_of<'a>(
    indexes: &[(&'a EntityIndex, SlotKind)],
    kind: SlotKind,
) -> Option<&'a EntityIndex> {
    indexes
        .iter()
        .find(|(_, known)| *known == kind)
        .map(|(index, _)| *index)
}

struct Resolved {
    keys: Vec<String>,
    label: String,
}

fn resolve_atoms(
    index: &EntityIndex,
    kind: SlotKind,
    text: &str,
    spec: &QuerySpec,
) -> Option<Resolved> {
    let atoms = match kind {
        SlotKind::Pack => vec![text.to_owned()],
        SlotKind::Designer | SlotKind::Artist => person_atoms(text),
    };
    let mut keys: Vec<String> = Vec::with_capacity(atoms.len());
    let mut labels: Vec<String> = Vec::with_capacity(atoms.len());
    for atom in &atoms {
        match index.candidates(atom, kind, spec).as_slice() {
            [only] => {
                keys.push(only.key.clone());
                labels.push(only.text.clone());
            }
            _ => return None,
        }
    }
    let label = match labels.len() {
        1 => labels.remove(0),
        _ => text.trim().to_owned(),
    };
    Some(Resolved { keys, label })
}

fn bind(filter: &ScoreFilter, slot: &Slot) -> ScoreFilter {
    filter.bind_entity(
        entity_kind_of(slot.kind),
        &[slot.key.as_str()],
        &[slot.text.as_str()],
    )
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::{
        arbitrate, bind_filter, key_of, person_atoms, split_atoms, Arbitration, Binding,
        EntityIndex, QuerySpec, SlotKind,
    };
    use arc_contract::filter::{Entity, EntityKind, ScoreFilter};
    use aurorix_plugin::aurorix_matcher::LevelSpec;

    #[test]
    fn symbolic_solo_names_stay_whole() {
        for raw in [
            "k//urorak",
            "chaos//engine",
            "raycast /connected/",
            "[絶,滅)",
            "×NITRO×",
            "t+pazolite",
            "KARA+_~1.TMP",
        ] {
            assert_eq!(person_atoms(raw), [raw.to_owned()], "{raw} 不能被拆碎");
        }
    }

    #[test]
    fn partners_are_extracted_without_trailing_spaces() {
        let atoms = person_atoms("Ponchi♪ feat.はぁち");
        assert!(atoms.iter().any(|atom| atom == "Ponchi♪"));
        assert!(atoms.iter().any(|atom| atom == "はぁち"));
        let atoms = person_atoms("Astronomer (Toaster + 東星)");
        assert!(atoms.iter().any(|atom| atom == "Toaster"));
        assert!(atoms.iter().any(|atom| atom == "東星"));
        assert!(atoms.iter().any(|atom| atom == "Astronomer"));
        assert!(
            !atoms.iter().any(|atom| atom == "Astronomer (Toaster + 東星)"),
            "合作整串不是人物实体"
        );
    }

    #[test]
    fn combined_forms_split_on_both_sides() {
        let atoms = person_atoms("void (Mournfinale) × 水野健治");
        assert!(atoms.iter().any(|atom| atom == "水野健治"));
        assert!(atoms.iter().any(|atom| atom == "Mournfinale"));
        let atoms = person_atoms("Powerless & siqlo feat. Tia");
        for expected in ["Powerless", "siqlo", "Tia"] {
            assert!(atoms.iter().any(|atom| atom == expected), "{expected}");
        }
    }

    #[test]
    fn a_bare_comma_list_is_a_collaboration() {
        let atoms = person_atoms("t+pazolite,ななひら,Cranky,Pico*");
        for expected in ["t+pazolite", "ななひら", "Cranky", "Pico*"] {
            assert!(atoms.iter().any(|atom| atom == expected), "{expected}");
        }
        assert_eq!(
            person_atoms("[絶,滅)"),
            [String::from("[絶,滅)")],
            "括号里的逗号是名字的一部分"
        );
    }

    #[test]
    fn kaomoji_partners_are_dropped() {
        let atoms = split_atoms("(?°a,?°A) feat. Toaster");
        assert!(atoms.iter().any(|atom| atom == "Toaster"), "合作原子要保留");
        assert!(
            !atoms.iter().any(|atom| atom == "(?°a,?°A)"),
            "颜文字噪音不进索引"
        );
    }

    #[test]
    fn one_person_is_one_entity_however_many_credits_mention_it() {
        let artists = EntityIndex::persons([
            String::from("USAO"),
            String::from("REDALiCE vs USAO"),
            String::from("USAO & DJ Genki feat. ルーン"),
        ]);
        assert_eq!(artists.len(), 4, "USAO/REDALiCE/DJ Genki/ルーン 各一份");
        assert_eq!(artists.exact("usao"), Some("USAO"));
        let slots = artists.candidates("usao", SlotKind::Artist, &spec());
        assert_eq!(slots.len(), 1, "精确命中必须唯一：{slots:?}");
        assert_eq!(slots[0].key, "USAO");
        assert_eq!(slots[0].text, "USAO");
    }

    #[test]
    fn exact_and_alias_hits_win_over_fuzzy() {
        let index = EntityIndex::build([
            (
                String::from("Black Fate"),
                String::from("vs"),
                vec![String::from("黑命")],
            ),
            (
                String::from("Toaster"),
                String::from("toaster"),
                Vec::new(),
            ),
        ]);
        assert_eq!(index.exact("black fate"), Some("Black Fate"));
        assert_eq!(index.alias_exact("黑命"), Some("Black Fate"));
        assert_eq!(index.exact("Black Fat"), None);
        assert_eq!(index.len(), 2);
        assert_eq!(key_of("  Black   Fate "), "black fate");
        let slots = index.candidates("黑命", SlotKind::Pack, &spec());
        assert_eq!(slots.len(), 1);
        assert_eq!(slots[0].key, "vs", "曲包只按主键绑定");
        assert_eq!(slots[0].text, "Black Fate", "抬头保留展示名");
    }

    #[test]
    fn names_shared_by_several_packs_stay_separate_entities() {
        let packs = EntityIndex::build([
            (
                String::from("Collaboration Chapter 2"),
                String::from("chunithm_append_2"),
                Vec::new(),
            ),
            (
                String::from("Collaboration Chapter 2"),
                String::from("ongeki_append_2"),
                Vec::new(),
            ),
        ]);
        assert_eq!(packs.len(), 2, "同名曲包不能被去重吞掉");
        let slots = packs.candidates("Collaboration Chapter 2", SlotKind::Pack, &spec());
        assert_eq!(slots.len(), 2, "同名曲包按主键各算一个实体：{slots:?}");
        assert_eq!(slots[0].key, "chunithm_append_2");
        assert_eq!(slots[1].key, "ongeki_append_2");
        assert!(slots.iter().all(|slot| slot.exact && slot.text == "Collaboration Chapter 2"));
        let bound = packs.candidates("chunithm_append_2", SlotKind::Pack, &spec());
        assert!(bound.iter().all(|slot| slot.key == "chunithm_append_2"), "展示名不参与主键比对");
    }

    fn spec() -> QuerySpec {
        QuerySpec::new(
            crate::model::difficulty_spec().clone(),
            LevelSpec::new(1, 12),
        )
    }

    fn packs(items: &[(&str, &str, &[&str])]) -> EntityIndex {
        EntityIndex::build(items.iter().map(|(name, key, aliases)| {
            (
                (*name).to_owned(),
                (*key).to_owned(),
                aliases.iter().map(|alias| (*alias).to_owned()).collect(),
            )
        }))
    }

    #[test]
    fn an_exact_name_beats_a_fuzzy_one() {
        let packs = packs(&[("Black Fate", "vs", &["黑命"])]);
        let designers = EntityIndex::persons([String::from("Toaster")]);
        let artists = EntityIndex::persons([String::from("t+pazolite")]);
        let found = arbitrate(
            "Black Fate",
            &spec(),
            &[
                (&packs, SlotKind::Pack),
                (&designers, SlotKind::Designer),
                (&artists, SlotKind::Artist),
            ],
        );
        match found {
            Arbitration::Bound(slot) => {
                assert_eq!(slot.kind, SlotKind::Pack);
                assert_eq!(slot.text, "Black Fate");
                assert_eq!(slot.key, "vs");
                assert!(slot.exact);
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn a_partner_atom_binds_to_the_person_not_the_credit() {
        let empty = EntityIndex::persons(Vec::new());
        let designers = EntityIndex::persons([String::from("Astronomer (Toaster + 東星)")]);
        let found = arbitrate(
            "東星",
            &spec(),
            &[
                (&empty, SlotKind::Pack),
                (&designers, SlotKind::Designer),
                (&empty, SlotKind::Artist),
            ],
        );
        match found {
            Arbitration::Bound(slot) => {
                assert_eq!(slot.kind, SlotKind::Designer);
                assert_eq!(slot.text, "東星");
                assert_eq!(slot.key, "東星");
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn two_kinds_at_the_same_confidence_ask_for_a_pick() {
        let empty = EntityIndex::persons(Vec::new());
        let designers = EntityIndex::persons([String::from("Toaster")]);
        let artists = EntityIndex::persons([String::from("Toaster")]);
        let found = arbitrate(
            "Toaster",
            &spec(),
            &[
                (&empty, SlotKind::Pack),
                (&designers, SlotKind::Designer),
                (&artists, SlotKind::Artist),
            ],
        );
        match found {
            Arbitration::Ambiguous(slots) => {
                assert_eq!(slots.len(), 2);
                let kinds: Vec<SlotKind> = slots.iter().map(|slot| slot.kind).collect();
                assert!(kinds.contains(&SlotKind::Designer));
                assert!(kinds.contains(&SlotKind::Artist));
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn nothing_close_enough_means_no_entity() {
        let packs = packs(&[("Black Fate", "vs", &[])]);
        let empty = EntityIndex::persons(Vec::new());
        let found = arbitrate(
            "qqqzzz",
            &spec(),
            &[
                (&packs, SlotKind::Pack),
                (&empty, SlotKind::Designer),
                (&empty, SlotKind::Artist),
            ],
        );
        assert_eq!(found, Arbitration::NotFound);
    }

    #[test]
    fn a_bare_pack_alias_binds_but_a_bare_person_name_never_does() {
        let packs = packs(&[("Rotaeno", "rotaeno", &["方向盘"])]);
        let designers = EntityIndex::persons([String::from("Toaster")]);
        let artists = EntityIndex::persons([String::from("t+pazolite")]);
        let indexes = [
            (&packs, SlotKind::Pack),
            (&designers, SlotKind::Designer),
            (&artists, SlotKind::Artist),
        ];
        let bound = match bind_filter(parse("方向盘 ftr etr"), &spec(), indexes) {
            Binding::Keep(Some(filter)) => filter,
            other => panic!("裸曲包别名必须直接绑定：{other:?}"),
        };
        assert_eq!(
            bound.entities(),
            vec![Entity {
                kind: EntityKind::Pack,
                text: String::from("rotaeno"),
            }],
            "裸词只允许升格成曲包：{}",
            bound.describe()
        );
        assert_eq!(
            bound.difficulties().len(),
            2,
            "ftr/etr 难度条件必须保留：{}",
            bound.describe()
        );
        for bare in ["Toaster", "t+pazolite"] {
            match bind_filter(parse(bare), &spec(), indexes) {
                Binding::Keep(Some(filter)) => {
                    assert!(
                        filter.entities().is_empty(),
                        "{bare} 绝不许被隐式升格成谱师/曲师"
                    );
                    assert_eq!(filter.text(), bare);
                }
                other => panic!("{bare} 绝不许弹实体选择：{other:?}"),
            }
        }
    }

    fn parse(raw: &str) -> Option<ScoreFilter> {
        ScoreFilter::parse(raw).expect("过滤表达式要能解析")
    }
}
