use aurorix_plugin::Outgoing;

use crate::commands::analysis::{
    DIFF_DEFAULT_DAYS, DIFF_MAX_DAYS, STATS_DEFAULT, STATS_MAX, TREND_DEFAULT_DAYS,
};
use crate::commands::{reply, root_of, Ctx};

pub fn say(ctx: &Ctx<'_>, command: &str) -> Outgoing {
    let root = root_of(ctx);
    let body = text(root, command);
    reply::usage(body, format!("{root} {command}").as_str())
}

pub fn say_account(ctx: &Ctx<'_>, command: &str) -> Outgoing {
    let root = root_of(ctx);
    let body = format!(
        "用法：{root} {command} <编号>（0 跟随游戏；不带编号可查看图鉴）\n例如: {root} {command}、{root} {command} 0"
    );
    reply::usage(body, format!("{root} {command}").as_str())
}

pub(crate) fn text(root: &str, command: &str) -> String {
    let hint = crate::domain::PERIOD_HINT;
    match command {
        "list" => format!(
            "用法：{root} list [条件…] [排序] [评级] [n条数]\n条件: 多难度、定数区间、等级、失分(ls0/ls100-/ls≤100)、曲包/谱师/曲师/曲名\n排序: score/ptt/const/loss(ls)/date，-key 或 key降 降序、+key 或 key升 升序（分数/PTT/定数默认降序，失分升序）\n评级: pm/fr/ex/ex+/aa/a/b/c/d\n例如: {root} list 10+、{root} list ftr ls≤100 -loss、{root} list 方向盘"
        ),
        "table" => format!(
            "用法：{root} table [条件…] [n条数]\n条件: 等级/定数区间、多难度、BPM(100+/bpm180+/180-200)、物量1000+、曲包/谱师/曲师/曲名 \n例如: {root} table 10+ ftr、{root} table 方向盘、{root} table bpm180+、{root} table 曲师usao"
        ),
        "ahv" => format!(
            "用法：{root} ahv [条件…] [n条数]\n条件: 多难度、定数区间、等级、曲包/谱师/曲师/曲名\n例如: {root} ahv 10+、{root} ahv ftr、{root} ahv 10.0-10.9 ftr"
        ),
        "stats" => format!(
            "用法：{root} stats <定数区间> [d] [c] [noclear] [nofc] [nopm] [n条数]\n  d / diff / 难度　多画一列按难度拆分的完成度\n  c / const / 定数　多画一列按定数拆分的完成度\n  noclear / 未通关　只看还没通关的\n  nofc / 未fc　　　只看还没 FC 的\n  nopm / 未pm　　　只看还没 PM 的\n  n<数字>　　　　　待补清单条数，默认 {STATS_DEFAULT}，最多 {STATS_MAX}"
        ),
        "suggest" => format!(
            "用法：{root} suggest [条件…] [n条数]\n条件: 多难度、等级/定数区间、曲包/谱师/曲师/曲名\n例如: {root} suggest、{root} suggest ftr、{root} suggest ftr etr 10+ n20"
        ),
        "chap" => format!(
            "用法：{root} chap [曲包名] [条件…]\n条件: 曲包名或别名可模糊写；多难度(ftr etr)、等级与定数区间(10+、10+-11)\n默认: 不写难度只统计 FTR 及以上，写 pst/prs/all 可展开\n例如: {root} chap、{root} chap 10+ ftr etr、{root} chap 方向盘 ftr"
        ),
        "trend" => format!(
            "用法：{root} trend [时间]\n时间: {hint}，不填默认最近 {TREND_DEFAULT_DAYS} 天\n例如: {root} trend 30d、{root} trend 2m、{root} trend 1y"
        ),
        "his" => format!(
            "用法：{root} his <曲目> [难度] [n条数] [时间]\n难度: 不填默认展示全部难度\n例如: {root} his 已至、{root} his 已至 ftr n20 7d"
        ),
        "diff" => format!(
            "用法：{root} diff [时间]\n时间: {hint}，最多 {DIFF_MAX_DAYS}d，默认 {DIFF_DEFAULT_DAYS}d\n例如: {root} diff 30、{root} diff 2w、{root} diff 30d"
        ),
        "song" => format!("用法：{root} song <曲目>\n例如: {root} song 圣抚、{root} song ttf"),
        "alias" => format!("用法：{root} alias <曲目>\n例如: {root} alias xxx、{root} alias 圣抚"),
        "ill" => format!(
            "用法：{root} ill 曲目 [难度]\n曲目: 支持 ID、别名、模糊输入\n难度: PST/PRS/FTR/BYD/ETR/INS\n例如: {root} ill rbg、{root} ill rbg byd"
        ),
        "play" => format!(
            "用法：{root} play 曲目 [难度]\n曲目: 支持 ID、别名、模糊输入\n难度: PST/PRS/FTR/BYD/ETR/INS，默认 FTR\n例如: {root} play rbg、{root} play rbg byd"
        ),
        "search" => format!(
            "用法：{root} search <条件>\n条件: 难度、等级、定数区间、曲包/谱师/曲师/曲名\n例如: {root} search 10+、{root} search 方向盘 byd"
        ),
        "chart" => format!(
            "用法：{root} chart 曲目 [难度]\n曲目: 支持 ID、别名、歌名与模糊输入\n难度: PST/PRS/FTR/BYD/ETR/INS，默认 FTR\n例如: {root} chart ttf、{root} chart ttf byd"
        ),
        "cal" => format!("用法：{root} cal <定数> <分数>\n例如: {root} cal 10.5 9950000"),
        "score" => format!(
            "用法：{root} score 曲目 [难度]\n曲目: 支持 ID、别名、模糊输入\n难度: PST/PRS/FTR/BYD/ETR/INS\n例如: {root} score ttf、{root} score ttf byd"
        ),
        "maint" => format!(
            "用法：{root} maint on|off\non：闭闸 —— 所有要打 Arcaea 的能力都停（号池扫描、探针、国服授权与刷新），本地图鉴照常\noff：开闸 —— 立刻恢复常规调度\n不写参数：报当前状态"
        ),
        other => format!("用法：{root} {other}"),
    }
}
