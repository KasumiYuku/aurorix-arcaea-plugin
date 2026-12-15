use std::collections::HashMap;
use std::str::FromStr;

use arc_contract::filter::{ParseContext, ScoreFilter};
use aurorix_arcaea_plugin::domain::ChartProbe;
use aurorix_arcaea_plugin::entity_index::{bind_filter, Binding, EntityIndex, SlotKind};
use aurorix_arcaea_plugin::index::entity_spec;
use aurorix_arcaea_plugin::model::Difficulty;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};
use sqlx::Row;

const ARC_DATA: &str =
    "/home/afkeru/Afkeru/Projects/arcaea-plugin-resources/data/arcdata/arcdata.db";

const CONTEXTS: [ParseContext; 4] = [
    ParseContext::Table,
    ParseContext::List,
    ParseContext::Ahv,
    ParseContext::Chap,
];

struct Pack {
    id: String,
    name: String,
    name_zh: String,
    aliases: Vec<String>,
}

impl Pack {
    fn texts(&self) -> Vec<&str> {
        let mut out: Vec<&str> = Vec::with_capacity(3 + self.aliases.len());
        for text in [self.id.as_str(), self.name.as_str(), self.name_zh.as_str()] {
            let text = text.trim();
            if !text.is_empty() {
                out.push(text);
            }
        }
        out.extend(self.aliases.iter().map(String::as_str));
        out
    }

    fn display(&self) -> &str {
        match self.name.trim().is_empty() {
            true => self.name_zh.trim(),
            false => self.name.trim(),
        }
    }
}

struct Fixture {
    packs: Vec<Pack>,
    charts: Vec<ChartProbe>,
    pack_index: EntityIndex,
    designer_index: EntityIndex,
    artist_index: EntityIndex,
}

impl Fixture {
    fn indexes(&self) -> [(&EntityIndex, SlotKind); 3] {
        [
            (&self.pack_index, SlotKind::Pack),
            (&self.designer_index, SlotKind::Designer),
            (&self.artist_index, SlotKind::Artist),
        ]
    }

    fn bind(&self, query: &str, context: ParseContext) -> Binding {
        let filter = ScoreFilter::parse_in(query, context)
            .unwrap_or_else(|error| panic!("{query} 解析失败：{error}"))
            .unwrap_or_else(|| panic!("{query} 解析为空"));
        bind_filter(Some(filter), &entity_spec(), self.indexes())
    }

    fn hits<'a>(&'a self, filter: &ScoreFilter) -> Vec<&'a ChartProbe> {
        self.charts
            .iter()
            .filter(|chart| filter.matches_chart(*chart))
            .collect()
    }

    fn bound(&self, query: &str, context: ParseContext) -> ScoreFilter {
        match self.bind(query, context) {
            Binding::Keep(Some(filter)) => filter,
            other => panic!("{query} 应直接绑定到唯一实体，实际 {other:?}"),
        }
    }

    fn pack_of(&self, query: &str) -> String {
        let filter = self.bound(query, ParseContext::Table);
        let hits = self.hits(&filter);
        assert!(!hits.is_empty(), "{query} 必须筛出真实谱面");
        let first = hits[0].set.clone();
        assert!(
            hits.iter().all(|chart| chart.set == first),
            "{query} 越界筛到了别的曲包"
        );
        first
    }
}

async fn pool() -> SqlitePool {
    let options = SqliteConnectOptions::from_str(format!("sqlite://{ARC_DATA}").as_str())
        .expect("真实 arcdata.db 路径必须可解析")
        .read_only(true);
    SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .expect("真实 arcdata.db 必须可读")
}

async fn linked_pack_alias_rows() -> i64 {
    let pool = pool().await;
    sqlx::query_scalar("SELECT COUNT(*) FROM package_aliases a JOIN packages p ON p.id = a.package_id")
        .fetch_one(&pool)
        .await
        .expect("package_aliases 计数")
}

async fn fixture() -> Fixture {
    let pool = pool().await;
    let mut pack_aliases: HashMap<String, Vec<String>> = HashMap::new();
    for row in sqlx::query("SELECT alias, package_id FROM package_aliases")
        .fetch_all(&pool)
        .await
        .expect("package_aliases")
    {
        let alias: String = row.get("alias");
        let package_id: String = row.get("package_id");
        pack_aliases.entry(package_id).or_default().push(alias);
    }
    let mut packs: Vec<Pack> = sqlx::query("SELECT id, name, name_zh FROM packages ORDER BY id")
        .fetch_all(&pool)
        .await
        .expect("packages")
        .into_iter()
        .map(|row| {
            let id: String = row.get("id");
            Pack {
                aliases: pack_aliases.remove(&id).unwrap_or_default(),
                name: row.get("name"),
                name_zh: row.get("name_zh"),
                id,
            }
        })
        .collect();
    packs.sort_by(|left, right| left.id.cmp(&right.id));

    let mut song_aliases: HashMap<String, Vec<String>> = HashMap::new();
    for row in sqlx::query("SELECT song_id, alias FROM aliases")
        .fetch_all(&pool)
        .await
        .expect("aliases")
    {
        let song_id: String = row.get("song_id");
        song_aliases
            .entry(song_id)
            .or_default()
            .push(row.get("alias"));
    }

    let by_id: HashMap<&str, &Pack> = packs.iter().map(|pack| (pack.id.as_str(), pack)).collect();
    let mut charts: Vec<ChartProbe> = Vec::new();
    let mut designers: Vec<String> = Vec::new();
    let mut artists: Vec<String> = Vec::new();
    for row in sqlx::query(
        "SELECT song_id, title, artist, set_name, rating_class, rating, constant, note, \
         chart_designer, deleted FROM charts",
    )
    .fetch_all(&pool)
    .await
    .expect("charts")
    {
        let rating_class: i64 = row.get("rating_class");
        let Some(difficulty) = Difficulty::from_upstream(rating_class) else {
            continue;
        };
        let song_id: String = row.get("song_id");
        let artist: String = row.get("artist");
        let designer: String = row.get("chart_designer");
        let set_name: String = row.get("set_name");
        let level: String = row.get("rating");
        let constant: Option<f64> = row.get("constant");
        let note: Option<i64> = row.get("note");
        let deleted: i64 = row.get("deleted");
        push_credit(&mut designers, &designer);
        push_credit(&mut artists, &artist);
        let aliases = song_aliases.get(&song_id).cloned().unwrap_or_default();
        let pack = by_id.get(set_name.as_str()).copied();
        let probe = ChartProbe::new(row.get::<String, _>("title"), difficulty, constant.unwrap_or(0.0))
            .with_level(level)
            .with_note(note.unwrap_or(0))
            .with_designer(designer)
            .with_artist(artist)
            .with_aliases(&aliases)
            .with_deleted(deleted != 0);
        charts.push(match pack {
            Some(pack) => probe.with_pack(&pack.id, &pack.name, &pack.name_zh, &pack.aliases),
            None => probe,
        });
    }

    let pack_entries: Vec<(String, String, Vec<String>)> = packs
        .iter()
        .map(|pack| {
            let canonical = match pack.name.trim().is_empty() {
                true => pack.name_zh.trim().to_owned(),
                false => pack.name.trim().to_owned(),
            };
            let mut extras: Vec<String> = vec![pack.name_zh.clone(), pack.id.clone()];
            extras.extend(pack.aliases.iter().cloned());
            (canonical, pack.id.clone(), extras)
        })
        .collect();
    Fixture {
        pack_index: EntityIndex::build(pack_entries),
        designer_index: EntityIndex::persons(designers),
        artist_index: EntityIndex::persons(artists),
        packs,
        charts,
    }
}

fn push_credit(into: &mut Vec<String>, text: &str) {
    let text = text.trim();
    if !text.is_empty() && !into.iter().any(|known| known == text) {
        into.push(text.to_owned());
    }
}

#[tokio::test]
async fn every_real_pack_and_alias_filters_its_own_charts() {
    let fixture = fixture().await;
    assert_eq!(fixture.packs.len(), 65, "真实曲包数量");
    assert!(fixture.charts.len() >= 1899, "真实谱面数量");
    let alias_total: usize = fixture.packs.iter().map(|pack| pack.aliases.len()).sum();
    assert_eq!(
        alias_total as i64,
        linked_pack_alias_rows().await,
        "真实包别名数量必须与库里挂得上曲包的别名行数一致"
    );

    let mut checked = 0_usize;
    let mut asked = 0_usize;
    for pack in &fixture.packs {
        for text in pack.texts() {
            for context in CONTEXTS {
                let numeric_tail = text
                    .split_whitespace()
                    .last()
                    .is_some_and(|word| word.parse::<f64>().is_ok());
                let binding = fixture.bind(text, context);
                let filter = match binding {
                    Binding::Keep(Some(filter)) => filter,
                    Binding::Ask { slots, .. } => {
                        assert!(
                            slots.iter().all(|slot| match slot.kind {
                                SlotKind::Pack =>
                                    fixture.packs.iter().any(|known| known.id == slot.key),
                                SlotKind::Designer => fixture.designer_index.exact(&slot.key).is_some(),
                                SlotKind::Artist => fixture.artist_index.exact(&slot.key).is_some(),
                            }),
                            "{text} 的候选混入了虚构实体：{slots:?}"
                        );
                        if !numeric_tail {
                            assert!(
                                slots.iter().any(|slot| {
                                    slot.kind == SlotKind::Pack
                                        && fixture.packs.iter().any(|known| {
                                            known.id == slot.key && known.display() == pack.display()
                                        })
                                }),
                                "{text} 的候选里没有同名曲包家族：{slots:?}"
                            );
                        }
                        asked += 1;
                        fixture.bound(format!("p:{}", pack.id).as_str(), context)
                    }
                    other => panic!("{text} 绑定失败：{other:?}"),
                };
                let hits = fixture.hits(&filter);
                assert!(!hits.is_empty(), "{text} 必须筛出真实谱面");
                assert!(
                    hits.iter().all(|chart| chart.set == pack.id),
                    "{text} 只能筛出 {} 的谱面，实际混入了 {:?}",
                    pack.id,
                    hits.iter()
                        .map(|chart| chart.set.as_str())
                        .find(|set| *set != pack.id)
                );
                checked += 1;
            }
        }
    }
    assert!(checked >= 400, "覆盖了 {checked} 条真实曲包输入");
    println!("真实曲包 × 别名 × 四指令全部命中，共 {checked} 条，其中 {asked} 条走候选消歧");
}

#[tokio::test]
async fn partial_and_fuzzy_inputs_land_on_the_right_entity() {
    let fixture = fixture().await;
    for (query, pack) in [
        ("方向", "rotaeno"),
        ("rota", "rotaeno"),
        ("Rotaeno", "rotaeno"),
        ("方向盘", "rotaeno"),
        ("black fat", "vs"),
        ("Black Fate", "vs"),
        ("黑命包", "vs"),
        ("延展4", "extend_4"),
        ("世界延展4", "extend_4"),
        ("we2", "extend_2"),
        ("粥", "arknights"),
        ("免费包", "base"),
        ("黑白包", "core"),
        ("神圣祥子", "konzetsu"),
    ] {
        assert_eq!(fixture.pack_of(query), pack, "{query} 认错了曲包");
    }

    let family = fixture.bound("p:延展档案", ParseContext::Table);
    let sets: std::collections::HashSet<&str> = fixture
        .hits(&family)
        .iter()
        .map(|chart| chart.set.as_str())
        .collect();
    assert!(
        sets.contains("extend") && sets.len() >= 3,
        "显式曲包子串必须覆盖整个家族：{sets:?}"
    );

    for (query, designer) in [("Toaster", "Toaster"), ("東星", "東星")] {
        let filter = fixture.bound(query, ParseContext::Table);
        assert_eq!(
            filter.designer().as_deref(),
            Some(designer),
            "{query} 应绑定谱师原子"
        );
        let hits = fixture.hits(&filter);
        assert!(!hits.is_empty(), "{query} 必须筛出谱面");
        assert!(
            hits.iter()
                .all(|chart| chart.designer.to_lowercase().contains(&designer.to_lowercase())),
            "{query} 筛出了无关谱师"
        );
    }
    let Binding::Ask { slots, .. } = fixture.bind("toas", ParseContext::Table) else {
        panic!("toas 是前缀，真实数据里有多位 Toast* 谱师，必须给候选");
    };
    assert_eq!(slots[0].key, "Toaster", "最接近的短名必须排第一");
    assert!(
        slots
            .iter()
            .all(|slot| slot.kind == SlotKind::Designer
                && slot.key.to_lowercase().starts_with("toa")),
        "toas 的候选必须全是 Toast* 谱师，不能是散乱子序列噪点：{slots:?}"
    );
    let astronomer = fixture.bound("東星", ParseContext::Table);
    assert!(
        fixture
            .hits(&astronomer)
            .iter()
            .any(|chart| chart.designer.contains("Astronomer (Toaster + 東星)")),
        "合作曲的拆分原子必须命中整串谱师"
    );

    for (query, artist) in [("pazolite", "t+pazolite"), ("はぁち", "はぁち")] {
        let filter = fixture.bound(query, ParseContext::Table);
        let hits = fixture.hits(&filter);
        assert!(!hits.is_empty(), "{query} 必须筛出谱面");
        assert!(
            hits.iter().all(|chart| chart
                .artist
                .to_lowercase()
                .contains(&artist.to_lowercase())),
            "{query} 筛出了无关曲师"
        );
    }
}

#[tokio::test]
async fn a_shared_prefix_offers_the_whole_pack_family() {
    let fixture = fixture().await;
    let Binding::Ask {
        filter,
        slots,
        text,
    } = fixture.bind("延展", ParseContext::Table)
    else {
        panic!("延展 必须给出候选而不是硬绑一个曲包");
    };
    assert_eq!(text, "延展");
    assert!(slots.len() >= 2, "延展 至少要给出两个曲包候选");
    assert!(
        slots.iter().all(|slot| slot.kind == SlotKind::Pack),
        "候选必须全是曲包"
    );
    let ids: Vec<&str> = slots.iter().map(|slot| slot.text.as_str()).collect();
    assert!(ids.contains(&"Extend Archive 1"), "{ids:?}");
    assert!(ids.contains(&"World Extend 4"), "{ids:?}");
    assert!(filter.levels().is_empty(), "候选不能吞掉其它条件");
}

#[tokio::test]
async fn the_candidate_commands_keep_the_other_conditions() {
    let fixture = fixture().await;
    let Binding::Ask { filter, slots, .. } = fixture.bind("延展 10", ParseContext::Table) else {
        panic!("延展 10 必须给出候选");
    };
    assert!(!filter.levels().is_empty(), "等级条件必须留在过滤器里");
    assert!(!slots.is_empty());
    let kept = fixture.bound("extend 10 p:extend_4", ParseContext::Table);
    let hits = fixture.hits(&kept);
    assert!(!hits.is_empty(), "显式曲包加等级必须筛出谱面");
    assert!(hits.iter().all(|chart| chart.set == "extend_4"));
    assert!(hits.iter().all(|chart| chart.level.starts_with('1')));
}

#[test]
fn a_glued_subcommand_keeps_its_cjk_argument() {
    for (raw, sub, arg) in [
        ("chap方向盘", "chap", "方向盘"),
        ("table方向盘", "table", "方向盘"),
        ("list方向盘", "list", "方向盘"),
        ("ahv方向盘", "ahv", "方向盘"),
        ("tableRotaeno", "table", "Rotaeno"),
    ] {
        assert_eq!(
            aurorix_arcaea_plugin::commands::normalize::route(aurorix_arcaea_plugin::Region::Intl, raw),
            Some((sub, arg.to_owned())),
            "{raw} 必须拆成 {sub} + {arg}"
        );
    }
}

#[tokio::test]
async fn one_artist_is_one_entity_and_never_a_scattered_match() {
    let fixture = fixture().await;
    for query in ["usao", "USAO", "曲师usao", "曲师 usao"] {
        let filter = fixture.bound(query, ParseContext::Table);
        assert_eq!(
            filter.artist().as_deref(),
            Some("USAO"),
            "{query} 必须唯一绑定到曲师 USAO"
        );
        let hits = fixture.hits(&filter);
        assert!(!hits.is_empty(), "{query} 必须筛出谱面");
        let artists: std::collections::HashSet<&str> =
            hits.iter().map(|chart| chart.artist.as_str()).collect();
        assert!(
            artists.contains("USAO"),
            "{query} 必须包含 USAO 单人曲：{artists:?}"
        );
        assert!(
            artists.iter().any(|artist| artist.contains("REDALiCE vs USAO")),
            "{query} 必须包含 REDALiCE vs USAO 合作曲：{artists:?}"
        );
        assert!(
            artists.iter().any(|artist| artist.contains("光吉猛修")),
            "{query} 必须包含 USAO feat. 光吉猛修：{artists:?}"
        );
        assert!(
            !artists.iter().any(|artist| artist.contains("Tsubusare")
                || artist.contains("cubesato")),
            "{query} 混入了散乱子序列噪点：{artists:?}"
        );
    }
}

#[tokio::test]
async fn an_explicit_collab_credit_intersects_both_people() {
    let fixture = fixture().await;
    for query in ["曲师REDALiCE vs USAO", "曲师 REDALiCE vs USAO"] {
        let filter = fixture.bound(query, ParseContext::Table);
        let hits = fixture.hits(&filter);
        assert!(!hits.is_empty(), "{query} 必须筛出合作谱面");
        assert!(
            hits.iter().all(|chart| chart.artist.contains("REDALiCE")
                && chart.artist.contains("USAO")),
            "{query} 必须落在两人交集上"
        );
        assert!(
            hits.iter().any(|chart| chart.artist.contains("REDALiCE vs USAO")),
            "{query} 必须含 REDALiCE vs USAO"
        );
        assert!(
            !hits.iter().any(|chart| chart.artist.trim() == "USAO"),
            "{query} 不能退化成单人曲"
        );
    }
}

#[test]
fn the_pick_card_names_the_entity_family_it_found() {
    assert_eq!(SlotKind::Pack.heading(), "检索到多个曲包");
    assert_eq!(SlotKind::Artist.heading(), "检索到多位曲师");
    assert_eq!(SlotKind::Designer.heading(), "检索到多位谱师");
    assert_eq!(SlotKind::Pack.unit(), "个");
    assert_eq!(SlotKind::Artist.unit(), "位");
    assert_eq!(SlotKind::Designer.unit(), "位");
}

fn rss_kib() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .unwrap_or_default()
        .lines()
        .find_map(|line| line.strip_prefix("VmRSS:"))
        .and_then(|rest| rest.split_whitespace().next())
        .and_then(|value| value.parse().ok())
        .unwrap_or(0)
}

#[tokio::test]
async fn the_person_index_holds_one_entity_per_person() {
    let before = rss_kib();
    let fixture = fixture().await;
    let resident = rss_kib().saturating_sub(before);
    println!(
        "真实快照：曲包实体 {} / 谱师实体 {} / 曲师实体 {}；1899 张谱面 + 三索引常驻增量 {} KiB",
        fixture.pack_index.len(),
        fixture.designer_index.len(),
        fixture.artist_index.len(),
        resident
    );
    assert_eq!(fixture.pack_index.len(), 65, "65 个真实曲包各一个实体");
    assert!(
        fixture.artist_index.len() < 900,
        "曲师实体必须是人物原子：{}",
        fixture.artist_index.len()
    );
    assert!(
        fixture.designer_index.len() < 700,
        "谱师实体必须是人物原子：{}",
        fixture.designer_index.len()
    );
    let usao = fixture.artist_index.candidates("USAO", SlotKind::Artist, &entity_spec());
    assert_eq!(usao.len(), 1, "全库只有一个 USAO 实体：{usao:?}");
}

#[tokio::test]
async fn mixed_case_and_typos_still_land_on_the_right_person() {
    let fixture = fixture().await;
    for (query, expected, kind) in [
        ("UsAo", "USAO", SlotKind::Artist),
        ("T+Pazolite", "t+pazolite", SlotKind::Artist),
        ("ToAsTeR", "Toaster", SlotKind::Designer),
        ("pazolte", "t+pazolite", SlotKind::Artist),
        ("tosterr", "Toaster", SlotKind::Designer),
    ] {
        match fixture.bind(query, ParseContext::Table) {
            Binding::Keep(Some(filter)) => {
                let bound = match kind {
                    SlotKind::Artist => filter.artist(),
                    SlotKind::Designer => filter.designer(),
                    SlotKind::Pack => filter.pack(),
                }
                .unwrap_or_default();
                assert!(
                    bound.eq_ignore_ascii_case(expected),
                    "{query} 应绑定 {expected}，实际绑定 {bound}"
                );
                assert!(!fixture.hits(&filter).is_empty(), "{query} 必须筛出谱面");
            }
            Binding::Ask { slots, .. } => {
                assert!(
                    slots.iter().take(3).any(|slot| slot.kind == kind
                        && slot.key.eq_ignore_ascii_case(expected)),
                    "{query} 的候选前三必须出现 {expected}：{slots:?}"
                );
            }
            Binding::Keep(None) => panic!("{query} 必须绑定 {expected} 或至少给出候选"),
        }
    }
}
