use std::fs;

use aurorix_arcaea_plugin::cards::harness;
use aurorix_arcaea_plugin::cards::sketch;
use aurorix_arcaea_plugin::cards::theme;
use aurorix_render::skia_safe::Rect;
use aurorix_render::{CanvasKit, Color};

const W: f32 = 1200.0;

const H: f32 = 760.0;

const U: f32 = 4.0;

const INK: Color = Color::rgb(0x0F, 0x0F, 0x11);

const DEEP: Color = Color::rgb(0x1B, 0x1B, 0x1F);

const PANEL: Color = Color::rgb(0x3A, 0x3A, 0x40);

const SLOT: Color = Color::rgb(0x26, 0x26, 0x2B);

const LIGHT: Color = Color::rgb(0x5E, 0x5E, 0x66);

const SHADE: Color = Color::rgb(0x1A, 0x1A, 0x1D);

const TEXT: Color = Color::rgb(0xED, 0xED, 0xED);

const MUTED: Color = Color::rgb(0xA8, 0xA8, 0xB0);

const GREEN: Color = Color::rgb(0x5E, 0xBB, 0x3D);

fn rect(x: f32, y: f32, width: f32, height: f32) -> Rect {
    Rect::from_xywh(x, y, width, height)
}

fn line(kit: &CanvasKit<'_>, size: f32, value: &str, x: f32, baseline: f32, ink: Color) {
    let style = theme::style(
        theme::family(theme::FONT_DISPLAY).as_str(),
        size.round().max(1.0) as u32,
        ink,
    );
    sketch::text(kit, &style, value, x, baseline, ink);
}

fn text_center(kit: &CanvasKit<'_>, size: f32, value: &str, cx: f32, baseline: f32, ink: Color) {
    let style = theme::style(
        theme::family(theme::FONT_DISPLAY).as_str(),
        size.round().max(1.0) as u32,
        ink,
    );
    sketch::text_center(kit, &style, value, cx, baseline, ink);
}

fn text_line(kit: &CanvasKit<'_>, size: f32, value: &str, x: f32, baseline: f32, ink: Color) {
    let style = theme::style(
        theme::family(theme::FONT_TEXT).as_str(),
        size.round().max(1.0) as u32,
        ink,
    );
    sketch::text(kit, &style, value, x, baseline, ink);
}

fn bevel(kit: &CanvasKit<'_>, area: Rect, fill: Color) {
    kit.fill_rect(area, INK);
    let inner = rect(
        area.left() + U / 2.0,
        area.top() + U / 2.0,
        area.width() - U,
        area.height() - U,
    );
    kit.fill_rect(inner, fill);
    kit.fill_rect(rect(inner.left(), inner.top(), inner.width(), U), LIGHT);
    kit.fill_rect(rect(inner.left(), inner.top(), U, inner.height()), LIGHT);
    kit.fill_rect(
        rect(inner.left(), inner.bottom() - U, inner.width(), U),
        SHADE,
    );
    kit.fill_rect(
        rect(inner.right() - U, inner.top(), U, inner.height()),
        SHADE,
    );
}

fn paint(kit: &CanvasKit<'_>) {
    kit.fill_rect(rect(0.0, 0.0, W, H), DEEP);
    line(kit, 40.0, "PIXEL // 像素风", 48.0, 80.0, TEXT);
    line(kit, 16.0, "MINECRAFT.TTF / OFL-1.1 / UNIT 4PX / NO AA", 48.0, 112.0, MUTED);
    text_line(kit, 24.0, "中文字形测试：曲名 光 难度 定数 24PX", 48.0, 148.0, TEXT);
    text_line(kit, 36.0, "像素中文字体 ZPIX 36PX", 640.0, 148.0, TEXT);

    kit.fill_rect(rect(48.0, 168.0, 320.0, 180.0), PANEL);
    kit.fill_rect(rect(48.0, 168.0, 320.0, 2.0), INK);
    line(kit, 16.0, "FLAT PANEL", 64.0, 200.0, MUTED);
    line(kit, 24.0, "12.7840", 64.0, 240.0, TEXT);

    bevel(kit, rect(392.0, 168.0, 320.0, 180.0), PANEL);
    line(kit, 16.0, "BEVEL PANEL", 408.0, 200.0, MUTED);
    line(kit, 24.0, "10'000'000", 408.0, 240.0, TEXT);

    for row in 0..2 {
        for column in 0..4 {
            let slot = rect(
                736.0 + column as f32 * 104.0,
                168.0 + row as f32 * 104.0,
                88.0,
                88.0,
            );
            kit.fill_rect(slot, SLOT);
            kit.fill_rect(rect(slot.left(), slot.top(), slot.width(), 2.0), INK);
            kit.fill_rect(
                rect(slot.left(), slot.bottom() - 2.0, slot.width(), 2.0),
                LIGHT,
            );
            kit.fill_rect(rect(slot.left(), slot.top(), 2.0, slot.height()), INK);
            kit.fill_rect(
                rect(slot.right() - 2.0, slot.top(), 2.0, slot.height()),
                LIGHT,
            );
        }
    }

    bevel(kit, rect(48.0, 384.0, 200.0, 56.0), Color::rgb(0x42, 0x42, 0x49));
    text_center(kit, 16.0, "BUTTON", 148.0, 420.0, TEXT);
    bevel(kit, rect(272.0, 384.0, 200.0, 56.0), GREEN);
    text_center(kit, 16.0, "APPLY", 372.0, 420.0, Color::rgb(0x14, 0x2A, 0x0C));

    let steps = [16.0_f32, 24.0, 32.0, 48.0, 64.0];
    let mut baseline = 500.0;
    for size in steps {
        line(kit, size, "ARC-B50 0123456789", 48.0, baseline, TEXT);
        baseline += size + 16.0;
    }

    let mut han = 60.0;
    for size in [24.0_f32, 36.0, 48.0] {
        text_line(kit, size, "光与暗的旋律 测试", 640.0, han, TEXT);
        han += size + 18.0;
    }

    let inks = [TEXT, MUTED, GREEN, SLOT, PANEL];
    for (index, ink) in inks.iter().enumerate() {
        kit.fill_rect(
            rect(852.0 + index as f32 * 64.0, 384.0, 48.0, 48.0),
            *ink,
        );
    }
    line(kit, 16.0, "SLOT / PANEL / MUTED / TEXT", 852.0, 456.0, MUTED);
    sketch::text_right(
        kit,
        &theme::style(theme::family(theme::FONT_TEXT).as_str(), 16, MUTED),
        "RIGHT ALIGNED 10000000",
        W - 48.0,
        500.0,
        MUTED,
    );
}

#[test]
fn pixel_style_sheet() {
    let theme = aurorix_arcaea_plugin::cards::theme::Theme::by_name("pixel");
    assert_eq!(theme.name, "pixel", "像素主题必须能被选中");
    let harness = harness::Harness::new();
    let request = harness::request(W as i32, H as i32);
    let bytes = harness.render(request, |kit| {
        let _scope = theme::enter(theme.clone());
        paint(kit);
    });
    fs::write("/tmp/b50_pixel_style.png", &bytes).expect("样式板必须可写入");
    println!("pixel style {} bytes", bytes.len());
}
