use std::collections::BTreeMap;

use std::sync::Arc;
use std::time::Instant;

use aurorix_core::RoleRequired;
use aurorix_plugin::{Outgoing, PluginError};
use chrono::Utc;

use crate::backend::{
    PlayerExt, PlayerIdentityExt, PlayerRankExt, ScoreRecordExt, StatsQueryExt, B50Payload,
    PlayerBoard, PlayerRank, StatsQuery, UpdateReport, B50,
};
use crate::cards::b50::{LibraryBand, STAT_DECIMALS};
use crate::commands::bridge;
use crate::commands::{
    ago, best_notes, bound_account, buttons, cooldown_left, duration_secs, five, freshness, hints,
    pending_outgoing, prefs_of, reply, repo_of, root_of, Ctx,
};
use crate::domain::{self, BandCounts, BoardInput, BoardKind, OverBand};
use crate::repo::SnapshotRecord;

const POLL_BUDGET: std::time::Duration = std::time::Duration::from_secs(360);
const POLL_STEP: std::time::Duration = std::time::Duration::from_secs(2);
const POLL_WAIT: u32 = 15;

const X50_LABEL: &str = "F + L ≤ 2";

fn x50_rule() -> String {
    format!("{X50_LABEL}（Far 与 Lost 直接相加）")
}

pub fn describe(kind: BoardKind) -> String {
    match kind {
        BoardKind::Pm50 => String::from("PM 50：已 Pure Memory —— 0 Far 0 Lost（理论值也在里面）"),
        BoardKind::Fr50 => String::from("全连 50（FR）：0 Lost，已 PM 的也在里面"),
        BoardKind::X50 => format!("差一点 50：只有一点点没接住 —— {}", x50_rule()),
        BoardKind::Nm50 => String::from("近 PM 50：还没 PM 里离 PM 最近的 50 条（差一点的也在里面）"),
        BoardKind::Mx50 => String::from("理论值 50：10'000'000（全大 P）"),
        BoardKind::ZeroLoss => String::from("零失分 50：后端算出的失分 LOSS SCORE 为 0（全大 P）"),
        BoardKind::Ol50 => String::from("越级 50：每一局和你在这档定数上的常态比，按越级量排序"),
    }
}

fn empty_text(kind: BoardKind) -> String {
    match kind {
        BoardKind::Fr50 => {
            String::from("还没有全连的成绩：打一首 0 Lost 的歌, 它就会出现在这里（PM 的也算全连）")
        }
        BoardKind::X50 => format!("没有差一点的成绩：{}的那几局会出现在这里", x50_rule()),
        BoardKind::Nm50 => String::from("本地成绩已经全是 PM 了，没有「近 PM」可看"),
        BoardKind::Mx50 => String::from("还没有理论值：打到 10'000'000（全大 P）的谱面会出现在这里"),
        BoardKind::ZeroLoss => String::from("还没有零失分的成绩：失分 0 的谱面才会出现在这里"),
        BoardKind::Ol50 => {
            String::from("还没有成绩，可以先查询一下 Best50 或者等待后台自动按照定数从高到低补扫")
        }
        BoardKind::Pm50 => String::from("还没有 PM 的成绩：请先查询B50或等待后台按定数自动补扫"),
    }
}

fn board_stat(kind: BoardKind, board: &PlayerBoard) -> (String, String) {
    match kind {
        BoardKind::Ol50 if board.has_curve => (
            String::from("能力线"),
            format!("{:.*}", STAT_DECIMALS, board.anchor.unwrap_or(0.0)),
        ),
        BoardKind::Ol50 => (
            String::from("平均压力"),
            format!("{:.0}", board.mean_pressure),
        ),
        BoardKind::Pm50 => (String::from("PM 谱面数量"), board.matched.to_string()),
        BoardKind::Fr50 => (String::from("FR 谱面数量"), board.matched.to_string()),
        BoardKind::X50 => (String::from(X50_LABEL), board.matched.to_string()),
        BoardKind::Nm50 => (String::from("NM 谱面数量"), board.matched.to_string()),
        BoardKind::Mx50 => (String::from("MX 谱面数量"), board.matched.to_string()),
        BoardKind::ZeroLoss => (String::from("0LS 谱面数量"), board.matched.to_string()),
    }
}

async fn library_stat(ctx: &Ctx<'_>, uid: Option<i64>) -> Option<Vec<LibraryBand>> {
    let uid = uid?;
    let query = StatsQuery::new("0", "all").with_diff(
        ["2", "3", "4"]
            .iter()
            .map(|code| String::from(*code))
            .collect(),
    );
    let data = ctx.backend.stats(ctx.region, uid, query).await.ok()?;
    let mut bands: Vec<LibraryBand> = data
        .bands
        .into_iter()
        .filter(|band| band.total > 0 && !band.diff_label.is_empty())
        .map(|band| LibraryBand {
            label: band.diff_label,
            played: band.played,
            total: band.total,
        })
        .collect();
    bands.sort_by(|left, right| left.label.cmp(&right.label));
    (!bands.is_empty()).then_some(bands)
}

fn band_counts_of(counts: &BTreeMap<String, i64>) -> BandCounts {
    let mut out = BandCounts::default();
    for (key, value) in counts {
        let Some(band) = OverBand::parse(key) else {
            continue;
        };
        for _ in 0..(*value).max(0) {
            out.add(band);
        }
    }
    out
}

pub async fn b50(ctx: &Ctx<'_>, arg: &str) -> Result<Option<Outgoing>, PluginError> {
    if wants_last(ctx, arg) {
        return b50_last(ctx).await;
    }
    if !ctx.inv.args.switch("f") {
        return fetch(ctx, false).await;
    }
    match admin_only(ctx) {
        Some(reply) => Ok(Some(reply)),
        None => fetch(ctx, true).await,
    }
}

fn wants_last(ctx: &Ctx<'_>, arg: &str) -> bool {
    !ctx.region.is_cn()
        && (ctx.inv.args.switch("last") || arg.trim().eq_ignore_ascii_case("last"))
}

fn admin_only(ctx: &Ctx<'_>) -> Option<Outgoing> {
    match RoleRequired::Admin.can_use(ctx.inv.role) {
        true => None,
        false => Some(reply::notice("这条指令需要管理员权限")),
    }
}

async fn fetch(ctx: &Ctx<'_>, refresh: bool) -> Result<Option<Outgoing>, PluginError> {
    let repo = match repo_of(ctx).await {
        Ok(repo) => repo,
        Err(outgoing) => return Ok(Some(*outgoing)),
    };
    let account = match bound_account(ctx, &repo).await {
        Ok(account) => account,
        Err(outgoing) => return Ok(Some(*outgoing)),
    };
    let Some(uid) = account.uid() else {
        return Ok(Some(reply::unbound(ctx.region)));
    };
    match ctx.backend.b50(ctx.region, uid, refresh).await {
        Ok(mut b50) => {
            if b50.meta.awaiting_task() {
                let Some(sender) = ctx.inv.opt_sender.clone() else {
                    return Ok(Some(pending_outgoing(&b50.meta)));
                };
                let scope = hints::current_scope();
                let inv = ctx.inv.clone();
                let backend = ctx.backend.clone();
                let region = ctx.region;
                let repo = Arc::new(repo);
                let task_id = b50.meta.task_id.clone();
                tokio::spawn(async move {
                    let repo = Arc::clone(&repo);
                    let ctx = Ctx::new(&inv, region, &backend);
                    let out = hints::inherit(scope, finish_b50(ctx, repo, account, task_id)).await;
                    let _ = sender.send(out).await;
                });
                return Ok(Some(pending_outgoing(&b50.meta)));
            }
            if b50.identity.global_rank.is_none() {
                b50.identity.global_rank = world_rank(ctx, Some(uid)).await;
            }
            remember(ctx, &repo, &account, &b50).await;
            let prefs = prefs_of(ctx, &repo).await;
            let freshness = freshness(&b50.meta);
            let bot_rank = server_rank(ctx, uid).await;
            let library = library_stat(ctx, Some(uid)).await;
            Ok(Some(b50_outgoing(
                ctx,
                &b50,
                &freshness,
                &prefs,
                None,
                &B50Extras {
                    friend_code: &account.friend_code,
                    bot_rank: bot_rank.as_ref(),
                    library,
                },
            )))
        }
        Err(error) => Ok(Some(reply::fail(error.user_message()))),
    }
}

async fn finish_b50(
    ctx: Ctx<'_>,
    repo: Arc<crate::repo::ArcaeaRepo>,
    account: crate::model::Account,
    task_id: String,
) -> Outgoing {
    let deadline = Instant::now() + POLL_BUDGET;
    while Instant::now() < deadline {
        tokio::time::sleep(POLL_STEP).await;
        match ctx
            .backend
            .b50_task(ctx.region, &task_id, Some(POLL_WAIT))
            .await
        {
            Ok(b50) if b50.meta.awaiting_task() => continue,
            Ok(b50) => {
                remember(&ctx, &repo, &account, &b50).await;
                let prefs = prefs_of(&ctx, &repo).await;
                let freshness = freshness(&b50.meta);
                let bot_rank = match account.uid() {
                    Some(uid) => server_rank(&ctx, uid).await,
                    None => None,
                };
                let library = library_stat(&ctx, account.uid()).await;
                return b50_outgoing(
                    &ctx,
                    &b50,
                    &freshness,
                    &prefs,
                    None,
                    &B50Extras {
                        friend_code: &account.friend_code,
                        bot_rank: bot_rank.as_ref(),
                        library,
                    },
                );
            }
            Err(error) => return reply::fail(error.user_message()),
        }
    }
    reply::fail("后端仍在扫描，请稍后重试")
}

async fn remember(
    ctx: &Ctx<'_>,
    repo: &crate::repo::ArcaeaRepo,
    account: &crate::model::Account,
    b50: &B50,
) {
    let Ok(mut payload) = serde_json::to_value(b50.payload()) else {
        return;
    };
    let Ok(meta) = serde_json::to_value(&b50.meta) else {
        return;
    };
    if let Some(map) = payload.as_object_mut() {
        map.insert(String::from("meta"), meta);
    }
    let snapshot = SnapshotRecord {
        region: ctx.region,
        user_id: ctx.inv.user.clone(),
        payload,
        arcaea_uid: account.uid(),
        friend_code: account.friend_code.clone(),
        captured_at: Utc::now(),
    };
    let _ = repo.save_snapshot(&snapshot).await;
}

pub async fn b50_last(ctx: &Ctx<'_>) -> Result<Option<Outgoing>, PluginError> {
    let repo = match repo_of(ctx).await {
        Ok(repo) => repo,
        Err(outgoing) => return Ok(Some(*outgoing)),
    };
    if let Err(outgoing) = bound_account(ctx, &repo).await {
        return Ok(Some(*outgoing));
    }
    let snapshot = match repo.load_snapshot(ctx.region, &ctx.inv.user).await {
        Ok(snapshot) => snapshot,
        Err(error) => return Ok(Some(reply::fail(error.to_string()))),
    };
    let Some(snapshot) = snapshot else {
        return Ok(Some(reply::notice(format!(
            "还没有可重放的 Best 50，先发一次 {} b50 查一份，之后就能用 {} b50 last 看回来",
            root_of(ctx),
            root_of(ctx)
        ))));
    };
    let mut value = snapshot.payload.clone();
    let meta = value
        .get_mut("meta")
        .map(serde_json::Value::take)
        .and_then(|raw| serde_json::from_value::<crate::backend::QueryMeta>(raw).ok())
        .unwrap_or_else(|| crate::backend::QueryMeta {
            cached: true,
            cached_at: Some(snapshot.captured_at),
            ..crate::backend::QueryMeta::default()
        });
    let Ok(payload) = serde_json::from_value::<B50Payload>(value) else {
        return Ok(Some(reply::notice(format!(
            "上一次的 Best 50 快照读不出来，先发一次 {} b50 重查一份",
            root_of(ctx)
        ))));
    };
    let b50 = B50::from_payload(payload, meta);
    let freshness = format!("上一次查询 · {}", ago(snapshot.captured_at));
    let prefs = prefs_of(ctx, &repo).await;
    let bot_rank = match snapshot.arcaea_uid {
        Some(uid) => server_rank(ctx, uid).await,
        None => None,
    };
    let library = library_stat(ctx, snapshot.arcaea_uid).await;
    Ok(Some(b50_outgoing(
        ctx,
        &b50,
        &freshness,
        &prefs,
        None,
        &B50Extras {
            friend_code: &snapshot.friend_code,
            bot_rank: bot_rank.as_ref(),
            library,
        },
    )))
}

pub async fn update(ctx: &Ctx<'_>, _arg: &str) -> Result<Option<Outgoing>, PluginError> {
    if !ctx.inv.args.switch("f") {
        return fetch_update(ctx, false).await;
    }
    match admin_only(ctx) {
        Some(reply) => Ok(Some(reply)),
        None => fetch_update(ctx, true).await,
    }
}

async fn fetch_update(ctx: &Ctx<'_>, refresh: bool) -> Result<Option<Outgoing>, PluginError> {
    let repo = match repo_of(ctx).await {
        Ok(repo) => repo,
        Err(outgoing) => return Ok(Some(*outgoing)),
    };
    let account = match bound_account(ctx, &repo).await {
        Ok(account) => account,
        Err(outgoing) => return Ok(Some(*outgoing)),
    };
    let Some(uid) = account.uid() else {
        return Ok(Some(reply::unbound(ctx.region)));
    };
    let started = Instant::now();
    match ctx.backend.update(ctx.region, uid, refresh).await {
        Ok(report) => {
            if report.meta.awaiting_task() {
                let Some(sender) = ctx.inv.opt_sender.clone() else {
                    return Ok(Some(pending_outgoing(&report.meta)));
                };
                let scope = hints::current_scope();
                let inv = ctx.inv.clone();
                let backend = ctx.backend.clone();
                let region = ctx.region;
                let name = account.name.clone();
                let task_id = report.meta.task_id.clone();
                tokio::spawn(async move {
                    let ctx = Ctx::new(&inv, region, &backend);
                    let out = hints::inherit(scope, finish_update(ctx, name, task_id, started)).await;
                    let _ = sender.send(out).await;
                });
                return Ok(Some(pending_outgoing(&report.meta)));
            }
            Ok(Some(update_outgoing(&report, &account.name, started)))
        }
        Err(error) => Ok(Some(reply::fail(error.user_message()))),
    }
}

async fn finish_update(
    ctx: Ctx<'_>,
    name: String,
    task_id: String,
    started: Instant,
) -> Outgoing {
    let deadline = Instant::now() + POLL_BUDGET;
    while Instant::now() < deadline {
        tokio::time::sleep(POLL_STEP).await;
        match ctx
            .backend
            .update_task(ctx.region, &task_id, Some(POLL_WAIT))
            .await
        {
            Ok(report) if report.meta.awaiting_task() => continue,
            Ok(report) => return update_outgoing(&report, &name, started),
            Err(error) => return reply::fail(error.user_message()),
        }
    }
    reply::fail("后端仍在更新成绩，请稍后重试")
}

fn update_outgoing(report: &UpdateReport, fallback: &str, started: Instant) -> Outgoing {
    let summary = &report.summary;
    let name = match summary.name.trim().is_empty() {
        true => fallback,
        false => summary.name.trim(),
    };
    let mut args = reply::args();
    reply::put(&mut args, "elapsed", duration_secs(started.elapsed().as_secs() as i64));
    reply::put(&mut args, "name", name);
    reply::put(&mut args, "ptt", ptt_text(summary));
    reply::put(&mut args, "status", status_text(report));
    reply::put(&mut args, "delta", update_delta(summary));
    reply::text("update", &args)
}

fn ptt_text(summary: &crate::backend::UpdateSummary) -> String {
    match (summary.ptt_hidden, summary.rating > 0.0) {
        (true, _) => String::from("-"),
        (false, true) => format!("{:.3}", summary.rating),
        (false, false) => format!("{:.3}", summary.ptt_after),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UpdateStatus {
    Cooldown { left: i64, total: i64 },
    Quiet { total: i64 },
    NoChange { total: i64 },
    Updated {
        updated: i64,
        added: i64,
        refreshed: i64,
        total: i64,
    },
}

fn update_status(report: &UpdateReport) -> UpdateStatus {
    let summary = &report.summary;
    let total = summary.total_scores;
    if report.meta.reason.eq_ignore_ascii_case("cooldown") {
        return UpdateStatus::Cooldown {
            left: report.meta.cooldown_seconds.max(0),
            total,
        };
    }
    if report.meta.reason.eq_ignore_ascii_case("no_new_play") {
        return UpdateStatus::Quiet { total };
    }
    if summary.updated == 0 {
        return UpdateStatus::NoChange { total };
    }
    UpdateStatus::Updated {
        updated: summary.updated,
        added: summary.added,
        refreshed: summary.refreshed,
        total,
    }
}

fn status_text(report: &UpdateReport) -> String {
    match update_status(report) {
        UpdateStatus::Cooldown { .. } => format!(
            "更新冷却中（剩余 {}）· 库内共 **{}** 条",
            cooldown_left(&report.meta),
            report.summary.total_scores
        ),
        UpdateStatus::Quiet { .. } => String::from("自上次更新以来没有新游玩 · 返回缓存"),
        UpdateStatus::NoChange { total } => {
            format!("本次没有新的成绩变化 · 库内共 **{total}** 条")
        }
        UpdateStatus::Updated {
            updated,
            added,
            refreshed,
            total,
        } => format!("本次更新 **{updated}** 条（新增 **{added}** / 提分 **{refreshed}**）· 库内共 **{total}** 条"),
    }
}

fn update_delta(summary: &crate::backend::UpdateSummary) -> String {
    if summary.ptt_after == summary.ptt_before {
        return String::new();
    }
    format!(
        "\n> `{}` → `{}` (**{:+.5}**)",
        five(summary.ptt_before),
        five(summary.ptt_after),
        summary.ptt_after - summary.ptt_before
    )
}

pub async fn rank50(ctx: &Ctx<'_>, kind: BoardKind) -> Result<Option<Outgoing>, PluginError> {
    let repo = match repo_of(ctx).await {
        Ok(repo) => repo,
        Err(outgoing) => return Ok(Some(*outgoing)),
    };
    let account = match bound_account(ctx, &repo).await {
        Ok(account) => account,
        Err(outgoing) => return Ok(Some(*outgoing)),
    };
    let Some(uid) = account.uid() else {
        return Ok(Some(reply::unbound(ctx.region)));
    };
    let board = match ctx
        .backend
        .boards(ctx.region, uid, kind.as_str(), Some(50))
        .await
    {
        Ok(board) => board,
        Err(error) => return Ok(Some(reply::fail(error.user_message()))),
    };
    if board.rows.is_empty() {
        return Ok(Some(reply::notice(empty_text(kind))));
    }
    let records = board
        .rows
        .iter()
        .map(bridge::board_record_of)
        .collect::<Vec<_>>();
    let mut source = BoardInput::new(records).with_curve(board.has_curve);
    if let Some(anchor) = board.anchor {
        source = source.with_anchor(anchor);
    }
    if let Some(upper) = board.anchor_upper {
        source = source.with_upper(upper);
    }
    source = source
        .with_counts(
            band_counts_of(&board.band_counts),
            board.over_count.max(0) as usize,
        )
        .with_pressure(board.mean_pressure)
        .with_averages(
            Some(board.avg_best10),
            Some(board.avg_best50),
            board.best_count.max(0) as usize,
        )
        .with_mean_gap(board.mean_gap);
    let picked = domain::select_board(&source, kind, domain::BOARD_TOP);
    let shown = picked.rows.len();
    if shown == 0 {
        return Ok(Some(reply::notice(empty_text(kind))));
    }
    let prefs = prefs_of(ctx, &repo).await;
    let identity = board.identity.named(account.name.as_str());
    let stat = board_stat(kind, &board);
    let averages = (
        picked.avg_best10,
        picked.avg_best50,
        picked.best_count.unwrap_or(0),
    );
    let bot_rank = server_rank(ctx, uid).await;
    let library = library_stat(ctx, Some(uid)).await;
    let mut input = bridge::identity_input(
        ctx.region,
        ctx.region.is_cn(),
        &identity,
        &prefs,
        Some(kind),
    )
    .with_best(picked.rows)
    .with_board_stat(stat.0, stat.1)
    .with_averages(averages.0, averages.1, averages.2)
    .with_anchor_upper(board.anchor_upper.unwrap_or(0.0))
    .with_over_count(board.over_count.max(0) as usize);
    if let Some(bands) = library {
        input = input.with_library(bands);
    }
    if let Some(rank) = bot_rank {
        input = input.with_bot_rank(rank.rank, rank.total);
    }
    let mut args = reply::args();
    if kind == BoardKind::Ol50 {
        let label = if board.calibrated {
            "谱面体感定数(全服校准，非官标)"
        } else {
            "谱面官方定数"
        };
        reply::note(
            &mut args,
            format!("能力线为全量成绩估算稳拿EX的定数；越级量={label}−能力线"),
        );
        reply::note(
            &mut args,
            "越级上 EX+ 记「攻克」，上 EX 记达标，未上 EX 按跨度与掉分记「小越/大越/打不动」；在能力线附近但失误记「翻车」",
        );
    }
    Ok(Some(reply::board(
        reply::card(
            reply::text("query/query.list.caption", &args),
            crate::cards::b50::card(input),
        ),
        buttons::rank_board(ctx.region).or_else(|| buttons::rank_board_fallback(ctx.region)),
    )))
}

struct B50Extras<'a> {
    friend_code: &'a str,
    bot_rank: Option<&'a PlayerRank>,
    library: Option<Vec<LibraryBand>>,
}

fn b50_outgoing(
    ctx: &Ctx<'_>,
    b50: &B50,
    freshness: &str,
    prefs: &crate::model::Prefs,
    board: Option<BoardKind>,
    extras: &B50Extras<'_>,
) -> Outgoing {
    let input = bridge::b50_input(
        ctx.region,
        ctx.region.is_cn(),
        b50,
        prefs,
        board,
        extras.friend_code,
        extras.bot_rank,
    );
    let input = match extras.library.clone() {
        Some(bands) => input.with_library(bands),
        None => input,
    };
    let mut args = reply::args();
    reply::put(&mut args, "name", b50.identity.name.clone());
    let ptt = match (b50.identity.ptt(), b50.identity.hidden()) {
        (Some(ptt), _) => format!("{:.*}", STAT_DECIMALS, ptt),
        (None, true) => String::from("-"),
        (None, false) => String::from("--"),
    };
    reply::put(&mut args, "ptt", ptt);
    reply::put(
        &mut args,
        "best50",
        format!("{:.*}", STAT_DECIMALS, b50.best50),
    );
    reply::put(
        &mut args,
        "best10",
        format!("{:.*}", STAT_DECIMALS, b50.best10),
    );
    reply::put(
        &mut args,
        "max_ptt",
        format!("{:.*}", STAT_DECIMALS, b50.max_ptt),
    );
    reply::put(&mut args, "count", b50.count.to_string());
    reply::put(&mut args, "freshness", freshness);
    for (index, record) in b50.records.iter().enumerate() {
        let judge = match record.judged() {
            true => format!("{}(-{})", record.perfect, record.normal_perfect),
            false => String::from("—"),
        };
        reply::row(
            &mut args,
            "records",
            &[
                ("index", (index + 1).to_string()),
                ("title", record.title.clone()),
                ("grade", bridge::grade_of(record).as_str().to_string()),
                (
                    "difficulty",
                    bridge::difficulty_of(record).as_str().to_string(),
                ),
                ("constant", format!("{:.1}", record.constant)),
                ("score", record.score.to_string()),
                ("rating", format!("{:.4}", record.rating)),
                ("judge", judge),
            ],
        );
    }
    for note in best_notes(&b50.meta, ctx.region) {
        reply::note(&mut args, note);
    }
    let full = reply::fill("score/score.b50", &args);
    reply::board(
        reply::card_or(
            reply::text("score/score.b50.fresh", &args),
            crate::cards::b50::card(input),
            full,
        ),
        buttons::best_board(ctx.region),
    )
}

async fn world_rank(ctx: &Ctx<'_>, uid: Option<i64>) -> Option<i32> {
    let uid = uid?;
    match ctx.backend.player(ctx.region, uid).await {
        Ok(Some(player)) => player.identity().global_rank,
        _ => None,
    }
}

async fn server_rank(ctx: &Ctx<'_>, uid: i64) -> Option<PlayerRank> {
    match ctx.backend.rank(ctx.region, uid).await {
        Ok(rank) if rank.listed() => Some(rank),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backend::{blank_board, blank_record, QueryMeta, ScoreRecord};

    fn sample() -> B50 {
        let mut record = ScoreRecord {
            song_id: "abstrusedilemma".to_string(),
            ..blank_record()
        };
        record.title = "Abstruse Dilemma".to_string();
        record.difficulty = 2;
        record.score = 9_978_342;
        record.constant = 10.7;
        record.rating = 12.3;
        record.rank = "EX+".to_string().into();
        record.perfect = 1_300;
        record.far = 3;
        record.lost = 0;
        record.object_amount = 1_303;
        record.clear_type = Some(1);
        record.time_played = 1_700_000_000;
        let mut b50 = B50::default();
        b50.identity.name = "Afkeru".to_string();
        b50.identity.current_ptt = Some(12.31);
        b50.identity.rating_frame = Some(4);
        b50.identity.rating_accent = Some(2);
        b50.best50 = 12.0;
        b50.best10 = 12.6;
        b50.max_ptt = 12.9;
        b50.count = 1;
        b50.records = vec![record];
        b50.identity.char_pref = "对立_tairitsu_1.png".to_string();
        b50.identity.banner = "online_banner_2026_10".to_string();
        b50.identity.banner_pref = "course_banner_01.png".to_string();
        b50
    }

    #[test]
    fn case_071() {
        let origin = sample();
        let value = serde_json::to_value(origin.payload()).expect("快照载荷要能序列化");
        let payload: B50Payload = serde_json::from_value(value).expect("快照载荷要能反序列化");
        let restored = B50::from_payload(payload, QueryMeta::default());
        assert_eq!(restored.identity.name, origin.identity.name);
        assert_eq!(restored.identity.current_ptt, origin.identity.current_ptt);
        assert_eq!(restored.identity.rating_frame, origin.identity.rating_frame);
        assert_eq!(
            restored.identity.rating_accent,
            origin.identity.rating_accent
        );
        assert_eq!(restored.best50, origin.best50);
        assert_eq!(restored.best10, origin.best10);
        assert_eq!(restored.max_ptt, origin.max_ptt);
        assert_eq!(
            restored.identity, origin.identity,
            "自选素材要跟着快照一起回来"
        );
        assert_eq!(restored.records, origin.records, "成绩行要一模一样");
        assert_eq!(restored.count, restored.records.len() as i32);
    }

    #[test]
    fn case_072() {
        let board = PlayerBoard {
            matched: 296,
            known: 1603,
            ..blank_board()
        };
        let stat = board_stat(BoardKind::X50, &board);
        assert_eq!(stat.0, "F + L ≤ 2");
        assert_eq!(
            stat.1, "296",
            "第三格要数全部符合条件的谱面, 不是榜上那 50 行"
        );
        let pm = board_stat(BoardKind::Pm50, &board);
        assert_eq!(pm.0, "PM 谱面数量");
        assert_eq!(pm.1, "296");
        let fr = board_stat(BoardKind::Fr50, &board);
        assert_eq!(fr.0, "FR 谱面数量");
        assert_eq!(fr.1, "296");
        assert_eq!(board_stat(BoardKind::Nm50, &board).0, "NM 谱面数量");
        assert_eq!(board_stat(BoardKind::Mx50, &board).0, "MX 谱面数量");
        assert_eq!(board_stat(BoardKind::ZeroLoss, &board).0, "0LS 谱面数量");
        let none = blank_board();
        assert_eq!(board_stat(BoardKind::Pm50, &none).1, "0");
    }

    fn report(updated: i64, added: i64, refreshed: i64, before: f64, after: f64) -> UpdateReport {
        UpdateReport {
            summary: crate::backend::UpdateSummary {
                uid: "2017291".to_string(),
                name: "SpecialNight".to_string(),
                rating: 13.022,
                ptt_hidden: false,
                ptt_before: before,
                ptt_after: after,
                added,
                refreshed,
                updated,
                total_scores: 682,
                scanned: 720,
                since: "2026-12-01T15:15:14+08:00".to_string(),
            },
            meta: QueryMeta::default(),
        }
    }

    #[test]
    fn update_status_reads_business_state() {
        assert_eq!(
            update_status(&report(0, 0, 0, 13.02, 13.02)),
            UpdateStatus::NoChange { total: 682 }
        );
        assert_eq!(
            update_status(&report(2, 1, 1, 13.01, 13.03)),
            UpdateStatus::Updated {
                updated: 2,
                added: 1,
                refreshed: 1,
                total: 682,
            }
        );
        let mut cool = report(0, 0, 0, 12.47, 12.47);
        cool.meta.cooldown_seconds = 466;
        cool.meta.reason = "cooldown".to_string();
        assert_eq!(
            update_status(&cool),
            UpdateStatus::Cooldown {
                left: 466,
                total: 682
            }
        );
        let mut quiet = report(0, 0, 0, 13.02, 13.02);
        quiet.meta.reason = "no_new_play".to_string();
        assert_eq!(update_status(&quiet), UpdateStatus::Quiet { total: 682 });
    }

    #[test]
    fn completed_scan_is_never_reported_as_a_cooldown() {
        let mut done = report(2, 1, 1, 13.01, 13.03);
        done.meta.cooldown_seconds = 1200;
        done.meta.reason = "live".to_string();
        assert_eq!(
            update_status(&done),
            UpdateStatus::Updated {
                updated: 2,
                added: 1,
                refreshed: 1,
                total: 682,
            }
        );
    }

    #[test]
    fn cooldown_text_wins_over_the_raw_seconds() {
        let mut cool = report(0, 0, 0, 12.47, 12.47);
        cool.meta.cooldown_seconds = 1200;
        cool.meta.cooldown_text = "20 分钟".to_string();
        assert_eq!(cooldown_left(&cool.meta), "20 分钟");
        cool.meta.cooldown_text.clear();
        assert_eq!(cooldown_left(&cool.meta), duration_secs(1200));
        assert_eq!(duration_secs(466), "7 分 46 秒");
    }

    #[test]
    fn update_renders_markdown_without_placeholders() {
        let mut r = report(4, 1, 3, 9.4548, 9.47255);
        r.summary.rating = 9.47255;
        let out = update_outgoing(&r, "fallback", Instant::now());
        let body = out.body();
        assert!(
            matches!(out.parts.first(), Some(aurorix_plugin::Part::Markdown(_))),
            "{body}"
        );
        assert!(!body.contains("{{"), "占位符必须全部替换: {body}");
        assert!(body.contains("9.473"), "PTT 取三位小数: {body}");
        assert!(
            body.contains("9.45480") && body.contains("9.47255"),
            "PTT 差值保留五位: {body}"
        );
    }

    #[test]
    fn update_shows_a_delta_only_when_the_rating_moves() {
        let moved = update_outgoing(&report(2, 1, 1, 13.01, 13.03), "fallback", Instant::now()).body();
        assert!(
            moved.contains("13.01000") && moved.contains("13.03000"),
            "{moved}"
        );
        assert!(moved.contains("+0.02000"), "{moved}");
        let flat = update_outgoing(
            &report(2, 1, 1, 13.02291280555, 13.02291280555),
            "fallback",
            Instant::now(),
        )
        .body();
        assert!(!flat.contains("→"), "{flat}");
        let quiet = update_outgoing(&report(0, 0, 0, 13.02, 13.02), "fallback", Instant::now()).body();
        assert!(!quiet.contains("→"), "{quiet}");
    }

    #[test]
    fn hidden_ptt_never_leaks_a_number() {
        let mut hidden = report(0, 0, 0, 13.01, 13.03);
        hidden.summary.rating = 0.0;
        hidden.summary.ptt_hidden = true;
        assert_eq!(ptt_text(&hidden.summary), "-");
        let body = update_outgoing(&hidden, "fallback", Instant::now()).body();
        assert!(!body.contains("0.000"), "{body}");
    }

    #[test]
    fn unknown_official_ptt_falls_back_to_the_local_one() {
        let mut unknown = report(0, 0, 0, 13.01, 13.03);
        unknown.summary.rating = 0.0;
        assert_eq!(ptt_text(&unknown.summary), "13.030");
        let known = report(0, 0, 0, 13.01, 13.03);
        assert_eq!(ptt_text(&known.summary), "13.022");
    }

    #[test]
    fn five_decimals_survive_the_render() {
        let mut r = report(3, 1, 2, 12.26, 12.26265);
        r.summary.rating = 12.26265;
        let body = update_outgoing(&r, "fallback", Instant::now()).body();
        assert!(
            body.contains("12.26000") && body.contains("12.26265"),
            "{body}"
        );
        assert!(body.contains("+0.00265"), "{body}");
    }

    #[test]
    fn case_update_payload_parse() {
        let raw = serde_json::json!({
            "uid": "2017291",
            "name": "SpecialNight",
            "rating": 13.022,
            "ptt_before": 13.02291280555,
            "ptt_after": 13.02291280555,
            "added": 1,
            "refreshed": 1,
            "updated": 2,
            "total_scores": 682,
            "scanned": 720,
            "since": "2026-12-01T15:15:14.135916081+08:00"
        });
        let summary: crate::backend::UpdateSummary =
            serde_json::from_value(raw).expect("update 载荷必须能解析");
        assert_eq!(summary.updated, 2);
        assert_eq!(summary.scanned, 720);
        assert_eq!(summary.total_scores, 682);
        assert!((summary.ptt_after - 13.02291280555).abs() < 1e-9);
    }
}
