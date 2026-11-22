use aurorix_render::CanvasKit;

use crate::cards::theme::Theme;

use super::B50Input;

pub mod construct;

pub mod doodle;

pub mod glitch;

pub mod opart;

pub mod graffiti;

pub mod particle;

pub mod phi;

pub mod pixel;

pub mod html;

pub type Painter = fn(&CanvasKit<'_>, &B50Input);

pub fn size(theme: &Theme) -> Option<(i32, i32)> {
    match theme.name.as_str() {
        doodle::ID => Some(doodle::SIZE),
        construct::ID => Some(construct::SIZE),
        opart::ID => Some(opart::SIZE),
        glitch::ID => Some(glitch::SIZE),
        particle::ID => Some(particle::SIZE),
        phi::ID => Some(phi::SIZE),
        graffiti::ID => Some(graffiti::SIZE),
        pixel::ID => Some(pixel::SIZE),
        html::ID => Some(html::SIZE),
        _ => None,
    }
}

pub(super) fn board_kicker(input: &B50Input) -> String {
    input
        .theme
        .b50()
        .kicker(input.board.map(crate::domain::BoardKind::as_str))
        .to_string()
}

pub(super) fn board_name(input: &B50Input) -> String {
    let kicker = board_kicker(input);
    let rest = kicker
        .strip_prefix("PLAYER ")
        .map(std::string::ToString::to_string);
    rest.unwrap_or(kicker)
}

pub fn painter(theme: &Theme) -> Option<Painter> {
    match theme.name.as_str() {
        doodle::ID => Some(doodle::paint),
        construct::ID => Some(construct::paint),
        opart::ID => Some(opart::paint),
        glitch::ID => Some(glitch::paint),
        particle::ID => Some(particle::paint),
        phi::ID => Some(phi::paint),
        graffiti::ID => Some(graffiti::paint),
        pixel::ID => Some(pixel::paint),
        html::ID => Some(html::paint),
        _ => None,
    }
}
