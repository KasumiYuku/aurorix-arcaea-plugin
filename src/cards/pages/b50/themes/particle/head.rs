use aurorix_render::skia_safe::{canvas::SrcRectConstraint, BlendMode, ClipOp, Paint, Rect};
use aurorix_render::{CanvasKit, Color, Gradient, GradientStop, LinearGradient};

use crate::cards::avatar;
use crate::cards::pages::b50::{header, header_stats, B50Input, STAT_DECIMALS};
use crate::cards::player;
use crate::cards::sketch;

use crate::domain::BoardKind;

use super::{area, display, label, panel, CARD_W, DIM, GAP, M, MIST, W};

const KICKER_BASE: f32 = 132.0;

const AVATAR_CX: f32 = 188.0;

const AVATAR_CY: f32 = 300.0;

const AVATAR_R: f32 = 96.0;

const PLATE_WIDTH: f32 = 820.0;

const STAT_TOP: f32 = 520.0;

const STAT_COLS: usize = 3;

const ART_TOP: f32 = 16.0;

const ART_H: f32 = 620.0;

const ART_RIGHT_GAP: f32 = 150.0;

const ART_FADE: f32 = 0.3;

pub(crate) fn paint(kit: &CanvasKit<'_>, input: &B50Input) {
    character(kit, input);
    let kicker = input
        .theme
        .b50()
        .kicker(input.board.map(BoardKind::as_str))
        .to_string();
    label(kit, kicker.as_str(), M, KICKER_BASE, DIM);
    identity(kit, input);
    profile(kit, input);
}

fn identity(kit: &CanvasKit<'_>, input: &B50Input) {
    let badge = avatar::Avatar::new(input.badge.avatar.as_deref())
        .with_ptt(input.ptt.or(input.badge.ptt))
        .with_frame(input.rank_frame)
        .with_global_rank(input.badge.global_rank);
    let half = avatar::frame_half_width(AVATAR_R);
    let plate_h = AVATAR_R * 1.25;
    let left = AVATAR_CX - half / 2.0;
    let plate = area(left, AVATAR_CY - plate_h / 2.0, PLATE_WIDTH, plate_h);
    let banner = input.badge.banner.as_deref().filter(|key| !key.is_empty());
    let mut ink = MIST;
    match banner {
        Some(_) => {
            kit.layer(plate, 0.86, BlendMode::SrcOver, |inner| {
                ink = player::banner_plate(inner, plate, banner, false).0;
            });
        }
        None => {
            panel(kit, plate, plate_h / 2.0, true);
        }
    }
    let name_style = display(30.0, ink);
    let name = match input.badge.name.trim().is_empty() {
        true => String::from("UNKNOWN"),
        false => input.badge.name.to_string(),
    };
    let name_left = AVATAR_CX + half * 1.05;
    let name_right = plate.right() - 56.0;
    let name = sketch::ellipsize(kit, &name_style, name.as_str(), name_right - name_left);
    sketch::text_center(
        kit,
        &name_style,
        name.as_str(),
        (name_left + name_right) / 2.0,
        plate.center_y() + plate_h * 0.16,
        ink,
    );
    avatar::draw(kit, AVATAR_CX, AVATAR_CY, AVATAR_R, &badge);
}

fn profile(kit: &CanvasKit<'_>, input: &B50Input) {
    let items: Vec<(String, String)> = header_stats(input, &input.board_rows(), STAT_DECIMALS)
        .into_iter()
        .take(STAT_COLS)
        .collect();
    let pitch = CARD_W + GAP;
    for (index, (name, value)) in items.iter().enumerate() {
        let x = M + pitch * index as f32;
        label(kit, name.as_str(), x, STAT_TOP, DIM);
        let style = display(24.0, MIST);
        let shown = readout(value.as_str());
        let text = sketch::ellipsize(kit, &style, shown.as_str(), pitch - 96.0);
        sketch::text(kit, &style, text.as_str(), x, STAT_TOP + 52.0, MIST);
    }
}

fn character(kit: &CanvasKit<'_>, input: &B50Input) {
    let theme = input.theme.b50();
    let key = input
        .badge
        .character
        .as_deref()
        .filter(|key| !key.is_empty())
        .unwrap_or(theme.character.default_key.as_str());
    let Ok(texture) = kit.asset(key) else {
        return;
    };
    let Some(image) = texture.image() else {
        return;
    };
    let Some((cx, cy, cw, ch)) = header::content_box_cached(image, key) else {
        return;
    };
    if cw <= 0.0 || ch <= 0.0 {
        return;
    }
    let scale = ART_H / ch;
    let width = cw * scale;
    let target = area(W - M - ART_RIGHT_GAP - width, ART_TOP, width, ART_H);
    let source = Rect::from_xywh(cx, cy, cw, ch);
    let fade = target.height() * ART_FADE;
    kit.layer(target, 1.0, BlendMode::SrcOver, |layer| {
        let canvas = layer.canvas();
        canvas.save();
        canvas.clip_rect(
            area(target.left(), target.top(), target.width(), target.height()),
            ClipOp::Intersect,
            true,
        );
        canvas.draw_image_rect_with_sampling_options(
            image,
            Some((&source, SrcRectConstraint::Fast)),
            target,
            aurorix_render::sampling_for((source.width(), source.height()), target),
            &Paint::default(),
        );
        canvas.restore();
        let band = area(
            target.left(),
            target.bottom() - fade,
            target.width(),
            fade,
        );
        let gradient = Gradient::Linear(LinearGradient::vertical([
            GradientStop::new(0.0, Color::new(255, 255, 255, 0)),
            GradientStop::new(1.0, Color::new(255, 255, 255, 255)),
        ]));
        let Ok(shader) = gradient.shader(band) else {
            return;
        };
        let mut paint = Paint::default();
        paint.set_anti_alias(true);
        paint.set_shader(shader);
        paint.set_blend_mode(BlendMode::DstOut);
        layer.canvas().draw_rect(band, &paint);
    });
}

fn readout(value: &str) -> String {
    if !value.contains('.') {
        return value.to_string();
    }
    match value.parse::<f64>() {
        Ok(number) if number.is_finite() => format!("{number:.4}"),
        _ => value.to_string(),
    }
}
