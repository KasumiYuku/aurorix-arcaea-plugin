use super::*;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ThemeSelection {
    pub global: String,
    pub pages: Vec<(ThemePage, String)>,
}

impl ThemeSelection {
    pub fn parse(raw: &str) -> ThemeSelection {
        let mut selection = ThemeSelection::default();
        for part in raw.split(',') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            match part.split_once('=') {
                Some((key, value)) => {
                    let value = value.trim();
                    if value.is_empty() {
                        continue;
                    }
                    match ThemePage::parse(key) {
                        Some(page) => {
                            selection.pages.retain(|(slot, _)| *slot != page);
                            selection.pages.push((page, value.to_string()));
                        }
                        None => selection.global = value.to_string(),
                    }
                }
                None => selection.global = part.to_string(),
            }
        }
        selection
    }

    pub fn render(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if !self.global.trim().is_empty() {
            parts.push(self.global.trim().to_string());
        }
        for page in ThemePage::ALL {
            if let Some((_, name)) = self.pages.iter().find(|(slot, _)| *slot == page) {
                parts.push(format!("{}={name}", page.name()));
            }
        }
        parts.join(",")
    }

    pub fn page(&self, page: ThemePage) -> Option<&str> {
        self.pages
            .iter()
            .find(|(slot, _)| *slot == page)
            .map(|(_, name)| name.as_str())
    }

    pub fn set_page(&mut self, page: ThemePage, name: &str) {
        self.pages.retain(|(slot, _)| *slot != page);
        let value = match name.trim().is_empty() {
            true => String::from("official"),
            false => name.trim().to_string(),
        };
        self.pages.push((page, value));
    }

    pub fn label_of(&self, page: ThemePage) -> String {
        match self.page(page) {
            Some(name) => Theme::by_name(name).label.clone(),
            None => {
                let theme = Theme::by_name(self.global.as_str());
                match theme.covers(page) {
                    true => theme.label.clone(),
                    false => Theme::official().label.clone(),
                }
            }
        }
    }
}

pub fn theme_for(raw: &str, page: ThemePage) -> Theme {
    let selection = ThemeSelection::parse(raw);
    if let Some(name) = selection.page(page) {
        return Theme::by_name(name);
    }
    if selection.global.trim().is_empty() {
        return Theme::official();
    }
    let theme = Theme::by_name(selection.global.as_str());
    match theme.covers(page) {
        true => theme,
        false => Theme::official(),
    }
}

pub fn set_global(raw: &str, name: &str) -> String {
    let mut selection = ThemeSelection::parse(raw);
    selection.global = name.trim().to_string();
    selection.render()
}

pub fn set_page(raw: &str, page: ThemePage, name: &str) -> String {
    let mut selection = ThemeSelection::parse(raw);
    selection.set_page(page, name);
    selection.render()
}
