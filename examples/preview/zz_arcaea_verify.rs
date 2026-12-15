use aurorix_arcaea_plugin::cards::harness::Harness;
use aurorix_arcaea_plugin::cards::theme::Theme;
use aurorix_arcaea_plugin::cards::{b50, gallery};
use aurorix_arcaea_plugin::model::Region;
use aurorix_render::RenderFormat;

use super::common;

const OUT: &str = "/tmp/arcaea_verify";

fn emit(
    harness: &Harness,
    name: &str,
    request: aurorix_render::RenderRequest,
    paint: impl FnOnce(&aurorix_render::CanvasKit<'_>),
) {
    let bytes = harness.render(
        request.with_format(RenderFormat::Jpeg).with_quality(90),
        paint,
    );
    let path = format!("{OUT}/{name}.jpg");
    std::fs::write(path.as_str(), &bytes).expect("写预览图");
    println!("{path} {} 字节", bytes.len());
}

pub fn run() {
    let harness = Harness::new();
    std::fs::create_dir_all(OUT).expect("建目录");
    let dark = Theme::by_name("official_dark");
    let first = common::b50_input_for(dark.clone());
    let mut second = common::b50_input_for(dark);
    second.best[0].score = first.best[0].score - 12_000;
    second.best[0].rating = first.best[0].rating - 0.07;
    second.best[1].score = first.best[1].score + 4_000;
    for (name, input) in [
        ("b50-official_dark-a", &first),
        ("b50-official_dark-b", &second),
    ] {
        emit(&harness, name, b50::request(input), |kit| {
            b50::paint(kit, input)
        });
    }
    for (name, region) in [("me-cn", Region::Cn), ("me-intl", Region::Intl)] {
        let input = common::me_input_for(region);
        emit(&harness, name, gallery::request(&input), |kit| {
            gallery::paint(kit, &input)
        });
    }
}
