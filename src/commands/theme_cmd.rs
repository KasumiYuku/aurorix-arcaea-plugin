use aurorix_plugin::{Outgoing, PluginError};

use crate::cards::gallery::{ThemeEntry, ThemeInput, ThemeSection};
use crate::cards::theme::{self, Theme, ThemePage};
use crate::cards::{b50, score};
use crate::commands::{bridge, prefs_of, reply, repo_of, root_of, Ctx};
use crate::model::Prefs;

pub const GALLERY_ORDER: [ThemePage; 2] = [ThemePage::B50, ThemePage::Score];

pub const THEME_BUTTON: &str = "查看主题商城";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeOption {
    pub name: String,
    pub label: String,
    pub aliases: Vec<String>,
    pub pages: Vec<ThemePage>,
    pub order: Option<i32>,
}

impl ThemeOption {
    pub fn display(&self) -> &str {
        if self.label.is_empty() {
            self.name.as_str()
        } else {
            self.label.as_str()
        }
    }

    pub fn aliases_text(&self) -> String {
        self.aliases
            .iter()
            .filter(|alias| alias.to_lowercase() != self.name.to_lowercase())
            .cloned()
            .collect::<Vec<String>>()
            .join("/")
    }

    pub fn covers(&self, page: ThemePage) -> bool {
        self.pages.is_empty() || self.pages.contains(&page)
    }
}

pub fn theme_options() -> Vec<ThemeOption> {
    let official = Theme::official();
    let mut options = vec![ThemeOption {
        name: String::new(),
        label: official.label.clone(),
        aliases: official.aliases.clone(),
        pages: ThemePage::ALL.to_vec(),
        order: None,
    }];
    options.extend(Theme::all().into_iter().map(|theme| ThemeOption {
        name: theme.name.clone(),
        label: theme.label.clone(),
        aliases: theme.aliases.clone(),
        pages: theme.pages.clone(),
        order: theme.order,
    }));
    options
}

pub fn page_options(options: &[ThemeOption], page: ThemePage) -> Vec<ThemeOption> {
    options
        .iter()
        .filter(|option| option.covers(page))
        .cloned()
        .collect()
}

fn key_of(name: &str) -> &str {
    match name.is_empty() {
        true => "default",
        false => name,
    }
}

fn preview_key(page: ThemePage, name: &str) -> String {
    format!("previews/{}-{}.jpg", page.name(), key_of(name))
}

fn aspect_of(page: ThemePage) -> f32 {
    match page {
        ThemePage::B50 => b50::CARD_WIDTH as f32 / b50::CARD_HEIGHT as f32,
        ThemePage::Score => score::CARD_WIDTH as f32 / score::CARD_HEIGHT as f32,
    }
}

pub fn resolve_choice(arg: &str, list: &[ThemeOption]) -> Option<usize> {
    let wanted = arg.trim();
    if wanted.is_empty() {
        return None;
    }
    if theme::is_official_name(wanted) {
        return Some(0);
    }
    if let Ok(number) = wanted.parse::<usize>() {
        return (number < list.len()).then_some(number);
    }
    let lowered = wanted.to_lowercase();
    if let Some(index) = list.iter().position(|option| {
        option.name.to_lowercase() == lowered
            || option.label.to_lowercase() == lowered
            || option
                .aliases
                .iter()
                .any(|alias| alias.to_lowercase() == lowered)
    }) {
        return Some(index);
    }
    let theme = Theme::find(wanted)?;
    list.iter().position(|option| option.name == theme.name)
}

pub fn option_list(options: &[ThemeOption]) -> String {
    let mut text = String::from("可用主题：");
    for page in GALLERY_ORDER {
        text.push_str(format!("\n\n{}", page.gallery_label()).as_str());
        for (index, option) in page_options(options, page).iter().enumerate() {
            let mut line = format!("\n  {index}. {}", option.display());
            match option.name.is_empty() {
                true => line.push_str("（写 0 也行）"),
                false => {
                    line.push_str(format!("（{}", option.name).as_str());
                    let aliases = option.aliases_text();
                    if !aliases.is_empty() {
                        line.push_str(format!("｜别名 {aliases}").as_str());
                    }
                    line.push('）');
                }
            }
            text.push_str(&line);
        }
    }
    text
}

fn split_target(arg: &str) -> (Option<ThemePage>, &str) {
    let wanted = arg.trim();
    let Some((first, rest)) = wanted.split_once(char::is_whitespace) else {
        return (None, wanted);
    };
    match ThemePage::parse(first) {
        Some(page) => (Some(page), rest.trim()),
        None => (None, wanted),
    }
}

fn usage(root: &str) -> String {
    format!("{root} theme <页面> <编号>")
}

fn example(root: &str) -> String {
    format!("例：{root} theme b50 2 · {root} theme score 1")
}

pub async fn theme(ctx: &Ctx<'_>, arg: &str) -> Result<Option<Outgoing>, PluginError> {
    let options = theme_options();
    let repo = repo_of(ctx).await.ok();
    let mut prefs = match repo.as_ref() {
        Some(repo) => prefs_of(ctx, repo).await,
        None => Prefs::default(),
    };
    let root = root_of(ctx);
    let (target, wanted) = split_target(arg);
    let mut switched: Option<String> = None;
    if !wanted.is_empty() {
        if target.is_none() && matches!(wanted.parse::<usize>(), Ok(number) if number > 0) {
            return Ok(Some(reply::notice(format!(
                "按编号切换要带上页面\n\n{} 切换主题\n{}",
                usage(root),
                example(root)
            ))));
        }
        let list = match target {
            Some(page) => page_options(&options, page),
            None => options.clone(),
        };
        let Some(index) = resolve_choice(wanted, &list) else {
            let head = match target {
                Some(page) => format!("{}里没有「{wanted}」", page.gallery_label()),
                None => format!("没有名为「{wanted}」的主题"),
            };
            let body = format!("{head}\n\n主题商城里有全部主题、别名和预览。");
            return Ok(Some(reply::command(
                body,
                THEME_BUTTON,
                format!("{root} theme").as_str(),
            )));
        };
        let Some(repo) = repo else {
            return Ok(Some(reply::fail("插件数据库还没准备好")));
        };
        let option = &list[index];
        let mut next = prefs.clone();
        next.theme = match target {
            Some(page) => theme::set_page(prefs.theme.as_str(), page, option.name.as_str()),
            None => theme::set_global(prefs.theme.as_str(), option.name.as_str()),
        };
        if let Err(error) = repo.set_prefs(ctx.region, &ctx.inv.user, &next).await {
            return Ok(Some(reply::fail(error.to_string())));
        }
        switched = Some(match (target, option.name.is_empty()) {
            (Some(page), _) => match option.name.is_empty() {
                true => format!("已把{}切回默认", page.gallery_label()),
                false => format!("已把{}切到 {}", page.gallery_label(), option.display()),
            },
            (None, _) => match option.name.is_empty() {
                true => format!("已切回{}", option.display()),
                false => format!("已切换到 {}", option.display()),
            },
        });
        prefs = next;
    }
    Ok(Some(page(&options, &prefs, switched.as_deref(), root)))
}

fn entries_of(options: &[ThemeOption], raw: &str, slot: ThemePage) -> Vec<ThemeEntry> {
    let current = theme::theme_for(raw, slot);
    page_options(options, slot)
        .iter()
        .enumerate()
        .map(|(index, option)| {
            ThemeEntry::new(option.name.clone(), option.label.clone())
                .with_number(index as i32)
                .with_preview(preview_key(slot, option.name.as_str()))
                .with_active(current.name.as_str() == key_of(option.name.as_str()))
        })
        .collect()
}

fn current_text(raw: &str) -> String {
    let b50 = theme::theme_for(raw, ThemePage::B50);
    let score = theme::theme_for(raw, ThemePage::Score);
    match b50.name == score.name {
        true => format!("当前 {}", b50.label),
        false => format!("B50 {}　·　SCORE {}", b50.label, score.label),
    }
}

pub fn input_of(
    options: &[ThemeOption],
    prefs: &Prefs,
    switched: Option<&str>,
    root: &str,
) -> ThemeInput {
    let raw = prefs.theme.as_str();
    let sections: Vec<ThemeSection> = GALLERY_ORDER
        .into_iter()
        .map(|slot| {
            ThemeSection::new(slot.gallery_label(), aspect_of(slot))
                .with_entries(entries_of(options, raw, slot))
        })
        .collect();
    let subtitle = match switched {
        Some(text) => text.to_string(),
        None => current_text(raw),
    };
    ThemeInput::new()
        .with_theme(bridge::theme_of(prefs))
        .with_subtitle(subtitle)
        .with_hint(usage(root))
        .with_note(format!("{} · {root} theme 0 复原", example(root)))
        .with_sections(sections)
}

fn page(options: &[ThemeOption], prefs: &Prefs, switched: Option<&str>, root: &str) -> Outgoing {
    let hint = match switched {
        Some(text) => text.to_string(),
        None => format!("{} 切换主题\n{}", usage(root), example(root)),
    };
    let mut args = reply::args();
    reply::put(&mut args, "hint", hint.as_str());
    reply::card(
        reply::text("theme/theme.switch", &args),
        crate::cards::gallery::theme_card(input_of(options, prefs, switched, root)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_010() {
        let options = theme_options();
        assert_eq!(options[0].name, "", "默认主题的名字必须是空串");
        assert_eq!(options[0].label, theme::OFFICIAL_LABEL);
        assert!(options.len() >= 2, "素材里至少有一个主题目录");
        let rank = |option: &ThemeOption| (option.order.unwrap_or(i32::MAX), option.name.clone());
        assert!(
            options[1..]
                .windows(2)
                .all(|pair| rank(&pair[0]) <= rank(&pair[1])),
            "主题必须按 order 权重排序, 同权重再按目录名排序"
        );
        let pinned: Vec<&str> = options[1..]
            .iter()
            .filter(|option| option.order.is_some())
            .map(|option| option.name.as_str())
            .collect();
        assert_eq!(pinned, vec!["official_dark"], "只有暗侧主题钉在默认主题后面");
    }

    #[test]
    fn case_011() {
        let options = theme_options();
        for page in ThemePage::ALL {
            let list = page_options(&options, page);
            for text in [
                "0", "default", "DEFAULT", "默认", "原版", "官方", "official", " 0 ",
            ] {
                assert_eq!(
                    resolve_choice(text, &list),
                    Some(0),
                    "{page:?} 的 {text} 必须解析成默认主题"
                );
            }
        }
    }

    #[test]
    fn case_012() {
        let options = theme_options();
        let score_list = page_options(&options, ThemePage::Score);
        let b50_list = page_options(&options, ThemePage::B50);
        let arknights = score_list
            .iter()
            .position(|option| option.name == "arknights")
            .expect("SCORE 里必须有 arknights");
        assert_eq!(
            resolve_choice(&arknights.to_string(), &score_list),
            Some(arknights)
        );
        assert_eq!(resolve_choice("arknights", &score_list), Some(arknights));
        assert_eq!(
            resolve_choice("明日方舟", &score_list),
            Some(arknights),
            "别名必须生效"
        );
        assert!(
            !b50_list.iter().any(|option| option.name == "arknights"),
            "arknights 不支持 B50，不该出现在 B50 列表里"
        );
        assert_eq!(resolve_choice("arknights", &b50_list), None);
        assert_eq!(resolve_choice("glacier", &score_list), None);
    }

    #[test]
    fn case_013() {
        let options = theme_options();
        for page in ThemePage::ALL {
            let list = page_options(&options, page);
            let too_big = list.len().to_string();
            assert_eq!(resolve_choice(&too_big, &list), None);
            assert_eq!(resolve_choice("", &list), None);
        }
    }

    #[test]
    fn case_014() {
        let options = theme_options();
        let text = option_list(&options);
        for page in GALLERY_ORDER {
            assert!(text.contains(page.gallery_label()), "分类没列进去");
        }
        for option in &options[1..] {
            assert!(
                text.contains(option.name.as_str()),
                "{} 没列进去",
                option.name
            );
        }
    }

    #[test]
    fn case_015() {
        let options = theme_options();
        let input = input_of(&options, &Prefs::default(), None, "/a");
        let (width, height) = crate::cards::gallery::theme_size(&input);
        let spec = crate::cards::spec_of(crate::cards::CardKind::Theme);
        assert!(spec.accepts(width, height), "{width}x{height} 不合规格");
        assert_eq!(
            input.sections.len(),
            GALLERY_ORDER.len(),
            "每个页面都要有分类"
        );
        for section in &input.sections {
            assert!(!section.entries.is_empty(), "{} 不能是空的", section.label);
            let page = GALLERY_ORDER
                .into_iter()
                .find(|page| page.gallery_label() == section.label)
                .expect("分类必须对应页面");
            let list = page_options(&options, page);
            for (index, entry) in section.entries.iter().enumerate() {
                assert_eq!(entry.number, index as i32, "编号必须从 0 连续排");
                assert_eq!(
                    resolve_choice(entry.number.to_string().as_str(), &list),
                    Some(index),
                    "编号必须能直接当参数用"
                );
                assert!(
                    entry.preview.as_deref().is_some_and(|key| {
                        !key.is_empty() && std::path::Path::new("assets").join(key).is_file()
                    }),
                    "{} 的缩略图必须真实存在",
                    entry.label
                );
            }
        }
    }

    #[test]
    fn case_016() {
        let global = theme::set_global("", "arknights");
        assert_eq!(global, "arknights");
        assert_eq!(
            theme::theme_for(global.as_str(), ThemePage::Score).name,
            "arknights"
        );
        assert_eq!(
            theme::theme_for(global.as_str(), ThemePage::B50).name,
            "default"
        );
        let scoped = theme::set_page("", ThemePage::B50, "arknights");
        assert_eq!(scoped, "b50=arknights");
        assert_eq!(
            theme::theme_for(scoped.as_str(), ThemePage::B50).name,
            "arknights"
        );
        assert_eq!(
            theme::theme_for(scoped.as_str(), ThemePage::Score).name,
            "default"
        );
        let mixed = theme::set_page("arknights", ThemePage::B50, "phi");
        assert_eq!(mixed, "arknights,b50=phi");
        let back = theme::set_page(mixed.as_str(), ThemePage::B50, "");
        assert!(back.contains("b50="));
        assert_eq!(
            theme::theme_for(back.as_str(), ThemePage::B50).name,
            "default"
        );
    }

    #[test]
    fn case_017() {
        let (target, wanted) = split_target("b50 arknights");
        assert_eq!(target, Some(ThemePage::B50));
        assert_eq!(wanted, "arknights");
        let (target, wanted) = split_target("arknights");
        assert_eq!(target, None);
        assert_eq!(wanted, "arknights");
        let (target, wanted) = split_target("pm50 明日方舟");
        assert_eq!(target, Some(ThemePage::B50));
        assert_eq!(wanted, "明日方舟");
        let (target, wanted) = split_target("score 1");
        assert_eq!(target, Some(ThemePage::Score));
        assert_eq!(wanted, "1");
    }

    #[test]
    fn case_018() {
        let options = theme_options();
        let plain = Prefs::default();
        let scoped = Prefs {
            theme: String::from("b50=phi"),
            ..Prefs::default()
        };
        let a = input_of(&options, &plain, None, "/a");
        let b = input_of(&options, &scoped, None, "/a");
        assert_ne!(
            crate::cards::memo::fingerprint("theme", &a),
            crate::cards::memo::fingerprint("theme", &b),
            "换了主题就必须换指纹，不能命中旧缓存"
        );
        let again = input_of(&options, &plain, None, "/a");
        assert_eq!(
            crate::cards::memo::fingerprint("theme", &a),
            crate::cards::memo::fingerprint("theme", &again),
            "同样的状态必须命中同一份缓存"
        );
    }
}
