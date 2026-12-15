use aurorix_render::Color;

use crate::cards::theme::parse_color;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ink(pub Color);

impl Default for Ink {
    fn default() -> Self {
        Ink(Color::TRANSPARENT)
    }
}

impl Ink {
    pub const TRANSPARENT: Ink = Ink(Color::TRANSPARENT);

    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Ink {
        Ink(Color::new(r, g, b, a))
    }

    pub const fn rgb(r: u8, g: u8, b: u8) -> Ink {
        Ink(Color::rgb(r, g, b))
    }

    pub const fn color(self) -> Color {
        self.0
    }
}

impl<'de> serde::Deserialize<'de> for Ink {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        parse_color(text.as_str())
            .map(Ink)
            .ok_or_else(|| serde::de::Error::custom(format!("颜色 {text} 不是 #RRGGBB 或 #RRGGBBAA")))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ClearColors {
    pub pm: Ink,
    pub fr: Ink,
    pub hc: Ink,
    pub nc: Ink,
    pub ec: Ink,
    pub tl: Ink,
    pub unknown: Ink,
}

impl Default for ClearColors {
    fn default() -> Self {
        ClearColors {
            pm: Ink::rgb(0x4A, 0x90, 0xC8),
            fr: Ink::rgb(0x9A, 0x4E, 0xC2),
            hc: Ink::rgb(0xD6, 0x45, 0x50),
            nc: Ink::rgb(0x6B, 0x4C, 0x9A),
            ec: Ink::rgb(0x2E, 0x8B, 0x7A),
            tl: Ink::rgb(0xA8, 0x58, 0x5B),
            unknown: Ink::rgb(0x8E, 0x88, 0x9E),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ScoreColors {
    pub pm: Ink,
    pub fr: Ink,
    pub hc: Ink,
    pub nc: Ink,
    pub ec: Ink,
    pub tl: Ink,
    pub unknown: Ink,
}

impl Default for ScoreColors {
    fn default() -> Self {
        ScoreColors {
            pm: Ink::rgb(0x1F, 0x4E, 0x78),
            fr: Ink::rgb(0x56, 0x21, 0x75),
            hc: Ink::rgb(0x7A, 0x1C, 0x24),
            nc: Ink::rgb(0x3B, 0x23, 0x5E),
            ec: Ink::rgb(0x19, 0x52, 0x47),
            tl: Ink::rgb(0x6B, 0x2D, 0x30),
            unknown: Ink::rgb(0x22, 0x1D, 0x33),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct BandColors {
    pub disaster: Ink,
    pub high: Ink,
    pub mid: Ink,
    pub low: Ink,
    pub cleared: Ink,
}

impl Default for BandColors {
    fn default() -> Self {
        BandColors {
            disaster: Ink::rgb(0x8E, 0x16, 0x29),
            high: Ink::rgb(0xC4, 0x3B, 0x4A),
            mid: Ink::rgb(0xD1, 0x76, 0x2A),
            low: Ink::rgb(0x2C, 0x99, 0xB4),
            cleared: Ink::rgb(0x5E, 0x6B, 0x8C),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AccentColors {
    pub violet: Ink,
    pub rose: Ink,
    pub grey: Ink,
    pub gold: Ink,
    pub orange: Ink,
    pub red: Ink,
    pub teal: Ink,
    pub jade: Ink,
}

impl Default for AccentColors {
    fn default() -> Self {
        AccentColors {
            violet: Ink::rgb(0x6E, 0x55, 0xC8),
            rose: Ink::rgb(0xBE, 0x49, 0x94),
            grey: Ink::rgb(0x5E, 0x6B, 0x8C),
            gold: Ink::rgb(0xC7, 0x96, 0x2C),
            orange: Ink::rgb(0xD1, 0x76, 0x2A),
            red: Ink::rgb(0xC4, 0x3B, 0x4A),
            teal: Ink::rgb(0x2F, 0xA0, 0xBD),
            jade: Ink::rgb(0x2E, 0x9E, 0x6E),
        }
    }
}
