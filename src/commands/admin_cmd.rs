use aurorix_plugin::{Outgoing, PluginError};

use crate::backend::{
    ArcBackendNext, ArcDataChange, ArcDataCounts, ArcDataSync, BackendError, UpstreamState,
};
use crate::commands::{hints, reply, usage, Ctx};
use crate::index::{RegionSync, SyncOutcome};
use crate::model::Region;

pub const ID_PREVIEW: usize = 8;

const DRY_WORDS: [&str; 4] = ["d", "-d", "dry", "试运行"];

pub fn dry_of(arg: &str) -> bool {
    arg.split(|value: char| value.is_whitespace() || value == ',')
        .map(str::to_lowercase)
        .any(|word| DRY_WORDS.contains(&word.as_str()))
}

pub enum Maint {
    Status,
    On,
    Off,
    Invalid,
}

pub fn switch_of(text: &str) -> Maint {
    match text.trim().to_lowercase().as_str() {
        "" | "status" => Maint::Status,
        "on" => Maint::On,
        "off" => Maint::Off,
        _ => Maint::Invalid,
    }
}

fn total_of(counts: &ArcDataCounts) -> i64 {
    counts.songs + counts.charts + counts.aliases
}

fn change_line(label: &str, change: &ArcDataChange) -> String {
    if change.ids.is_empty() {
        return String::new();
    }
    let shown: Vec<&str> = change
        .ids
        .iter()
        .take(ID_PREVIEW)
        .map(String::as_str)
        .collect();
    let total = change.total.max(change.ids.len() as i64);
    if total > shown.len() as i64 {
        format!("{label} {total} 条：{}…", shown.join("、"))
    } else {
        format!("{label} {} 条：{}", shown.len(), shown.join("、"))
    }
}

pub fn sync_summary(sync: &ArcDataSync, dry_run: bool) -> String {
    let prefix = if dry_run { "[试运行] " } else { "" };
    if !sync.changed {
        return format!("{prefix}曲库已是最新（歌曲·谱面·别名）");
    }
    let mut text = format!(
        "{prefix}曲库已更新：{}→{}（歌曲 {}→{} · 谱面 {}→{} · 别名 {}→{}）",
        total_of(&sync.before),
        total_of(&sync.after),
        sync.before.songs,
        sync.after.songs,
        sync.before.charts,
        sync.after.charts,
        sync.before.aliases,
        sync.after.aliases
    );
    for line in [
        change_line("新增", &sync.added),
        change_line("移除", &sync.removed),
    ] {
        if !line.is_empty() {
            text.push('\n');
            text.push_str(line.as_str());
        }
    }
    text
}

pub fn gate_text(state: &UpstreamState) -> String {
    format!(
        "上游当前：{}（原因：{}）",
        if state.closed { "已关闭" } else { "正常" },
        state.reason
    )
}

pub async fn updb(ctx: &Ctx<'_>, arg: &str) -> Result<Option<Outgoing>, PluginError> {
    run_sync(ctx, dry_of(arg)).await
}

pub async fn updb_dry(ctx: &Ctx<'_>) -> Result<Option<Outgoing>, PluginError> {
    run_sync(ctx, true).await
}

const SYNC_ACK: &str = "曲库同步已开始：正在拉取歌曲·谱面·别名（大约一分钟），结果一到就发在这里";
const SYNC_ACK_DRY: &str = "曲库同步已开始（试运行，不落库）：正在比对歌曲·谱面·别名（大约一分钟），结果一到就发在这里";
const SYNC_SLOT: &str = "arcaea:updb:ack";

pub fn sync_ack(dry_run: bool) -> &'static str {
    match dry_run {
        true => SYNC_ACK_DRY,
        false => SYNC_ACK,
    }
}

async fn finish(
    backend: &ArcBackendNext,
    result: Result<ArcDataSync, BackendError>,
    dry_run: bool,
) -> Outgoing {
    let sync = match result {
        Ok(sync) => sync,
        Err(error) => return reply::fail(error.user_message()),
    };
    let mut text = sync_summary(&sync, dry_run);
    if !dry_run {
        let results = crate::index::refresh_all(backend).await;
        let updated = results
            .iter()
            .any(|item| matches!(&item.outcome, Ok(SyncOutcome::Updated { .. })));
        if updated {
            crate::commands::guess_cmd::reload_jackets();
        }
        text.push('\n');
        text.push_str(&local_line(&results));
    }
    reply::plain(text)
}

pub fn local_line(results: &[RegionSync]) -> String {
    let mut parts: Vec<String> = Vec::with_capacity(results.len());
    for item in results {
        let label = region_label(item.region);
        parts.push(match &item.outcome {
            Ok(SyncOutcome::Updated { total }) => format!("{label} 已同步到最新 {total} 首"),
            Ok(SyncOutcome::Unchanged | SyncOutcome::Coalesced) => format!("{label} 未变化"),
            Err(error) => format!("{label} 同步失败（{error}）"),
        });
    }
    format!("本地曲库索引：{}", parts.join(" · "))
}

fn region_label(region: Region) -> &'static str {
    if region.is_cn() {
        "国服"
    } else {
        "国际服"
    }
}

async fn run_sync(ctx: &Ctx<'_>, dry_run: bool) -> Result<Option<Outgoing>, PluginError> {
    let Some(sender) = ctx.inv.opt_sender.clone() else {
        let backend = ctx.backend.clone();
        let result = backend.sync_catalog(dry_run).await;
        return Ok(Some(finish(&backend, result, dry_run).await));
    };
    let backend = ctx.backend.clone();
    let scope = hints::current_scope();
    tokio::spawn(async move {
        let result = backend.sync_catalog(dry_run).await;
        let out = hints::inherit(scope, async {
            finish(&backend, result, dry_run).await.supersede(SYNC_SLOT)
        })
        .await;
        let _ = sender.send(out).await;
    });
    Ok(Some(reply::notice(sync_ack(dry_run)).supersede(SYNC_SLOT)))
}

pub async fn maint(ctx: &Ctx<'_>, arg: &str) -> Result<Option<Outgoing>, PluginError> {
    let (closed, reason) = match switch_of(arg) {
        Maint::Status => {
            return match ctx.backend.upstream_state().await {
                Ok(state) => Ok(Some(reply::plain(gate_text(&state)))),
                Err(error) => Ok(Some(reply::fail(error.user_message()))),
            };
        }
        Maint::On => (true, "官方维护"),
        Maint::Off => (false, ""),
        Maint::Invalid => return Ok(Some(usage::say(ctx, "maint"))),
    };
    match ctx.backend.set_upstream(closed, reason).await {
        Ok(state) => Ok(Some(reply::plain(gate_text(&state)))),
        Err(error) => Ok(Some(reply::fail(error.user_message()))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_077() {
        assert!(matches!(switch_of("on"), Maint::On));
        assert!(matches!(switch_of("ON"), Maint::On));
        assert!(matches!(switch_of(" on "), Maint::On));
        assert!(matches!(switch_of("off"), Maint::Off));
        assert!(matches!(switch_of("OFF"), Maint::Off));
        assert!(matches!(switch_of(""), Maint::Status));
        assert!(matches!(switch_of("status"), Maint::Status));
        assert!(matches!(switch_of("开服"), Maint::Invalid));
        assert!(matches!(switch_of("关闭"), Maint::Invalid));
        assert!(matches!(switch_of("维护中"), Maint::Invalid));
    }

    #[test]
    fn case_078() {
        assert!(dry_of("d"));
        assert!(dry_of("-d"));
        assert!(dry_of(" Dry "));
        assert!(dry_of("d,now"));
        assert!(!dry_of(""));
        assert!(!dry_of("go"));
        assert_eq!(sync_ack(true), SYNC_ACK_DRY);
        assert_eq!(sync_ack(false), SYNC_ACK);
        assert!(sync_ack(true).contains("试运行"));
        assert!(sync_ack(false).contains("曲库同步已开始"));
    }

    #[test]
    fn case_079() {
        let mut sync = ArcDataSync::default();
        assert_eq!(sync_summary(&sync, false), "曲库已是最新（歌曲·谱面·别名）");
        assert_eq!(
            sync_summary(&sync, true),
            "[试运行] 曲库已是最新（歌曲·谱面·别名）"
        );
        sync.changed = true;
        sync.before = ArcDataCounts {
            songs: 10,
            charts: 20,
            aliases: 5,
        };
        sync.after = ArcDataCounts {
            songs: 12,
            charts: 22,
            aliases: 5,
        };
        sync.added = ArcDataChange {
            total: 4,
            ids: vec!["a".to_string(), "b".to_string()],
            note: String::new(),
        };
        let text = sync_summary(&sync, true);
        assert!(text.starts_with("[试运行] 曲库已更新：35→39"), "实际：{text}");
        assert!(text.contains("歌曲 10→12"), "实际：{text}");
        assert!(text.contains("新增 4 条：a、b…"), "实际：{text}");
    }

    #[test]
    fn case_080() {
        let open = UpstreamState::default();
        assert_eq!(gate_text(&open), "上游当前：正常（原因：）");
        let closed = UpstreamState {
            closed: true,
            reason: "维护".to_string(),
            ..UpstreamState::default()
        };
        assert_eq!(gate_text(&closed), "上游当前：已关闭（原因：维护）");
    }

    #[test]
    fn case_081() {
        let fetched = vec![
            RegionSync {
                region: Region::Intl,
                outcome: Ok(SyncOutcome::Updated { total: 572 }),
            },
            RegionSync {
                region: Region::Cn,
                outcome: Ok(SyncOutcome::Coalesced),
            },
        ];
        assert_eq!(
            local_line(&fetched),
            "本地曲库索引：国际服 已同步到最新 572 首 · 国服 未变化"
        );
        let mixed = vec![
            RegionSync {
                region: Region::Intl,
                outcome: Ok(SyncOutcome::Unchanged),
            },
            RegionSync {
                region: Region::Cn,
                outcome: Err(String::from("连接超时")),
            },
        ];
        assert_eq!(
            local_line(&mixed),
            "本地曲库索引：国际服 未变化 · 国服 同步失败（连接超时）"
        );
    }
}
