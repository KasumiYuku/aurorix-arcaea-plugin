use aurorix_plugin::{Outgoing, PluginError};

use crate::backend as dto;
use crate::backend::{ChartExt, PlayerExt, PlayerIdentityExt, SongExt, SongQuery, SongQueryExt};
use crate::cards::select::{SelectPlayer, SelectRow};
use crate::commands::usage;
use crate::commands::bridge;
use crate::commands::{buttons, one, prefs_of, reply, repo_of, root_of, split_difficulty, Ctx};
use crate::domain;
use crate::domain::SongMatch;
use crate::model::Difficulty;

pub const SONG_BOARD_LIMIT: u32 = 5;

pub const RAND_POOL: u32 = 24;

pub const RAND_LADDER_SPAN: f64 = 0.3;

pub const RAND_LADDER_POOL: u32 = 24;

pub async fn song(ctx: &Ctx<'_>, arg: &str) -> Result<Option<Outgoing>, PluginError> {
    let (query, wanted) = split_difficulty(arg);
    let query = query.as_str();
    if query.trim().is_empty() {
        return Ok(Some(usage::say(ctx, "song")));
    }
    let song = match resolve_for(ctx, arg, query, wanted).await {
        Resolved::Song(_, song) => *song,
        Resolved::Pick(matched) => {
            return Ok(Some(reply::pick(root_of(ctx), "song", query, &matched)))
        }
        Resolved::Missing => return Ok(Some(reply::notice("没有找到这个曲目"))),
        Resolved::Unavailable => {
            return Ok(Some(reply::fail("曲库还在同步中，请稍后再试")))
        }
    };
    let theme = theme_of(ctx).await;
    let difficulty = wanted
        .or_else(|| preferred_chart(&song))
        .unwrap_or(Difficulty::Future);
    let id = song.song_id.clone();
    let mut input = bridge::song_input(&song, theme);
    let mut boards = Vec::new();
    let mut levels: Vec<Difficulty> = song
        .charts
        .iter()
        .filter_map(|chart| Difficulty::from_upstream(i64::from(chart.rating_class)))
        .collect();
    levels.sort_by_key(|level| std::cmp::Reverse(crate::model::diff_order_weight(*level)));
    let song_id = id.as_str();
    let fetched = futures_util::future::join_all(levels.into_iter().map(|level| async move {
        ctx.backend
            .song_boards(ctx.region, song_id, level, SONG_BOARD_LIMIT)
            .await
            .ok()
            .map(|board| bridge::song_boards(&board, level))
    }))
    .await;
    for rows in fetched.into_iter().flatten() {
        boards.extend(rows);
    }
    if !boards.is_empty() {
        input = input.with_boards(boards);
    }
    Ok(Some(reply::board(
        reply::card(
            reply::text("song/song.profile.caption", &reply::args()),
            crate::cards::song::card(input),
        ),
        buttons::detail_board(ctx.region, &id, difficulty),
    )))
}

pub async fn alias(ctx: &Ctx<'_>, arg: &str) -> Result<Option<Outgoing>, PluginError> {
    let (query, wanted) = split_difficulty(arg);
    let query = query.as_str();
    if query.trim().is_empty() {
        return Ok(Some(usage::say(ctx, "alias")));
    }
    let matched = match resolve_for(ctx, arg, query, wanted).await {
        Resolved::Song(matched, _) => matched,
        Resolved::Pick(matched) => {
            return Ok(Some(reply::pick(root_of(ctx), "alias", query, &matched)))
        }
        Resolved::Missing => return Ok(Some(reply::notice("没有找到这个曲目"))),
        Resolved::Unavailable => {
            return Ok(Some(reply::fail("曲库还在同步中，请稍后再试")))
        }
    };
    let song = &matched.best.song;
    if song.aliases.is_empty() {
        return Ok(Some(reply::notice("这首曲目还没有收录别名")));
    }
    let mut args = reply::args();
    reply::put(&mut args, "title", song.title.clone());
    reply::put(&mut args, "aliases", song.aliases.join(" / "));
    for note in matched.notes(query) {
        reply::note(&mut args, note);
    }
    Ok(Some(reply::text("song/song.alias", &args)))
}

pub async fn ill(ctx: &Ctx<'_>, arg: &str) -> Result<Option<Outgoing>, PluginError> {
    let (query, wanted) = split_difficulty(arg);
    let query = query.as_str();
    if query.trim().is_empty() {
        return Ok(Some(usage::say(ctx, "ill")));
    }
    let (matched, song) = match resolve_for(ctx, arg, query, wanted).await {
        Resolved::Song(matched, song) => (matched, *song),
        Resolved::Pick(matched) => {
            return Ok(Some(reply::pick(root_of(ctx), "ill", query, &matched)))
        }
        Resolved::Missing => return Ok(Some(reply::notice("没有找到这个曲目"))),
        Resolved::Unavailable => {
            return Ok(Some(reply::fail("曲库还在同步中，请稍后再试")))
        }
    };
    let difficulty = wanted
        .or_else(|| preferred_chart(&song))
        .unwrap_or(Difficulty::Future);
    if let Some(missing) = missing_difficulty(&song, difficulty, wanted.is_some()) {
        return Ok(Some(missing));
    }
    let url = cover_url(&song, difficulty, wanted.is_some());
    if url.is_empty() {
        return Ok(Some(reply::notice(format!(
            "《{}》还没有收录曲绘",
            song.title
        ))));
    }
    let mut args = reply::args();
    reply::put(&mut args, "title", song.title.clone());
    for note in matched.notes(query) {
        reply::note(&mut args, note);
    }
    Ok(Some(reply::image(
        reply::text("song/song.ill", &args),
        url,
        song.title.clone(),
    )))
}

pub async fn play(ctx: &Ctx<'_>, arg: &str) -> Result<Option<Outgoing>, PluginError> {
    let (query, wanted) = split_difficulty(arg);
    let query = query.as_str();
    if query.trim().is_empty() {
        return Ok(Some(usage::say(ctx, "play")));
    }
    let song = match resolve_for(ctx, arg, query, wanted).await {
        Resolved::Song(_, song) => *song,
        Resolved::Pick(matched) => {
            return Ok(Some(reply::pick(root_of(ctx), "play", query, &matched)))
        }
        Resolved::Missing => return Ok(Some(reply::notice("没有找到这个曲目"))),
        Resolved::Unavailable => {
            return Ok(Some(reply::fail("曲库还在同步中，请稍后再试")))
        }
    };
    let difficulty = wanted
        .or_else(|| preferred_chart(&song))
        .unwrap_or(Difficulty::Future);
    if let Some(missing) = missing_difficulty(&song, difficulty, wanted.is_some()) {
        return Ok(Some(missing));
    }
    let url = audio_url(&song, difficulty, wanted.is_some());
    if url.is_empty() {
        return Ok(Some(reply::notice(format!(
            "《{}》还没有收录音频",
            song.title
        ))));
    }
    let mut args = reply::args();
    reply::put(&mut args, "title", song.title.clone());
    reply::put(&mut args, "artist", song.artist.clone());
    reply::put(
        &mut args,
        "cover",
        cover_url(&song, difficulty, wanted.is_some()),
    );
    Ok(Some(reply::text("song/song.play", &args).voice(url)))
}

pub async fn rand(ctx: &Ctx<'_>, arg: &str) -> Result<Option<Outgoing>, PluginError> {
    let root = root_of(ctx);
    let filter = match domain::ScoreFilter::parse(arg) {
        Ok(filter) => filter,
        Err(error) => {
            let body = format!(
                "{error}\n\n可以写定数区间、等级、多难度、曲包/谱师/曲师，比如 {root} rand ftr 9.6-10.2"
            );
            return Ok(Some(reply::usage(body, format!("{root} rand ").as_str())));
        }
    };
    let text = filter
        .as_ref()
        .map(|filter| filter.text())
        .unwrap_or_default();
    let mut query = SongQuery::new(text)
        .with_sort("random")
        .with_limit(RAND_POOL);
    if let Some(filter) = filter.as_ref() {
        query = query.with_filter(filter.raw());
    }
    let local = match filter.is_none() {
        true => crate::commands::guess_cmd::draw_any(ctx),
        false => None,
    };
    let picked = match local {
        Some(song) => Some(song),
        None => match crate::index::query(ctx.region, &query) {
            Ok(result) => result.items.into_iter().map(|hit| hit.song).next(),
            Err(error) => return Ok(Some(reply::fail(error))),
        },
    };
    let Some(picked) = picked else {
        let condition = filter
            .as_ref()
            .map(domain::ScoreFilter::describe)
            .unwrap_or_default();
        let condition = if condition.is_empty() {
            "曲库为空".to_string()
        } else {
            condition
        };
        return Ok(Some(reply::notice(format!(
            "没有符合条件的曲目（{condition}），可以放宽一点条件再试"
        ))));
    };
    let Some(difficulty) = chart_for(&picked, filter.as_ref()) else {
        return Ok(Some(reply::notice("这首曲目还没有录入谱面")));
    };
    let rows = nearby_rows(ctx, &picked, difficulty).await;
    let player = rand_player(ctx).await;
    let theme = theme_of(ctx).await;
    let input = bridge::select_input(
        ctx.region,
        &picked,
        difficulty,
        theme,
        player,
        rows,
        None,
    );
    Ok(Some(reply::board(
        reply::card(reply::bare(), crate::cards::select::card(input)),
        buttons::rand_board(ctx.region, arg.trim(), &picked.title),
    )))
}

pub async fn search(ctx: &Ctx<'_>, arg: &str) -> Result<Option<Outgoing>, PluginError> {
    let query = arg.trim();
    if query.is_empty() {
        return Ok(Some(usage::say(ctx, "search")));
    }
    let parsed = match domain::ScoreFilter::parse(query) {
        Ok(parsed) => parsed,
        Err(_) => Some(domain::ScoreFilter::text_only(query)),
    };
    let text = parsed
        .as_ref()
        .map(|filter| filter.text())
        .unwrap_or_else(|| query.to_string());
    let mut song_query = SongQuery::new(text.clone());
    if let Some(filter) = parsed.as_ref() {
        song_query = song_query.with_filter(filter.raw());
    }
    let mut result = match crate::index::query(ctx.region, &song_query) {
        Ok(result) => result,
        Err(error) => return Ok(Some(reply::fail(error))),
    };
    let mut retried = false;
    if result.items.is_empty() && text != query {
        if let Ok(alt) = crate::index::query(ctx.region, &SongQuery::new(query)) {
            if !alt.items.is_empty() {
                result = alt;
                retried = true;
            }
        }
    }
    if result.items.is_empty() {
        return Ok(Some(reply::notice(format!(
            "没有符合条件的曲目（{}），可以放宽一点条件再试",
            query
        ))));
    }
    let theme = theme_of(ctx).await;
    let limit = result.items.len();
    let mut input = bridge::search_input(query, &result.items, theme, limit);
    if retried {
        input = input.with_note("没有命中任何条件，已把整条输入当作曲名重新检索了一次");
    }
    Ok(Some(reply::board(
        reply::card(
            reply::text("song/song.search.caption", &reply::args()),
            crate::cards::search::card(input),
        ),
        buttons::search_board(ctx.region, query),
    )))
}

pub async fn chart(ctx: &Ctx<'_>, arg: &str) -> Result<Option<Outgoing>, PluginError> {
    let (query, wanted) = split_difficulty(arg);
    let query = query.as_str();
    if query.trim().is_empty() {
        return Ok(Some(usage::say(ctx, "chart")));
    }
    let (matched, song) = match resolve_for(ctx, arg, query, wanted).await {
        Resolved::Song(matched, song) => (matched, *song),
        Resolved::Pick(matched) => {
            return Ok(Some(reply::pick(root_of(ctx), "chart", query, &matched)))
        }
        Resolved::Missing => return Ok(Some(reply::notice("没有找到这个曲目"))),
        Resolved::Unavailable => {
            return Ok(Some(reply::fail("曲库还在同步中，请稍后再试")))
        }
    };
    let difficulty = wanted
        .or_else(|| preferred_chart(&song))
        .unwrap_or(Difficulty::Future);
    if let Some(missing) = missing_difficulty(&song, difficulty, wanted.is_some()) {
        return Ok(Some(missing));
    }
    let Some(chart) = song.chart(difficulty) else {
        return Ok(Some(reply::notice(format!(
            "《{}》还没有收录谱面",
            song.title
        ))));
    };
    let mut args = reply::args();
    reply::put(&mut args, "title", song.title.clone());
    reply::put(&mut args, "chart_designer", chart.chart_designer.clone());
    reply::put(&mut args, "difficulty", difficulty.as_str());
    let constant = match chart.constant {
        Some(value) if value > 0.0 => one(value),
        _ => "-".to_string(),
    };
    reply::put(&mut args, "constant", constant);
    let has_preview = chart.chart_url.starts_with("http://") || chart.chart_url.starts_with("https://");
    for note in matched.notes(query) {
        reply::note(&mut args, note);
    }
    if !has_preview {
        reply::note(&mut args, "这张谱面还没有收录预览图");
    }
    let outgoing = reply::text("chart/chart.preview", &args);
    let outgoing = if has_preview {
        reply::image(
            outgoing,
            chart.chart_url.clone(),
            format!("{} {}", song.title, difficulty.as_str()),
        )
    } else {
        outgoing
    };
    Ok(Some(reply::board(
        outgoing,
        buttons::chart_board(ctx.region, query, difficulty),
    )))
}

pub async fn cal(ctx: &Ctx<'_>, arg: &str) -> Result<Option<Outgoing>, PluginError> {
    let words: Vec<&str> = arg.split_whitespace().collect();
    let Ok(result) = domain::parse_cal_args(&words) else {
        return Ok(Some(usage::say(ctx, "cal")));
    };
    let mut args = reply::args();
    reply::put(&mut args, "constant", one(result.constant));
    reply::put(&mut args, "score", result.score.to_string());
    reply::put(&mut args, "rating", domain::format_rating(result.rating));
    Ok(Some(reply::text("calc/calc.ptt", &args)))
}

enum Resolved {
    Missing,
    Unavailable,
    Pick(SongMatch),
    Song(SongMatch, Box<dto::Song>),
}

async fn resolve_for(
    ctx: &Ctx<'_>,
    full: &str,
    query: &str,
    wanted: Option<Difficulty>,
) -> Resolved {
    let found = match bridge::resolve_song_full(ctx.region, query, full) {
        Some(found) => found,
        None if !crate::index::ready(ctx.region) => return Resolved::Unavailable,
        None => return Resolved::Missing,
    };
    if found.matched.needs_pick() {
        return Resolved::Pick(found.matched);
    }
    let matched = match wanted {
        Some(difficulty) => found.matched.prefer_chart(difficulty),
        None => found.matched,
    };
    let best = matched.best.song.id.clone();
    match found.songs.into_iter().find(|song| song.song_id == best) {
        Some(song) => Resolved::Song(matched, Box::new(song)),
        None => Resolved::Missing,
    }
}

fn missing_difficulty(song: &dto::Song, difficulty: Difficulty, pinned: bool) -> Option<Outgoing> {
    if !pinned || song.chart(difficulty).is_some() {
        return None;
    }
    let mut args = reply::args();
    reply::put(&mut args, "title", song.title.clone());
    reply::put(
        &mut args,
        "reason",
        format!("《{}》没有 {} 难度", song.title, difficulty.as_str()),
    );
    for chart in &song.charts {
        let label = chart
            .difficulty_kind()
            .map(|value| value.as_str())
            .unwrap_or(chart.difficulty.as_str());
        let constant = match chart.constant {
            Some(value) if value > 0.0 => one(value),
            _ => "-".to_string(),
        };
        reply::row(
            &mut args,
            "charts",
            &[("label", label.to_string()), ("constant", constant)],
        );
    }
    Some(reply::text("chart/chart.none", &args))
}

fn cover_url(song: &dto::Song, difficulty: Difficulty, pinned: bool) -> String {
    if pinned {
        if let Some(chart) = song.chart(difficulty) {
            if !chart.ill_url.is_empty() {
                return chart.ill_url.clone();
            }
        }
    }
    if let Some(chart) = song.chart(Difficulty::Future) {
        if !chart.ill_url.is_empty() {
            return chart.ill_url.clone();
        }
    }
    song.charts
        .iter()
        .map(|chart| chart.ill_url.clone())
        .find(|url| !url.is_empty())
        .unwrap_or_default()
}

fn audio_url(song: &dto::Song, difficulty: Difficulty, pinned: bool) -> String {
    if pinned {
        if let Some(chart) = song.chart(difficulty) {
            if !chart.audio_url.is_empty() {
                return chart.audio_url.clone();
            }
        }
    }
    if let Some(chart) = song.chart(Difficulty::Future) {
        if !chart.audio_url.is_empty() {
            return chart.audio_url.clone();
        }
    }
    if !song.audio_url.is_empty() {
        return song.audio_url.clone();
    }
    song.charts
        .iter()
        .map(|chart| chart.audio_url.clone())
        .find(|url| !url.is_empty())
        .unwrap_or_default()
}

async fn theme_of(ctx: &Ctx<'_>) -> crate::cards::theme::Theme {
    match repo_of(ctx).await {
        Ok(repo) => bridge::theme_of(&prefs_of(ctx, &repo).await),
        Err(_) => crate::cards::theme::Theme::official(),
    }
}

fn preferred_chart(song: &dto::Song) -> Option<Difficulty> {
    let has = |wanted: Difficulty| {
        song.charts
            .iter()
            .any(|chart| chart.difficulty_kind() == Some(wanted))
    };
    if has(Difficulty::Future) {
        return Some(Difficulty::Future);
    }
    for wanted in [
        Difficulty::Eternal,
        Difficulty::Beyond,
        Difficulty::Present,
        Difficulty::Past,
    ] {
        if has(wanted) {
            return Some(wanted);
        }
    }
    song.charts
        .first()
        .and_then(|chart| chart.difficulty_kind())
}

fn chart_for(song: &dto::Song, filter: Option<&domain::ScoreFilter>) -> Option<Difficulty> {
    let Some(filter) = filter else {
        return preferred_chart(song);
    };
    let allowed = |difficulty: Difficulty| {
        filter.keeps_chart(
            difficulty.to_contract(),
            constant_of(song, difficulty),
            level_of(song, difficulty).as_str(),
        )
    };
    if !filter.has_constant() && !filter.has_level() {
        return preferred_chart(song)
            .filter(|difficulty| allowed(*difficulty))
            .or_else(|| {
                song.charts
                    .iter()
                    .filter_map(|chart| chart.difficulty_kind())
                    .find(|difficulty| allowed(*difficulty))
            });
    }
    let center = filter.center();
    let mut best: Option<(f64, f64, Difficulty)> = None;
    for chart in &song.charts {
        let Some(difficulty) = chart.difficulty_kind() else {
            continue;
        };
        let constant = chart.constant.unwrap_or(0.0);
        if !filter.keeps_chart(
            difficulty.to_contract(),
            constant,
            chart.rating_display.as_str(),
        ) {
            continue;
        }
        let gap = (constant - center).abs();
        let better = match best {
            None => true,
            Some((held_gap, held_constant, _)) => {
                gap < held_gap || (gap == held_gap && constant > held_constant)
            }
        };
        if better {
            best = Some((gap, constant, difficulty));
        }
    }
    best.map(|(_, _, difficulty)| difficulty)
        .or_else(|| preferred_chart(song))
}

fn constant_of(song: &dto::Song, difficulty: Difficulty) -> f64 {
    song.chart(difficulty)
        .and_then(|chart| chart.constant)
        .unwrap_or(0.0)
}

fn level_of(song: &dto::Song, difficulty: Difficulty) -> String {
    song.chart(difficulty)
        .map(|chart| chart.rating_display.clone())
        .unwrap_or_default()
}

fn select_row(song: &dto::Song, difficulty: Difficulty, selected: bool) -> SelectRow {
    let chart = song.chart(difficulty);
    let level = chart
        .map(|chart| chart.rating_display.clone())
        .unwrap_or_default();
    let constant = chart.and_then(|chart| chart.constant).unwrap_or(0.0);
    SelectRow::new(song.title.clone(), difficulty)
        .with_song_id(song.song_id.clone())
        .with_artist(song.artist_display(difficulty))
        .with_level(level, constant)
        .with_selected(selected)
        .with_bpm(song.bpm_display(difficulty))
}

fn ladder_filter(difficulty: Difficulty, constant: f64, window: bool) -> String {
    let mut filter = format!(
        "rating_class={} and difficulty_label=\"{}\"",
        difficulty.as_upstream(),
        difficulty.as_str()
    );
    if window && constant > 0.0 {
        filter.push_str(&format!(
            " and constant>={:.1} and constant<={:.1}",
            (constant - RAND_LADDER_SPAN).max(0.0),
            constant + RAND_LADDER_SPAN
        ));
    }
    filter
}

fn ladder_pool(ctx: &Ctx<'_>, filter: String) -> Vec<dto::Song> {
    let query = SongQuery::new("")
        .with_filter(filter)
        .with_limit(RAND_LADDER_POOL);
    match crate::index::query(ctx.region, &query) {
        Ok(result) => result.items.into_iter().map(|hit| hit.song).collect(),
        Err(_) => Vec::new(),
    }
}

async fn nearby_rows(ctx: &Ctx<'_>, picked: &dto::Song, difficulty: Difficulty) -> Vec<SelectRow> {
    let constant = constant_of(picked, difficulty);
    let mut pool = Vec::new();
    if constant > 0.0 {
        pool = ladder_pool(ctx, ladder_filter(difficulty, constant, true));
    }
    if pool.is_empty() {
        pool = ladder_pool(ctx, ladder_filter(difficulty, constant, false));
    }
    pool.retain(|song| song.song_id != picked.song_id);
    pool.retain(|song| constant_of(song, difficulty) > 0.0);
    pool.sort_by(|left, right| {
        let left_gap = (constant_of(left, difficulty) - constant).abs();
        let right_gap = (constant_of(right, difficulty) - constant).abs();
        left_gap
            .total_cmp(&right_gap)
            .then_with(|| left.song_id.cmp(&right.song_id))
    });
    pool.truncate(8);
    let middle = pool.len() / 2;
    pool.insert(middle, picked.clone());
    pool.iter()
        .map(|song| select_row(song, difficulty, song.song_id == picked.song_id))
        .collect()
}

async fn rand_player(ctx: &Ctx<'_>) -> Option<SelectPlayer> {
    let repo = repo_of(ctx).await.ok()?;
    let account = repo
        .get_account(ctx.region, &ctx.inv.user)
        .await
        .ok()
        .flatten()?;
    let uid = account.uid()?;
    let player = ctx.backend.player(ctx.region, uid).await.ok().flatten()?;
    let prefs = crate::commands::prefs_of(ctx, &repo).await;
    let identity = player.identity().named(account.name.as_str());
    Some(bridge::select_player_of(&identity, &prefs))
}

#[cfg(test)]
mod rand_tests {
    use super::*;

    const CHARTS: &str = r#"{"rating_class":0,"difficulty":"PST","rating":4,"rating_display":"4","constant":4.5},
        {"rating_class":1,"difficulty":"PRS","rating":7,"rating_display":"7","constant":7.6},
        {"rating_class":2,"difficulty":"FTR","rating":9,"rating_display":"9+","constant":9.8}"#;

    fn fixture() -> dto::Song {
        let body = format!(r#"{{"song_id":"s1","title":"T","charts":[{CHARTS}]}}"#);
        serde_json::from_str(body.as_str()).expect("曲目 fixture 必须可解析")
    }

    fn parsed(raw: &str) -> domain::ScoreFilter {
        domain::ScoreFilter::parse(raw)
            .expect("条件必须可解析")
            .expect("必须解析出条件")
    }

    #[test]
    fn chart_for_follows_the_requested_difficulty() {
        let song = fixture();
        let filter = parsed("prs");
        assert_eq!(
            chart_for(&song, Some(&filter)),
            Some(Difficulty::Present),
            "写 prs 就该抽 PRS 那一格"
        );
    }

    #[test]
    fn chart_for_picks_the_chart_inside_the_constant_window() {
        let song = fixture();
        let filter = parsed("prs ftr 9.6-10.0");
        assert_eq!(
            chart_for(&song, Some(&filter)),
            Some(Difficulty::Future),
            "多难度时要用定数窗口挑出真正命中的那一格"
        );
    }

    #[test]
    fn chart_for_keeps_the_preferred_chart_for_text_only_filters() {
        let song = fixture();
        let filter = parsed("T");
        assert_eq!(
            chart_for(&song, Some(&filter)),
            Some(Difficulty::Future),
            "只写曲名时不能退化成最小定数的那一格"
        );
    }

    #[test]
    fn chart_for_falls_back_to_the_preferred_chart_without_conditions() {
        let song = fixture();
        assert_eq!(chart_for(&song, None), Some(Difficulty::Future));
    }

    #[test]
    fn ladder_filter_uses_the_dsl_operators_the_backend_accepts() {
        let filter = ladder_filter(Difficulty::Future, 9.8, true);
        assert!(!filter.contains("&&"), "实际：{filter}");
        assert_eq!(
            filter,
            "rating_class=2 and difficulty_label=\"FTR\" and constant>=9.5 and constant<=10.1"
        );
        let wide = ladder_filter(Difficulty::Beyond, 10.4, false);
        assert_eq!(wide, "rating_class=3 and difficulty_label=\"BYD\"");
    }
}
