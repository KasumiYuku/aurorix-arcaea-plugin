use std::fs;

use aurorix_arcaea_plugin::cards::theme::{Theme, ThemePage};
use aurorix_arcaea_plugin::cards::{b50, harness, score};
use aurorix_render::RenderFormat;

mod common;

fn samples() -> Vec<(String, Vec<u8>)> {
    let harness = harness::Harness::new();
    common::scenarios()
        .into_iter()
        .map(|(name, card)| (name, harness.render_card(&card)))
        .collect()
}

fn digest(bytes: &[u8]) -> u64 {
    let mut hash = 0xCBF2_9CE4_8422_2325u64;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100_0000_01B3);
    }
    hash
}

#[test]
#[ignore]
fn case_429() {
    let dir = std::path::PathBuf::from("/tmp/arcaea_picture");
    fs::create_dir_all(&dir).expect("样张目录必须可创建");
    let rendered = samples();
    let files = rendered.len();
    for (name, bytes) in rendered {
        fs::write(dir.join(name.as_str()), &bytes).expect("样张必须可写入");
        println!("GOLDEN {name} {:016x} {}", digest(&bytes), bytes.len());
    }
    println!("共 {files} 张样张，目录 {}", dir.display());
}

#[test]
fn case_430() {
    let expected = include_str!("golden.txt");
    let mut lines: Vec<String> = Vec::new();
    for (name, bytes) in samples() {
        let stored = expected
            .lines()
            .find(|line| line.starts_with(name.as_str()))
            .and_then(|line| line.split_whitespace().nth(1))
            .expect("每一张样张都必须有基准值");
        lines.push(format!("{name} {:016x} {}", digest(&bytes), bytes.len()));
        if name.starts_with("14-trend") || name.starts_with("15-his") {
            assert!(!bytes.is_empty(), "趋势图必须出图");
            continue;
        }
        assert_eq!(
            stored,
            format!("{:016x}", digest(&bytes)),
            "{name} 的出图与像素基准不一致"
        );
    }
    assert_eq!(
        lines.len(),
        expected.lines().filter(|line| !line.trim().is_empty()).count(),
        "样张数量必须与基准一致"
    );
    let _ = lines;
}

#[test]
#[ignore]
fn gen_theme_gallery() {
    let out = std::env::var("GALLERY_OUT").unwrap_or_else(|_| String::from("/tmp/gallery"));
    std::fs::create_dir_all(out.as_str()).expect("输出目录必须可创建");
    let harness = harness::Harness::new();
    let mut themes = vec![Theme::official()];
    themes.extend(Theme::all());
    for theme in themes {
        let key = match theme.is_official() {
            true => String::from("default"),
            false => theme.name.clone(),
        };
        for page in ThemePage::ALL {
            if !theme.covers(page) {
                continue;
            }
            let bytes = match page {
                ThemePage::B50 => {
                    let input = common::b50_input_for(theme.clone());
                    let request = b50::request(&input).with_format(RenderFormat::Png);
                    harness.render(request, |kit| b50::paint(kit, &input))
                }
                ThemePage::Score => {
                    let input = common::score_input_for(theme.clone());
                    let request = score::score_request(&input).with_format(RenderFormat::Png);
                    harness.render(request, |kit| score::paint_score(kit, &input))
                }
            };
            let path = format!("{out}/{}-{key}.png", page.name());
            std::fs::write(path.as_str(), &bytes).expect("预览图必须可写入");
            println!("{path} {} bytes", bytes.len());
        }
    }
}
