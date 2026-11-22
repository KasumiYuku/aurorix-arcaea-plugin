use aurorix_arcaea_plugin::cards::gallery;
use aurorix_arcaea_plugin::cards::harness::Harness;
use aurorix_arcaea_plugin::cards::sketch;
use aurorix_arcaea_plugin::cards::theme;
use aurorix_arcaea_plugin::commands::theme_cmd;
use aurorix_arcaea_plugin::model::Prefs;
use aurorix_render::{CanvasKit, RenderFormat, TextStyle};

const WALL_K: f32 = 1.4;

fn wall_width(kit: &CanvasKit<'_>, size: f32, value: &str) -> f32 {
    let style = TextStyle::new(theme::FONT_NARROW, (size * WALL_K).round() as u32);
    sketch::text_width(kit, &style, value)
}

fn report(kit: &CanvasKit<'_>, width: i32, tag: &str, name: &str, size: f32, value: &str, room: f32) {
    let measured = wall_width(kit, size, value);
    let state = match measured <= room {
        true => "FITS",
        false => "OVERFLOW",
    };
    println!(
        "[{tag}] {name}: {measured:.1} / {room:.1} {state}  (画布 {width})  文本={value}"
    );
}

#[test]
fn theme_preview() {
    let options = theme_cmd::theme_options();
    let harness = Harness::new();
    let margin = 48.0 * WALL_K;
    let cases: [(&str, Prefs, Option<&str>); 3] = [
        ("plain", Prefs::default(), None),
        (
            "mixed",
            Prefs {
                char: String::new(),
                banner: String::new(),
                theme: String::from("b50=doodle"),
            },
            None,
        ),
        ("switch", Prefs::default(), Some("已切换到 涂鸦街景")),
    ];
    for (tag, prefs, switched) in cases {
        let input = theme_cmd::input_of(&options, &prefs, switched, "/a");
        let request = gallery::theme_request(&input).with_format(RenderFormat::Png);
        let room = request.width as f32 - 2.0 * margin;
        let bytes = harness.render(request, |kit| {
            report(
                kit,
                request.width,
                tag,
                "页脚",
                24.0 * 0.93,
                input.note.as_str(),
                room,
            );
            report(
                kit,
                request.width,
                tag,
                "副标题",
                24.0 * 0.93,
                input.subtitle.as_str(),
                room - wall_width(kit, 24.0 * 0.93, input.hint.as_str()) - 24.0 * WALL_K,
            );
            report(
                kit,
                request.width,
                tag,
                "标题",
                46.0,
                input.title.as_str(),
                room - wall_width(kit, 24.0 * 0.93, input.hint.as_str()) - 24.0 * WALL_K,
            );
            for section in &input.sections {
                let mut line = String::new();
                for entry in &section.entries {
                    line.push_str(entry.label.as_str());
                    line.push(' ');
                }
                println!(
                    "[{tag}] 分类 {} 共 {} 款，编号 {:?}",
                    section.label,
                    section.entries.len(),
                    section
                        .entries
                        .iter()
                        .map(|entry| entry.number)
                        .collect::<Vec<i32>>()
                );
                println!("[{tag}]   {}", line.trim_end());
                for entry in &section.entries {
                    if entry.preview.is_none() {
                        println!("[{tag}]   缺缩略图 {}", entry.label);
                    }
                }
            }
            gallery::paint_theme(kit, &input);
        });
        let path = format!("/tmp/theme_{tag}.png");
        std::fs::write(path.as_str(), &bytes).expect("预览必须可写入");
        println!(
            "{path} {}x{} {} bytes",
            request.width,
            request.height,
            bytes.len()
        );
    }
}
