use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Judge {
    Pure,
    Far,
    Lost,
}

impl Judge {
    fn label(self) -> &'static str {
        match self {
            Judge::Pure => "PURE",
            Judge::Far => "FAR",
            Judge::Lost => "LOST",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Judge::Pure => "pure",
            Judge::Far => "far",
            Judge::Lost => "lost",
        }
    }

    fn file(self) -> &'static str {
        match self {
            Judge::Pure => "judge/pure.png",
            Judge::Far => "judge/far.png",
            Judge::Lost => "judge/lost.png",
        }
    }
    fn glow(self) -> Color {
        match self {
            Judge::Pure => Color::rgb(180, 71, 159),
            Judge::Far => Color::rgb(226, 170, 130),
            Judge::Lost => Color::rgb(210, 158, 165),
        }
    }
}

fn count_text(input: &ScoreInput, judge: Judge) -> String {
    if !input.judged {
        return String::from("-");
    }
    let value = match judge {
        Judge::Pure => input.pure,
        Judge::Far => input.far,
        Judge::Lost => input.lost,
    };
    format!("{value}")
}

fn shiny_text(input: &ScoreInput, judge: Judge) -> Option<i64> {
    if !input.judged || judge != Judge::Pure {
        return None;
    }
    input.shiny_perfect.filter(|value| *value > 0)
}

pub(super) fn draw_result_counts(kit: &CanvasKit<'_>, input: &ScoreInput) {
    let theme = input.theme.clone();
    let l2_20 = font_text(20.0);
    let count = font_display(24.0);
    let shiny = font_display(17.0);
    struct Row {
        judge: Judge,
        label_right: f64,
        cy: f64,
        w: f64,
        h: f64,
        badge_x: f64,
    }
    let mut rows = [
        Row {
            judge: Judge::Pure,
            label_right: 629.0,
            cy: 186.0,
            w: 0.0,
            h: 0.0,
            badge_x: 0.0,
        },
        Row {
            judge: Judge::Far,
            label_right: 622.0,
            cy: 149.0,
            w: 0.0,
            h: 0.0,
            badge_x: 0.0,
        },
        Row {
            judge: Judge::Lost,
            label_right: 629.0,
            cy: 112.5,
            w: 0.0,
            h: 0.0,
            badge_x: 0.0,
        },
    ];
    let style = theme.score.judge;
    for row in rows.iter_mut() {
        let badge = style.badge(row.judge.key());
        row.w = f64::from(badge.w) * JUDGE_ART_SCALE;
        row.h = f64::from(badge.h) * JUDGE_ART_SCALE;
        row.badge_x = f64::from(badge.cx);
    }
    let count_x = f64::from(style.count_x());
    let count_dy = f64::from(style.count_dy());
    let label_from_art = style.label_from_art;
    let shiny_gap = dr(14.0);
    let shiny_dy = dr(count_dy);
    let shiny_right = style.count_right().map(|value| dr(f64::from(value)));
    for row in rows {
        let badge_x = if row.badge_x > 0.0 {
            row.badge_x
        } else {
            623.0
        };
        let area = ccenter(badge_x, row.cy, row.w, row.h);
        if let Some(image) = themed_image(kit, theme.clone(), row.judge.file()) {
            blit(kit, &image, None, area, 255);
        }
        if !label_from_art {
            put_right_glow(
                kit,
                &l2_20,
                row.judge.label(),
                dr(style.label_right(row.label_right)),
                dqy(row.cy),
                GlowInk {
                    fill: WHITE,
                    glow: row.judge.glow(),
                    halo: 2.0,
                },
            );
        }
        let num = count_text(input, row.judge);
        let tag = match shiny_text(input, row.judge) {
            Some(shiny) => {
                let separator = if label_from_art { " " } else { "" };
                format!("+{separator}{shiny}")
            }
            None => String::new(),
        };
        put_center_glow(
            kit,
            &count,
            &num,
            dr(count_x),
            dqy(row.cy) + dr(count_dy),
            GlowInk {
                fill: WHITE,
                glow: row.judge.glow(),
                halo: 3.0,
            },
        );
        if tag.is_empty() {
            continue;
        }
        let x = match shiny_right {
            Some(right) => right + dr(4.0),
            None => dr(count_x) + width(kit, &count, &num) / 2.0 + shiny_gap,
        };
        put_left_glow(
            kit,
            &shiny,
            &tag,
            x,
            dqy(row.cy) + shiny_dy,
            GlowInk {
                fill: WHITE,
                glow: row.judge.glow(),
                halo: 2.0,
            },
        );
    }
}

pub fn judge_key(theme: Theme, name: &str) -> String {
    theme.asset(ThemePage::Score, &format!("result/judge/{name}.png"))
}

#[cfg(test)]
mod tests {
    use super::{count_text, Judge};

    use crate::cards::score::ScoreInput;

    fn input(judged: bool) -> ScoreInput {
        let input = ScoreInput::new("Count", 9_900_000);
        match judged {
            true => input.with_judgement(0, 0, 0),
            false => input,
        }
    }

    #[test]
    fn an_unjudged_card_shows_a_placeholder_for_every_count() {
        let input = input(false);
        for judge in [Judge::Pure, Judge::Far, Judge::Lost] {
            assert_eq!(count_text(&input, judge), "-");
        }
    }

    #[test]
    fn a_judged_card_keeps_the_plain_zero() {
        let input = input(true);
        for judge in [Judge::Pure, Judge::Far, Judge::Lost] {
            assert_eq!(count_text(&input, judge), "0");
        }
    }
}
